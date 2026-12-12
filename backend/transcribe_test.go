package main

import (
	"bufio"
	"context"
	"encoding/json"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func TestTranscriptionURL(t *testing.T) {
	for in, want := range map[string]string{
		"https://api.openai.com/v1":                      "https://api.openai.com/v1/audio/transcriptions",
		"https://api.openai.com/v1/":                     "https://api.openai.com/v1/audio/transcriptions",
		" https://api.groq.com/openai/v1 ":               "https://api.groq.com/openai/v1/audio/transcriptions",
		"http://localhost:8000/v1/audio/transcriptions":  "http://localhost:8000/v1/audio/transcriptions",
		"http://localhost:8000/v1/audio/transcriptions/": "http://localhost:8000/v1/audio/transcriptions",
		"http://192.168.1.10:9000/v1":                    "http://192.168.1.10:9000/v1/audio/transcriptions",
	} {
		got, err := transcriptionURL(in)
		if err != nil || got != want {
			t.Errorf("transcriptionURL(%q) = %q, %v; want %q", in, got, err, want)
		}
	}
	for _, bad := range []string{"", "   ", "api.openai.com/v1", "ftp://example.com"} {
		if _, err := transcriptionURL(bad); err == nil {
			t.Errorf("transcriptionURL(%q) should fail", bad)
		}
	}
}

func TestParseTranscriptResponse(t *testing.T) {
	text, err := parseTranscriptResponse(200, []byte(`{"text":"  Hello there. "}`))
	if err != nil || text != "Hello there." {
		t.Fatalf("got %q, %v", text, err)
	}
	if text, err := parseTranscriptResponse(200, []byte(`{"text":""}`)); err != nil || text != "" {
		t.Fatalf("an empty transcript is not an error here: %q, %v", text, err)
	}
	if _, err := parseTranscriptResponse(200, []byte(`not json`)); err == nil {
		t.Fatal("a 200 without a transcript must fail")
	}
	_, err = parseTranscriptResponse(401, []byte(`{"error":{"message":"Incorrect API key provided"}}`))
	if err == nil || !strings.Contains(err.Error(), "refused the API key") || !strings.Contains(err.Error(), "Incorrect API key") {
		t.Fatalf("401: %v", err)
	}
	_, err = parseTranscriptResponse(422, []byte(`{"detail":"Model not found"}`))
	if err == nil || !strings.Contains(err.Error(), "(422): Model not found") {
		t.Fatalf("FastAPI detail: %v", err)
	}
	_, err = parseTranscriptResponse(502, []byte(`<html>Bad gateway</html>`))
	if err == nil || !strings.Contains(err.Error(), "HTTP error 502") {
		t.Fatalf("502: %v", err)
	}
}

func TestRequestTranscriptSendsTheVoiceMessage(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "3EB0ABC.bin")
	if err := os.WriteFile(path, []byte("OggS fake opus"), 0o600); err != nil {
		t.Fatal(err)
	}
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/v1/audio/transcriptions" || r.Method != http.MethodPost {
			t.Errorf("unexpected %s %s", r.Method, r.URL.Path)
		}
		if got := r.Header.Get("Authorization"); got != "Bearer sk-test" {
			t.Errorf("Authorization = %q", got)
		}
		if err := r.ParseMultipartForm(1 << 20); err != nil {
			t.Fatal(err)
		}
		if r.FormValue("model") != "whisper-1" || r.FormValue("language") != "de" || r.FormValue("response_format") != "json" {
			t.Errorf("form = %v", r.MultipartForm.Value)
		}
		file, header, err := r.FormFile("file")
		if err != nil {
			t.Fatal(err)
		}
		audio, _ := io.ReadAll(file)
		if header.Filename != "voice.ogg" || string(audio) != "OggS fake opus" {
			t.Errorf("file %q = %q", header.Filename, audio)
		}
		w.Header().Set("Content-Type", "application/json")
		io.WriteString(w, `{"text":"Hallo, wie geht's?"}`)
	}))
	defer server.Close()

	data := TranscribeVoiceData{ID: "3EB0ABC", Endpoint: server.URL + "/v1", APIKey: "sk-test", Language: "de"}
	text, err := requestTranscript(context.Background(), server.Client(), data, path)
	if err != nil || text != "Hallo, wie geht's?" {
		t.Fatalf("got %q, %v", text, err)
	}
}

func TestRequestTranscriptWithoutAKeySendsNoAuthorization(t *testing.T) {
	path := filepath.Join(t.TempDir(), "note.ogg")
	os.WriteFile(path, []byte("OggS"), 0o600)
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "" {
			t.Errorf("a local server without a key got %q", r.Header.Get("Authorization"))
		}
		r.ParseMultipartForm(1 << 20)
		if _, header, _ := r.FormFile("file"); header == nil || header.Filename != "note.ogg" {
			t.Errorf("an .ogg file keeps its name")
		}
		io.WriteString(w, `{"text":"ok"}`)
	}))
	defer server.Close()
	data := TranscribeVoiceData{Endpoint: server.URL, Model: "Systran/faster-whisper-small"}
	if text, err := requestTranscript(context.Background(), server.Client(), data, path); err != nil || text != "ok" {
		t.Fatalf("got %q, %v", text, err)
	}
}

// readEvent reads one event line the backend wrote to conn.
func readEvent(t *testing.T, conn net.Conn) (string, map[string]string) {
	t.Helper()
	conn.SetReadDeadline(time.Now().Add(10 * time.Second))
	line, err := bufio.NewReader(conn).ReadBytes('\n')
	if err != nil {
		t.Fatalf("no event: %v", err)
	}
	var evt struct {
		Type string            `json:"type"`
		Data map[string]string `json:"data"`
	}
	if err := json.Unmarshal(line, &evt); err != nil {
		t.Fatalf("bad event %q: %v", line, err)
	}
	return evt.Type, evt.Data
}

func TestTranscribeVoiceCommandStoresAndReusesTheTranscript(t *testing.T) {
	openDisappearingTestDB(t)
	audio := filepath.Join(t.TempDir(), "voice.ogg")
	os.WriteFile(audio, []byte("OggS"), 0o600)
	const chat = "1@s.whatsapp.net"
	if err := acc.saveMessage(StoredMessage{
		ID: "v1", JID: chat, Text: "[Voice Message] (0:03)", Timestamp: 1, MediaType: "voice", MediaPath: audio,
	}); err != nil {
		t.Fatal(err)
	}
	acc.db.Exec(`UPDATE messages SET media_path = ? WHERE id = 'v1'`, audio)

	requests := 0
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		requests++
		io.WriteString(w, `{"text":"Running late, sorry."}`)
	}))
	defer server.Close()

	transcribe := func(force bool) (string, map[string]string) {
		backendSide, uiSide := net.Pipe()
		defer backendSide.Close()
		defer uiSide.Close()
		raw, _ := json.Marshal(TranscribeVoiceData{ID: "v1", Endpoint: server.URL + "/v1", Force: force})
		acc.handleTranscribeVoice(backendSide, raw)
		return readEvent(t, uiSide)
	}

	typ, data := transcribe(false)
	if typ != "voice_transcript" || data["message_id"] != "v1" || data["jid"] != chat || data["text"] != "Running late, sorry." {
		t.Fatalf("got %s %v", typ, data)
	}
	if got := acc.transcriptsForMessageIDs([]string{"v1", "other"}); len(got) != 1 || got["v1"] != "Running late, sorry." {
		t.Fatalf("stored transcripts = %v", got)
	}
	// Asked again, the stored transcript answers without the server.
	if typ, data := transcribe(false); typ != "voice_transcript" || data["text"] != "Running late, sorry." || requests != 1 {
		t.Fatalf("second ask: %s %v after %d requests", typ, data, requests)
	}
	if transcribe(true); requests != 2 {
		t.Fatalf("Transcribe again didn't ask the server: %d requests", requests)
	}

	// Revoking the message for everyone takes its transcript with it.
	acc.db.Exec(`UPDATE messages SET is_deleted = 1 WHERE id = 'v1'`)
	if acc.storedTranscript("v1") != "" {
		t.Fatal("a revoked message kept its transcript")
	}
	acc.db.Exec(`INSERT INTO voice_transcripts (id, text) VALUES ('v1', 'again')`)
	acc.db.Exec(`DELETE FROM messages WHERE id = 'v1'`)
	if acc.storedTranscript("v1") != "" {
		t.Fatal("a deleted message kept its transcript")
	}
}

func TestTranscribeVoiceRefusesViewOnce(t *testing.T) {
	openDisappearingTestDB(t)
	acc.saveMessage(StoredMessage{ID: "vo", JID: "1@s.whatsapp.net", Text: "[Voice Message]", Timestamp: 1, MediaType: "voice"})
	markViewOnce(acc.db, "vo")
	backendSide, uiSide := net.Pipe()
	defer backendSide.Close()
	defer uiSide.Close()
	go acc.handleTranscribeVoice(backendSide, json.RawMessage(`{"id":"vo","endpoint":"http://127.0.0.1:1"}`))
	if typ, data := readEvent(t, uiSide); typ != "voice_transcript_failed" || !strings.Contains(data["message"], "View once") {
		t.Fatalf("got %s %v", typ, data)
	}
}

func TestMessagePagesCarryTheTranscript(t *testing.T) {
	openDisappearingTestDB(t)
	const chat = "1@s.whatsapp.net"
	acc.saveMessage(StoredMessage{ID: "v1", JID: chat, Text: "[Voice Message] (0:03)", Timestamp: 1, MediaType: "voice"})
	acc.saveMessage(StoredMessage{ID: "t1", JID: chat, Text: "hello", Timestamp: 2, FromMe: true})
	acc.db.Exec(`INSERT INTO voice_transcripts (id, text) VALUES ('v1', 'Running late')`)
	msgs := acc.fetchMessagesPageAt(chat, 50, 0, nil, nil)
	got := map[string]string{}
	for _, m := range msgs {
		got[m.ID] = m.Transcript
	}
	if len(msgs) != 2 || got["v1"] != "Running late" || got["t1"] != "" {
		t.Fatalf("page transcripts = %v", got)
	}
}
