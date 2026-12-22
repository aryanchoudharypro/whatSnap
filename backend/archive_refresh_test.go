package main

import (
	"fmt"
	"testing"
)

// The archived state must come out as it did with the one big UPDATE.
func TestRefreshArchivedChatsMatchesTheOldUpdate(t *testing.T) {
	for _, keep := range []int{0, 1} {
		a, _ := lockedSaveAccount(t)
		a.db.Exec(`INSERT OR REPLACE INTO app_settings (key, value) VALUES (?, ?)`, keepChatsArchivedKey, keep)
		n := 0
		// every mix of: was archived, last action, newest message before, at
		// or after the action's time (or none), and what kind it is
		for was := 0; was < 2; was++ {
			for action := -1; action < 2; action++ {
				for _, ts := range []int{0, 99, 100, 101} {
					for _, kind := range []string{"", "image", "system", "call", "id-system", "id-call"} {
						n++
						jid := fmt.Sprintf("%d@g.us", n)
						a.db.Exec(`INSERT INTO chats (jid, timestamp, archived) VALUES (?, 1, ?)`, jid, was)
						if action >= 0 {
							a.db.Exec(`INSERT INTO archive_actions (jid, archived, range_ts, changed_at) VALUES (?, ?, 100, 1)`, jid, action)
						}
						id, media := fmt.Sprint("M", n), kind
						switch kind {
						case "id-system":
							id, media = fmt.Sprint("system_", n), ""
						case "id-call":
							id, media = fmt.Sprint("call:", n), ""
						}
						if ts > 0 {
							if err := a.saveMessage(StoredMessage{ID: id, JID: jid, Text: "x", Timestamp: int64(ts), MediaType: media}); err != nil {
								t.Fatal(err)
							}
						}
					}
				}
			}
		}
		read := func() map[string]int {
			m := map[string]int{}
			rows, err := a.db.Query(`SELECT jid, archived FROM chats`)
			if err != nil {
				t.Fatal(err)
			}
			defer rows.Close()
			for rows.Next() {
				var jid string
				var v int
				rows.Scan(&jid, &v)
				m[jid] = v
			}
			return m
		}
		before := read()
		a.refreshArchivedChats()
		got := read()
		for jid, v := range before {
			a.db.Exec(`UPDATE chats SET archived = ? WHERE jid = ?`, v, jid)
		}
		if _, err := a.db.Exec(`UPDATE chats SET archived = CASE
				WHEN a.archived = 1 AND (? = 1 OR COALESCE((SELECT MAX(m.timestamp) FROM messages m
					WHERE m.jid = chats.jid AND COALESCE(m.media_type, '') NOT IN ('system', 'call')
						AND m.id NOT LIKE 'system\_%' ESCAPE '\' AND m.id NOT LIKE 'call:%'), 0) <= a.range_ts) THEN 1
				ELSE 0 END
			FROM archive_actions a WHERE a.jid = chats.jid`, keep); err != nil {
			t.Fatal(err)
		}
		changed := 0
		for jid, want := range read() {
			if got[jid] != want {
				t.Errorf("keep %d, chat %s: archived %d, want %d", keep, jid, got[jid], want)
			}
			if want != before[jid] {
				changed++
			}
		}
		if changed == 0 {
			t.Error("nothing changed, so this proves nothing")
		}
	}
}
