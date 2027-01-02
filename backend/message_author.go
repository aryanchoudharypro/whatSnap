package main

import (
	"log"

	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
)

// storedOrigin is where a stored message came from, as far as it decides who
// may change it afterwards.
type storedOrigin struct {
	chat, sender, wireSender, quotedID string
	fromMe                             bool
}

func (acc *Account) storedOrigin(id string) (o storedOrigin, ok bool) {
	if id == "" {
		return o, false
	}
	err := acc.db.QueryRow(`SELECT COALESCE(jid, ''), COALESCE(from_me, 0), COALESCE(sender_jid, ''), COALESCE(wire_sender, ''), COALESCE(quoted_id, '')
		FROM messages WHERE id = ?`, id).Scan(&o.chat, &o.fromMe, &o.sender, &o.wireSender, &o.quotedID)
	return o, err == nil
}

// samePerson compares two users that may be named by phone number and by LID.
func (acc *Account) samePerson(a, b types.JID) bool {
	a, b = a.ToNonAD(), b.ToNonAD()
	if a.IsEmpty() || b.IsEmpty() {
		return false
	}
	return a == b || acc.storeTwin(a) == b || acc.storeTwin(b) == a
}

// isSender reports whether v was sent by the person stored under any of names.
func (acc *Account) isSender(v *events.Message, names ...string) bool {
	for _, name := range names {
		stored, err := types.ParseJID(name)
		if name == "" || err != nil {
			continue
		}
		if acc.samePerson(stored, v.Info.Sender) || acc.samePerson(stored, v.Info.SenderAlt) {
			return true
		}
	}
	return false
}

// sentByAuthor reports whether v comes from whoever sent the stored message
// targetID in the same chat. WA Web drops an edit or a delete that doesn't
// (WAWebDBProcessEditProtocolMsgs, WAWebDBProcessRevokeMsgs): the server
// can't see whose message it names.
func (acc *Account) sentByAuthor(v *events.Message, targetID string) bool {
	chat, _ := acc.resolveLIDChat(v)
	target, ok := acc.storedOrigin(targetID)
	if !ok || !acc.inChat(target, chat) {
		return false
	}
	return acc.isAuthor(v, chat, target)
}

func (acc *Account) inChat(target storedOrigin, chat types.JID) bool {
	if target.chat == chat.String() {
		return true
	}
	stored, err := types.ParseJID(target.chat)
	return err == nil && acc.samePerson(stored, chat)
}

func (acc *Account) isAuthor(v *events.Message, chat types.JID, target storedOrigin) bool {
	if target.fromMe || v.Info.IsFromMe {
		return target.fromMe == v.Info.IsFromMe
	}
	switch chat.Server {
	case types.DefaultUserServer, types.HiddenUserServer, types.BotServer, types.HostedServer, types.HostedLIDServer:
		return true
	}
	return acc.isSender(v, target.sender, target.wireSender)
}

// mayRevoke is sentByAuthor for a delete for everyone, with WA Web's two other
// cases: a group admin may delete anyone's message there, but only with the
// stanza stamped as an admin's (the server checks that one), and whoever asked
// a bot something may delete its answer.
func (acc *Account) mayRevoke(v *events.Message, targetID string) bool {
	chat, _ := acc.resolveLIDChat(v)
	target, ok := acc.storedOrigin(targetID)
	if !ok || !acc.inChat(target, chat) {
		return false
	}
	if v.Info.Edit == types.EditAttributeAdminRevoke {
		return chat.Server == types.GroupServer
	}
	if acc.isAuthor(v, chat, target) {
		return true
	}
	sender, err := types.ParseJID(target.sender)
	if err != nil || !sender.IsBot() {
		return false
	}
	question, ok := acc.storedOrigin(target.quotedID)
	return ok && acc.inChat(question, chat) && acc.isAuthor(v, chat, question)
}

func refusedChange(what string, v *events.Message, targetID string) {
	log.Printf("Ignored the %s of %s: %s isn't its sender, or it isn't stored here", what, targetID, v.Info.Sender)
}
