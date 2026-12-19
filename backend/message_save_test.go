package main

import (
	"context"
	"database/sql"
	"path/filepath"
	"testing"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/store"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	"google.golang.org/protobuf/proto"
)

// lockedSaveAccount is an account on a file whose write lock the test can
// hold through the second handle. The busy timeout is short, so a lock held
// longer than it needs no real waiting.
func lockedSaveAccount(t *testing.T) (*Account, *sql.DB) {
	t.Helper()
	path := "file:" + filepath.ToSlash(filepath.Join(t.TempDir(), "m.db")) +
		"?_pragma=journal_mode(WAL)&_pragma=busy_timeout(50)&_txlock=immediate"
	a := newAccount("default", path)
	var err error
	if a.db, err = openSQLite(path, nil); err != nil {
		t.Fatal(err)
	}
	if err = a.migrateDB(); err != nil {
		t.Fatal(err)
	}
	other, err := openSQLite(path, nil)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { a.cancel(); other.Close(); a.db.Close() })
	return a, other
}

func friendMessage(id, text string) *events.Message {
	friend := types.NewJID("5511999990000", types.DefaultUserServer)
	m := &waE2E.Message{Conversation: proto.String(text)}
	return &events.Message{Info: types.MessageInfo{
		MessageSource: types.MessageSource{Chat: friend, Sender: friend},
		ID:            id, Timestamp: time.Unix(1000, 0),
	}, Message: m, RawMessage: m}
}

func storedMessage(t *testing.T, a *Account, id string) (messages, unread int) {
	t.Helper()
	if err := a.db.QueryRow(`SELECT COUNT(*) FROM messages WHERE id = ?`, id).Scan(&messages); err != nil {
		t.Fatal(err)
	}
	a.db.QueryRow(`SELECT unread_count FROM chats WHERE jid = '5511999990000@s.whatsapp.net'`).Scan(&unread)
	return
}

// A slow write elsewhere (longer than the busy timeout) used to lose the
// message while the chat list could still show it.
func TestMessageWaitsForALockedDatabase(t *testing.T) {
	a, other := lockedSaveAccount(t)
	tx, err := other.BeginTx(context.Background(), nil)
	if err != nil {
		t.Fatal(err)
	}
	time.AfterFunc(700*time.Millisecond, func() { tx.Rollback() })
	if !a.eventHandler(friendMessage("A1", "hello")) {
		t.Error("the message was reported as not handled")
	}
	if n, unread := storedMessage(t, a, "A1"); n != 1 || unread != 1 {
		t.Errorf("messages %d, unread %d; want 1 and 1", n, unread)
	}
}

// When it cannot be saved at all, WhatsApp must hear that, so that it sends
// the message again, and the chat list must not show what the chat lacks.
func TestUnsavedMessageIsAskedForAgain(t *testing.T) {
	a, other := lockedSaveAccount(t)
	defer func(d time.Duration) { writePatience = d }(writePatience)
	writePatience = 300 * time.Millisecond
	tx, err := other.BeginTx(context.Background(), nil)
	if err != nil {
		t.Fatal(err)
	}
	if a.eventHandler(friendMessage("A2", "hello")) {
		t.Error("an unsaved message was reported as handled")
	}
	tx.Rollback()
	if n, unread := storedMessage(t, a, "A2"); n != 0 || unread != 0 {
		t.Errorf("after the failure: messages %d, unread %d; want none", n, unread)
	}
	if !a.eventHandler(friendMessage("A2", "hello")) {
		t.Error("the second delivery was not handled")
	}
	if n, unread := storedMessage(t, a, "A2"); n != 1 || unread != 1 {
		t.Errorf("after the second delivery: messages %d, unread %d; want 1 and 1", n, unread)
	}
}

// The preview and the message are one write: no half of it may stay.
func TestMessageAndPreviewAreSavedTogether(t *testing.T) {
	a, _ := lockedSaveAccount(t)
	if _, err := a.db.Exec(`CREATE TRIGGER no_messages BEFORE INSERT ON messages BEGIN SELECT RAISE(ABORT, 'full'); END`); err != nil {
		t.Fatal(err)
	}
	if a.eventHandler(friendMessage("A3", "hello")) {
		t.Error("an unsaved message was reported as handled")
	}
	var chats int
	a.db.QueryRow(`SELECT COUNT(*) FROM chats`).Scan(&chats)
	if chats != 0 {
		t.Error("the chat list shows a message the chat does not have")
	}
}

// A batch (history sync) waits too, instead of dropping everything in it.
func TestBatchWaitsForALockedDatabase(t *testing.T) {
	a, other := lockedSaveAccount(t)
	tx, err := other.BeginTx(context.Background(), nil)
	if err != nil {
		t.Fatal(err)
	}
	time.AfterFunc(700*time.Millisecond, func() { tx.Rollback() })
	a.writeBatch([]func(tx sqlExecer){func(tx sqlExecer) {
		tx.Exec(`INSERT INTO chats (jid, timestamp) VALUES ('x@g.us', 1)`)
	}})
	var n int
	a.db.QueryRow(`SELECT COUNT(*) FROM chats`).Scan(&n)
	if n != 1 {
		t.Error("the batch was dropped")
	}
}

// A scheduled message's stored copy is its only one until it's in the chat.
func TestScheduledMessageIsKeptUntilItIsStored(t *testing.T) {
	openCallRecordsDB(t)
	own := types.NewJID("5511999990001", types.DefaultUserServer)
	acc.waClient.Store(&whatsmeow.Client{Store: &store.Device{ID: &own}})
	t.Cleanup(func() { acc.waClient.Store(nil) })
	chat := "5511999990000@s.whatsapp.net"
	storeTestScheduled(t, "S1", chat, "later", time.Now().Add(time.Hour))
	post := &events.ScheduledMessagePost{RevealKeyID: acc.scheduledBy("msg_id", "S1").RevealKeyID, Status: "SUCCESS"}
	if _, err := acc.db.Exec(`CREATE TRIGGER no_messages BEFORE INSERT ON messages BEGIN SELECT RAISE(ABORT, 'full'); END`); err != nil {
		t.Fatal(err)
	}
	acc.handleScheduledPost(post)
	if acc.scheduledBy("msg_id", "S1") == nil {
		t.Fatal("the scheduled message is gone, but it was not stored in the chat")
	}
	acc.db.Exec(`DROP TRIGGER no_messages`)
	acc.handleScheduledPost(post)
	if n, _ := storedMessage(t, acc, "S1"); n != 1 || acc.scheduledBy("msg_id", "S1") != nil {
		t.Errorf("stored %d times; the scheduled copy should be gone", n)
	}
}
