package main

import (
	"testing"
	"time"

	"go.mau.fi/whatsmeow/proto/waCommon"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	"google.golang.org/protobuf/proto"
)

var (
	authorGroup = types.NewJID("120363000000000001", types.GroupServer)
	anna        = types.NewJID("5511000000001", types.DefaultUserServer)
	bruno       = types.NewJID("5511000000002", types.DefaultUserServer)
	metaBot     = types.NewJID("867051314767696", types.BotServer)
)

func sentTo(chat, sender types.JID, fromMe bool, id string, m *waE2E.Message) *events.Message {
	return &events.Message{Info: types.MessageInfo{
		MessageSource: types.MessageSource{Chat: chat, Sender: sender, IsFromMe: fromMe, IsGroup: chat.Server == types.GroupServer},
		ID:            id, Timestamp: time.Unix(2000, 0),
	}, Message: m, RawMessage: m}
}

func protocolMessage(kind waE2E.ProtocolMessage_Type, target, text string) *waE2E.Message {
	pm := &waE2E.ProtocolMessage{Type: kind.Enum(), Key: &waCommon.MessageKey{ID: proto.String(target)}}
	if text != "" {
		pm.EditedMessage = &waE2E.Message{Conversation: proto.String(text)}
	}
	return &waE2E.Message{ProtocolMessage: pm}
}

func storeRow(t *testing.T, a *Account, id string, chat, sender types.JID, fromMe bool, quoted string) {
	t.Helper()
	if _, err := a.db.Exec(`INSERT INTO messages (id, jid, from_me, text, timestamp, sender_jid, quoted_id) VALUES (?, ?, ?, 'original', 1000, ?, ?)`,
		id, chat.String(), fromMe, sender.String(), quoted); err != nil {
		t.Fatal(err)
	}
}

func TestOnlyTheAuthorEditsOrDeletes(t *testing.T) {
	const none = types.EditAttributeEmpty
	cases := []struct {
		name         string
		chat, author types.JID
		authorIsMe   bool
		by           types.JID
		byMe         bool
		stamp        types.EditAttribute
		deletes      bool
		edits        bool
	}{
		{"own message in a group", authorGroup, anna, false, anna, false, types.EditAttributeSenderRevoke, true, true},
		{"someone else's in a group", authorGroup, anna, false, bruno, false, types.EditAttributeSenderRevoke, false, false},
		{"someone else's, no stamp", authorGroup, anna, false, bruno, false, none, false, false},
		{"mine, by a member", authorGroup, types.EmptyJID, true, bruno, false, types.EditAttributeSenderRevoke, false, false},
		{"mine, by an admin", authorGroup, types.EmptyJID, true, bruno, false, types.EditAttributeAdminRevoke, true, false},
		{"a member's, by an admin", authorGroup, anna, false, bruno, false, types.EditAttributeAdminRevoke, true, false},
		{"mine, from my phone", authorGroup, types.EmptyJID, true, types.EmptyJID, true, types.EditAttributeSenderRevoke, true, true},
		{"a contact's own", anna, anna, false, anna, false, types.EditAttributeSenderRevoke, true, true},
		{"mine, by the contact", anna, types.EmptyJID, true, anna, false, types.EditAttributeSenderRevoke, false, false},
		{"mine, by the contact as admin", anna, types.EmptyJID, true, anna, false, types.EditAttributeAdminRevoke, false, false},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			a, _ := lockedSaveAccount(t)
			storeRow(t, a, "D", c.chat, c.author, c.authorIsMe, "")
			storeRow(t, a, "E", c.chat, c.author, c.authorIsMe, "")
			del := sentTo(c.chat, c.by, c.byMe, "D2", protocolMessage(waE2E.ProtocolMessage_REVOKE, "D", ""))
			del.Info.Edit = c.stamp
			a.eventHandler(del)
			edit := sentTo(c.chat, c.by, c.byMe, "E2", protocolMessage(waE2E.ProtocolMessage_MESSAGE_EDIT, "E", "changed"))
			edit.Info.Edit = types.EditAttributeMessageEdit
			a.eventHandler(edit)
			var deleted bool
			var text string
			a.db.QueryRow(`SELECT is_deleted FROM messages WHERE id = 'D'`).Scan(&deleted)
			a.db.QueryRow(`SELECT text FROM messages WHERE id = 'E'`).Scan(&text)
			if deleted != c.deletes || (text == "changed") != c.edits {
				t.Errorf("deleted %v, text %q; want deleted %v, edited %v", deleted, text, c.deletes, c.edits)
			}
		})
	}
}

func TestDeleteStaysInItsChat(t *testing.T) {
	a, _ := lockedSaveAccount(t)
	storeRow(t, a, "D", anna, anna, false, "")
	v := sentTo(authorGroup, bruno, false, "D2", protocolMessage(waE2E.ProtocolMessage_REVOKE, "D", ""))
	v.Info.Edit = types.EditAttributeAdminRevoke
	if a.mayRevoke(v, "D") {
		t.Error("an admin of one group deleted a message of another chat")
	}
}

func TestBotAnswerIsDeletedByWhoAsked(t *testing.T) {
	a, _ := lockedSaveAccount(t)
	storeRow(t, a, "Q", authorGroup, anna, false, "")
	storeRow(t, a, "B", authorGroup, metaBot, false, "Q")
	revoke := protocolMessage(waE2E.ProtocolMessage_REVOKE, "B", "")
	if !a.mayRevoke(sentTo(authorGroup, anna, false, "R1", revoke), "B") {
		t.Error("whoever asked can't delete the bot's answer")
	}
	if a.mayRevoke(sentTo(authorGroup, bruno, false, "R2", revoke), "B") {
		t.Error("someone else deleted the bot's answer")
	}
}

func TestStatusIsDeletedOnlyByItsAuthor(t *testing.T) {
	a, _ := lockedSaveAccount(t)
	storeRow(t, a, "S", types.StatusBroadcastJID, anna, false, "")
	revoke := protocolMessage(waE2E.ProtocolMessage_REVOKE, "S", "")
	if a.mayRevoke(sentTo(types.StatusBroadcastJID, bruno, false, "R1", revoke), "S") {
		t.Error("someone else deleted a status")
	}
	if !a.mayRevoke(sentTo(types.StatusBroadcastJID, anna, false, "R2", revoke), "S") {
		t.Error("the author can't delete their status")
	}
}

// The author is stored by phone number while the delete comes by LID.
func TestAuthorKnownByLID(t *testing.T) {
	a, _ := lockedSaveAccount(t)
	storeRow(t, a, "D", authorGroup, anna, false, "")
	v := sentTo(authorGroup, types.NewJID("900000000000001", types.HiddenUserServer), false, "D2", protocolMessage(waE2E.ProtocolMessage_REVOKE, "D", ""))
	v.Info.SenderAlt = anna
	if !a.mayRevoke(v, "D") {
		t.Error("the author's LID wasn't recognised")
	}
}
