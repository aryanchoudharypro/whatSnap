package main

import (
	"database/sql"
	"fmt"
	"testing"
	"time"
)

// countUpdates logs every changed row of a table, so a test sees writes.
func countUpdates(t *testing.T, db *sql.DB) func() int {
	t.Helper()
	if _, err := db.Exec(`CREATE TABLE touched (what TEXT);
		CREATE TRIGGER t1 AFTER UPDATE ON contacts_cache BEGIN INSERT INTO touched VALUES ('contact'); END;
		CREATE TRIGGER t2 AFTER UPDATE ON chats BEGIN INSERT INTO touched VALUES ('chat'); END`); err != nil {
		t.Fatal(err)
	}
	return func() (n int) {
		db.QueryRow(`SELECT COUNT(*) FROM touched`).Scan(&n)
		db.Exec(`DELETE FROM touched`)
		return
	}
}

// Every mix of old and new values: left out exactly when the write would not
// have changed the contact or the chat.
func TestSkippedContactsAreThoseAWriteWouldNotChange(t *testing.T) {
	a, _ := lockedSaveAccount(t)
	touched := countUpdates(t, a.db)
	names := []any{nil, "", "+123", "Ann", "Bob"}
	n, skipped := 0, 0
	for _, oldName := range names {
		for _, oldPhone := range []any{nil, "", "123", "456"} {
			for _, oldBiz := range []any{nil, 0, 1} {
				for _, name := range []string{"", "+123", "Ann"} {
					for _, phone := range []string{"", "123"} {
						for _, biz := range []bool{false, true} {
							n++
							a.db.Exec(`DELETE FROM contacts_cache`)
							a.db.Exec(`INSERT INTO contacts_cache (jid, name, phone, is_business) VALUES ('x', ?, ?, ?)`, oldName, oldPhone, oldBiz)
							right := a.storedContactNames().contactIsRight("x", name, phone, biz)
							touched()
							if name != "" || phone != "" {
								upsertContactCacheRowWith(a.db, "x", name, phone, biz)
							}
							changed := touched() > 0
							if right && changed {
								t.Errorf("left out, but it changes: %v %v %v -> %q %q %v", oldName, oldPhone, oldBiz, name, phone, biz)
							}
							if !right && !changed && oldName != nil && oldPhone != nil && oldBiz != nil {
								t.Errorf("written for nothing: %v %v %v -> %q %q %v", oldName, oldPhone, oldBiz, name, phone, biz)
							}
							if right {
								skipped++
							}
						}
					}
				}
			}
		}
	}
	if skipped == 0 || skipped == n {
		t.Errorf("%d of %d left out: this proves nothing", skipped, n)
	}
	a.db.Exec(`DELETE FROM contacts_cache`)
	s := a.storedContactNames()
	if s.contactIsRight("x", "Ann", "", false) || s.mayHaveContact("x") {
		t.Error("a contact that is not there was taken for right")
	}
	for _, old := range names {
		for _, name := range []string{"", "+123", "Ann"} {
			for _, real := range []bool{false, true} {
				if real && name != "Ann" {
					continue
				}
				a.db.Exec(`DELETE FROM chats`)
				a.db.Exec(`INSERT INTO chats (jid, name) VALUES ('x', ?)`, old)
				right := a.storedContactNames().chatNameIsRight("x", name, real)
				touched()
				if real {
					a.db.Exec(`UPDATE chats SET name = ? WHERE jid = ? AND name IS NOT ?`, name, "x", name)
				} else if name != "" {
					a.db.Exec(`UPDATE chats SET name = ? WHERE jid = ? AND (name IS NULL OR name = '')`, name, "x")
				}
				if changed := touched() > 0; changed == right {
					t.Errorf("chat %v -> %q (real %v): right %v, changed %v", old, name, real, right, changed)
				}
			}
		}
	}
}

func TestPreviewsThatAreRightAreNotWritten(t *testing.T) {
	a, _ := lockedSaveAccount(t)
	for i := 0; i < 6; i++ {
		jid := fmt.Sprintf("%d@g.us", i)
		a.db.Exec(`INSERT INTO chats (jid, timestamp, preview_snippet) VALUES (?, 1, 'old words')`, jid)
		if i > 0 {
			a.saveMessage(StoredMessage{ID: fmt.Sprint("M", i), JID: jid, Text: fmt.Sprint("text ", i), SenderJID: "s", FromMe: i == 2, Timestamp: time.Now().Unix()})
		}
	}
	a.db.Exec(`INSERT INTO reactions (message_id, reactor_jid, chat_jid, emoji, timestamp) VALUES ('M3', 'r', '3@g.us', 'x', ?)`, time.Now().Unix()+9)
	read := func() (out string) {
		rows, err := a.db.Query(`SELECT jid, preview_snippet, preview_sender, preview_from_me, preview_is_reaction, preview_reaction_emoji FROM chats ORDER BY jid`)
		if err != nil {
			t.Fatal(err)
		}
		defer rows.Close()
		for rows.Next() {
			var j, s, w, e string
			var f, r int
			if err := rows.Scan(&j, &s, &w, &f, &r, &e); err != nil {
				t.Fatal(err)
			}
			out += fmt.Sprintln(j, s, w, f, r, e)
		}
		return
	}
	a.UpdateAllChatSnippets()
	got := read()
	for i := 0; i < 6; i++ {
		a.UpdateChatSnippet(fmt.Sprintf("%d@g.us", i)) // always writes
	}
	if want := read(); got != want {
		t.Errorf("got\n%swant\n%s", got, want)
	}
	touched := countUpdates(t, a.db)
	a.UpdateAllChatSnippets()
	if n := touched(); n != 0 {
		t.Errorf("%d previews written again for nothing", n)
	}
	a.saveMessage(StoredMessage{ID: "N", JID: "1@g.us", Text: "new", Timestamp: time.Now().Unix() + 5})
	a.UpdateAllChatSnippets()
	if n := touched(); n != 1 {
		t.Errorf("%d previews written after one new message, want 1", n)
	}
}

// A message that comes in while the previews are worked out has written the
// newer preview itself: the older one must not go over it.
func TestAnOlderPreviewDoesNotReplaceANewerOne(t *testing.T) {
	a, _ := lockedSaveAccount(t)
	a.db.Exec(`INSERT INTO chats (jid, timestamp, preview_snippet) VALUES ('5511999990000@s.whatsapp.net', 1, 'before')`)
	a.saveMessage(StoredMessage{ID: "M1", JID: "5511999990000@s.whatsapp.net", Text: "first", Timestamp: 10})
	writes := a.chatSnippetWrites([]string{"5511999990000@s.whatsapp.net"})
	if len(writes) != 1 {
		t.Fatalf("%d writes, want 1", len(writes))
	}
	a.eventHandler(friendMessage("M2", "newest"))
	a.writeBatch(writes)
	var got string
	a.db.QueryRow(`SELECT preview_snippet FROM chats`).Scan(&got)
	if got != "newest" {
		t.Errorf("the chat list shows %q", got)
	}
}
