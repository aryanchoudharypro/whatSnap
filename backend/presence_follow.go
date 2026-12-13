package main

import (
	"log"
	"sync"

	"go.mau.fi/whatsmeow/types"
)

// presenceFollow remembers the chat whose presence the UI shows, so it can be
// (re)subscribed once the server has our "available": WhatsApp sends no
// presence updates to a client it sees as unavailable, and going unavailable
// (idle, window hidden, reconnect) drops every subscription.
type presenceFollow struct {
	sync.Mutex
	chat      types.JID
	available bool
}

// open records the chat the user opened and says whether to subscribe now.
func (p *presenceFollow) open(jid types.JID) bool {
	p.Lock()
	defer p.Unlock()
	p.chat = jid
	return p.available
}

// setAvailable records whether the server has our "available" and, when it
// now does, returns the open chat to subscribe (empty if none).
func (p *presenceFollow) setAvailable(on bool) types.JID {
	p.Lock()
	defer p.Unlock()
	p.available = on
	if !on {
		return types.EmptyJID
	}
	return p.chat
}

// isOpen says whether jid is the chat whose presence the UI shows.
func (p *presenceFollow) isOpen(jid types.JID) bool {
	p.Lock()
	defer p.Unlock()
	return p.chat == jid
}

// followPresence subscribes the chat's presence, or its group's online count.
func (acc *Account) followPresence(jid types.JID) {
	log.Printf("Following the presence of the open chat %s", jid)
	acc.openGroupPresence(jid)
	acc.subscribeUserPresence(jid)
}

// presenceConfirmed runs once the server has accepted our "available".
func (acc *Account) presenceConfirmed() {
	// An "unavailable" sent meanwhile wins: subscribing now would be wasted
	// and then deduplicated when we really come back.
	acc.desiredPresenceMu.Lock()
	still := acc.sentPresence == types.PresenceAvailable
	acc.desiredPresenceMu.Unlock()
	if !still {
		return
	}
	if jid := acc.presenceFollow.setAvailable(true); !jid.IsEmpty() {
		acc.followPresence(jid)
	}
}
