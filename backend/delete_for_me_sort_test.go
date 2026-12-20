package main

import (
	"testing"

	"go.mau.fi/whatsmeow/proto/waE2E"
	"google.golang.org/protobuf/proto"
)

func chatTimestamp(t *testing.T, jid string) int64 {
	t.Helper()
	var ts int64
	if err := acc.db.QueryRow(`SELECT timestamp FROM chats WHERE jid = ?`, jid).Scan(&ts); err != nil {
		t.Fatal(err)
	}
	return ts
}

func TestDeleteForMeMovesChatBackToNewestMessage(t *testing.T) {
	openDisappearingTestDB(t)
	const chat = "1@s.whatsapp.net"
	acc.saveMessage(StoredMessage{ID: "old", JID: chat, SenderJID: chat, Text: "old", Timestamp: 100})
	acc.saveMessage(StoredMessage{ID: "new", JID: chat, FromMe: true, Text: "new", Timestamp: 900})
	if _, err := acc.db.Exec(`INSERT INTO chats (jid, timestamp, preview_snippet) VALUES (?, 900, 'new')`, chat); err != nil {
		t.Fatal(err)
	}
	acc.deleteMessageForMe("new", chat)
	if ts := chatTimestamp(t, chat); ts != 100 {
		t.Fatalf("chat timestamp %d, want 100", ts)
	}
}

func TestDeleteForMeSkipsMessagesThatDontMoveChats(t *testing.T) {
	openDisappearingTestDB(t)
	const chat = "1@s.whatsapp.net"
	invite, _ := proto.Marshal(&waE2E.Message{GroupInviteMessage: &waE2E.GroupInviteMessage{GroupName: proto.String("g")}})
	acc.saveMessage(StoredMessage{ID: "old", JID: chat, SenderJID: chat, Text: "old", Timestamp: 100})
	acc.saveMessage(StoredMessage{ID: "invite", JID: chat, FromMe: true, Text: "invite", Timestamp: 500, Raw: invite})
	acc.saveMessage(StoredMessage{ID: "new", JID: chat, FromMe: true, Text: "new", Timestamp: 900})
	if _, err := acc.db.Exec(`INSERT INTO chats (jid, timestamp, preview_snippet) VALUES (?, 900, 'new')`, chat); err != nil {
		t.Fatal(err)
	}
	acc.deleteMessageForMe("new", chat)
	if ts := chatTimestamp(t, chat); ts != 100 {
		t.Fatalf("chat timestamp %d, want 100 (sent invite does not move the chat)", ts)
	}
}

func TestDeleteForMeLastMessageKeepsChatTime(t *testing.T) {
	openDisappearingTestDB(t)
	const chat = "1@s.whatsapp.net"
	acc.saveMessage(StoredMessage{ID: "only", JID: chat, FromMe: true, Text: "only", Timestamp: 900})
	if _, err := acc.db.Exec(`INSERT INTO chats (jid, timestamp, preview_snippet) VALUES (?, 900, 'only')`, chat); err != nil {
		t.Fatal(err)
	}
	acc.deleteMessageForMe("only", chat)
	if ts := chatTimestamp(t, chat); ts != 900 {
		t.Fatalf("chat timestamp %d, want 900", ts)
	}
}
