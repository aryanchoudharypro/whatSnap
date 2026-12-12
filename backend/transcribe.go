package main

// Voice message transcription through an OpenAI-compatible
// /audio/transcriptions endpoint (OpenAI, Groq, a self-hosted faster-whisper
// server and the like). Nothing here runs unless the user has turned
// transcription on in Settings and asks for a transcript: the UI sends the
// server, key and model with every request, so the backend keeps none of them.

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"mime/multipart"
	"net"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"time"
)

// transcribeTimeout bounds one whole request, upload included. A long voice
// message on a slow CPU-only server can take a while, so it's generous.
const transcribeTimeout = 5 * time.Minute

// maxTranscriptBytes caps how much of a server's answer is read. OpenAI's own
// upload limit is 25 MB of audio; no transcript of that comes near 1 MB.
const maxTranscriptBytes = 1 << 20

type TranscribeVoiceData struct {
	ID       string `json:"id"`
	Endpoint string `json:"endpoint"`
	APIKey   string `json:"api_key"`
	Model    string `json:"model"`
	Language string `json:"language"`
	// Force asks the server again even when a transcript is stored, for
	// "Transcribe again" after changing the model or language.
	Force bool `json:"force"`
}

func (acc *Account) ensureTranscriptTable() {
	acc.db.Exec(`CREATE TABLE IF NOT EXISTS voice_transcripts (
		id TEXT PRIMARY KEY,
		text TEXT NOT NULL,
		model TEXT DEFAULT '',
		created_at INTEGER DEFAULT 0
	)`)
	// A transcript goes with its message: when the message is deleted, for
	// everyone or from this computer, so is the text that was made from it.
	acc.db.Exec(`CREATE TRIGGER IF NOT EXISTS voice_transcripts_message_deleted
		AFTER DELETE ON messages BEGIN
			DELETE FROM voice_transcripts WHERE id = old.id;
		END`)
	acc.db.Exec(`CREATE TRIGGER IF NOT EXISTS voice_transcripts_message_revoked
		AFTER UPDATE OF is_deleted ON messages WHEN new.is_deleted = 1 BEGIN
			DELETE FROM voice_transcripts WHERE id = new.id;
		END`)
}

func (acc *Account) storedTranscript(id string) string {
	var text string
	acc.db.QueryRow(`SELECT text FROM voice_transcripts WHERE id = ?`, id).Scan(&text)
	return text
}

// transcriptsForMessageIDs returns the stored transcripts among ids.
func (acc *Account) transcriptsForMessageIDs(ids []string) map[string]string {
	result := map[string]string{}
	const chunk = 900
	for start := 0; start < len(ids); start += chunk {
		part := ids[start:min(start+chunk, len(ids))]
		args := make([]interface{}, len(part))
		for i, id := range part {
			args[i] = id
		}
		placeholders := strings.TrimSuffix(strings.Repeat("?,", len(part)), ",")
		rows, err := acc.db.Query(`SELECT id, text FROM voice_transcripts WHERE id IN (`+placeholders+`)`, args...)
		if err != nil {
			log.Println("Error loading voice transcripts:", err)
			continue
		}
		for rows.Next() {
			var id, text string
			if rows.Scan(&id, &text) == nil {
				result[id] = text
			}
		}
		rows.Close()
	}
	return result
}

func (acc *Account) handleTranscribeVoice(conn net.Conn, raw json.RawMessage) {
	var data TranscribeVoiceData
	if err := json.Unmarshal(raw, &data); err != nil || data.ID == "" {
		return
	}
	// View once voice messages are meant to be heard once and gone; a
	// transcript would keep them.
	if acc.viewOnceState(data.ID) != 0 {
		acc.sendTranscriptFailed(conn, data.ID, "View once voice messages can't be transcribed.")
		return
	}
	go func() {
		if !data.Force {
			if text := acc.storedTranscript(data.ID); text != "" {
				acc.sendTranscript(conn, data.ID, text)
				return
			}
		}
		path, _, _, _, err := acc.ensureMediaCached(data.ID)
		if err != nil {
			if strings.Contains(err.Error(), "URL expired") {
				// The phone is asked to upload it again; transcribeAfterRetry
				// carries on once it has.
				acc.storePendingAutoOpen(data.ID, conn, "transcribe")
				// The media retry handler reads this map from another
				// goroutine, so store a filled-in copy rather than writing
				// into the one it may already hold.
				if c, ok := acc.pendingAutoOpens.Load(data.ID); ok {
					if pending, ok := c.(map[string]interface{}); ok {
						filled := make(map[string]interface{}, len(pending)+1)
						for k, v := range pending {
							filled[k] = v
						}
						filled["transcribe"] = data
						acc.pendingAutoOpens.Store(data.ID, filled)
					}
				}
				return
			}
			acc.sendTranscriptFailed(conn, data.ID, friendlyMediaError(err))
			return
		}
		acc.transcribeFile(conn, data, path)
	}()
}

// transcribeAfterRetry finishes a transcription that had to wait for the
// phone to upload the voice message again.
func (acc *Account) transcribeAfterRetry(pending map[string]interface{}, path string, failure error) {
	conn, _ := pending["conn"].(net.Conn)
	data, ok := pending["transcribe"].(TranscribeVoiceData)
	if conn == nil || !ok {
		return
	}
	if failure != nil {
		acc.sendTranscriptFailed(conn, data.ID, friendlyMediaError(failure))
		return
	}
	go acc.transcribeFile(conn, data, path)
}

func (acc *Account) transcribeFile(conn net.Conn, data TranscribeVoiceData, path string) {
	text, err := requestTranscript(context.Background(), http.DefaultClient, data, path)
	if err != nil {
		log.Printf("Transcription of %s failed: %v", data.ID, err)
		acc.sendTranscriptFailed(conn, data.ID, err.Error())
		return
	}
	if text == "" {
		acc.sendTranscriptFailed(conn, data.ID, "The transcription service found no speech in this voice message.")
		return
	}
	if _, err := acc.db.Exec(`INSERT INTO voice_transcripts (id, text, model, created_at) VALUES (?, ?, ?, ?)
		ON CONFLICT(id) DO UPDATE SET text = excluded.text, model = excluded.model, created_at = excluded.created_at`,
		data.ID, text, data.Model, time.Now().Unix()); err != nil {
		log.Println("Error storing voice transcript:", err)
	}
	acc.sendTranscript(conn, data.ID, text)
}

func (acc *Account) sendTranscript(conn net.Conn, id, text string) {
	acc.sendEvent(conn, "voice_transcript", map[string]string{"message_id": id, "jid": acc.messageChat(id), "text": text})
}

func (acc *Account) sendTranscriptFailed(conn net.Conn, id, message string) {
	acc.sendEvent(conn, "voice_transcript_failed", map[string]string{"message_id": id, "message": message})
}

func (acc *Account) messageChat(id string) string {
	var jid string
	acc.db.QueryRow(`SELECT COALESCE(jid, '') FROM messages WHERE id = ?`, id).Scan(&jid)
	return jid
}

// transcriptionURL turns the server address from Settings into the
// transcriptions endpoint. Settings asks for the API's base address, as
// OpenAI's own clients do ("https://api.openai.com/v1"); a full endpoint
// address pasted in instead is accepted as it is.
func transcriptionURL(endpoint string) (string, error) {
	endpoint = strings.TrimSpace(endpoint)
	if endpoint == "" {
		return "", errors.New("No transcription server is set. Enter one in Settings, Chats.")
	}
	if !strings.HasPrefix(endpoint, "https://") && !strings.HasPrefix(endpoint, "http://") {
		return "", errors.New("The transcription server address must start with https:// or http://.")
	}
	endpoint = strings.TrimRight(endpoint, "/")
	if strings.HasSuffix(endpoint, "/audio/transcriptions") {
		return endpoint, nil
	}
	return endpoint + "/audio/transcriptions", nil
}

func requestTranscript(ctx context.Context, client *http.Client, data TranscribeVoiceData, path string) (string, error) {
	url, err := transcriptionURL(data.Endpoint)
	if err != nil {
		return "", err
	}
	audio, err := os.ReadFile(path)
	if err != nil {
		return "", fmt.Errorf("Couldn't read the voice message: %v", err)
	}

	var body bytes.Buffer
	form := multipart.NewWriter(&body)
	// The servers tell the format by the file name, and WhatsApp voice
	// messages are Ogg Opus whatever the cached file is called.
	name := filepath.Base(path)
	if ext := strings.ToLower(filepath.Ext(name)); ext != ".ogg" && ext != ".opus" && ext != ".oga" {
		name = "voice.ogg"
	}
	part, err := form.CreateFormFile("file", name)
	if err != nil {
		return "", err
	}
	part.Write(audio)
	model := strings.TrimSpace(data.Model)
	if model == "" {
		model = "whisper-1"
	}
	form.WriteField("model", model)
	if lang := strings.TrimSpace(data.Language); lang != "" {
		form.WriteField("language", lang)
	}
	form.WriteField("response_format", "json")
	if err := form.Close(); err != nil {
		return "", err
	}

	ctx, cancel := context.WithTimeout(ctx, transcribeTimeout)
	defer cancel()
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, url, &body)
	if err != nil {
		return "", fmt.Errorf("The transcription server address isn't valid: %v", err)
	}
	req.Header.Set("Content-Type", form.FormDataContentType())
	if key := strings.TrimSpace(data.APIKey); key != "" {
		req.Header.Set("Authorization", "Bearer "+key)
	}
	resp, err := client.Do(req)
	if err != nil {
		if errors.Is(err, context.DeadlineExceeded) {
			return "", errors.New("The transcription server took too long to answer.")
		}
		return "", fmt.Errorf("Couldn't reach the transcription server: %v", err)
	}
	defer resp.Body.Close()
	answer, _ := io.ReadAll(io.LimitReader(resp.Body, maxTranscriptBytes))
	return parseTranscriptResponse(resp.StatusCode, answer)
}

// parseTranscriptResponse reads the server's answer: {"text": "..."} on
// success, and OpenAI's {"error": {"message": "..."}} (or a plain
// {"detail": "..."} from FastAPI servers) on failure.
func parseTranscriptResponse(status int, answer []byte) (string, error) {
	var parsed struct {
		Text  *string `json:"text"`
		Error *struct {
			Message string `json:"message"`
		} `json:"error"`
		Detail json.RawMessage `json:"detail"`
	}
	jsonErr := json.Unmarshal(answer, &parsed)
	if status >= 200 && status < 300 {
		if jsonErr != nil || parsed.Text == nil {
			return "", errors.New("The transcription server's answer had no transcript in it.")
		}
		return strings.TrimSpace(*parsed.Text), nil
	}
	detail := ""
	if jsonErr == nil {
		if parsed.Error != nil {
			detail = parsed.Error.Message
		} else if len(parsed.Detail) > 0 {
			var s string
			if json.Unmarshal(parsed.Detail, &s) == nil {
				detail = s
			} else {
				detail = string(parsed.Detail)
			}
		}
	}
	switch {
	case status == http.StatusUnauthorized || status == http.StatusForbidden:
		if detail == "" {
			detail = "check the API key in Settings, Chats"
		}
		return "", fmt.Errorf("The transcription server refused the API key (%d): %s", status, detail)
	case detail != "":
		return "", fmt.Errorf("The transcription server returned an error (%d): %s", status, detail)
	default:
		return "", fmt.Errorf("The transcription server returned HTTP error %d.", status)
	}
}
