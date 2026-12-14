package main

import (
	"context"
	"log"
	"sync"
	"time"

	"go.mau.fi/whatsmeow/types"
)

type presenceTracker struct {
	sendMu sync.Mutex

	mu         sync.Mutex
	desired    types.Presence
	sent       types.Presence
	readTimer  *time.Timer
	activeJIDs []types.JID
	subscribed map[types.JID]struct{}
}

func (p *presenceTracker) init() {
	p.mu.Lock()
	p.desired = types.PresenceUnavailable
	p.subscribed = make(map[types.JID]struct{})
	p.mu.Unlock()
}

func (p *presenceTracker) setDesired(state types.Presence) {
	p.mu.Lock()
	p.desired = state
	p.mu.Unlock()
}

func (p *presenceTracker) setActiveUsers(jids []types.JID) {
	var clean []types.JID
	for _, jid := range jids {
		jid = jid.ToNonAD()
		if jid.Server != types.DefaultUserServer && jid.Server != types.HiddenUserServer {
			continue
		}
		dup := false
		for _, prev := range clean {
			if prev == jid {
				dup = true
				break
			}
		}
		if !dup {
			clean = append(clean, jid)
		}
	}
	p.mu.Lock()
	p.activeJIDs = clean
	p.mu.Unlock()
}

func (p *presenceTracker) forgetSubscriptions() {
	p.mu.Lock()
	clear(p.subscribed)
	p.mu.Unlock()
}

// syncDesired serializes SendPresence calls so an earlier unavailable send can
// never overwrite a newer available state on the server.
func (p *presenceTracker) syncDesired(
	force bool,
	sendFn func(context.Context, types.Presence) error,
	subscribeFn func(context.Context, types.JID) error,
	onUnavailable func(),
	isOwn func(types.JID) bool,
) {
	p.sendMu.Lock()
	defer p.sendMu.Unlock()

	p.mu.Lock()
	state := p.desired
	if !force && state == p.sent {
		p.mu.Unlock()
		return
	}
	p.mu.Unlock()

	if state == types.PresenceUnavailable {
		p.forgetSubscriptions()
		if onUnavailable != nil {
			onUnavailable()
		}
	}
	if err := sendFn(context.Background(), state); err != nil {
		log.Printf("SendPresence(%s) failed: %v", state, err)
		p.mu.Lock()
		p.sent = ""
		p.mu.Unlock()
		return
	}

	p.mu.Lock()
	p.sent = state
	pending := append([]types.JID(nil), p.activeJIDs...)
	p.mu.Unlock()

	if state == types.PresenceAvailable {
		for _, jid := range pending {
			p.subscribeLocked(jid, subscribeFn, isOwn)
		}
	}
}

// ensureAvailableForRead temporarily marks the session available before
// sending a read receipt, then restores desired presence after hold.
func (p *presenceTracker) ensureAvailableForRead(
	hold time.Duration,
	sendFn func(context.Context, types.Presence) error,
	onHoldExpired func(),
) {
	p.sendMu.Lock()
	defer p.sendMu.Unlock()

	p.mu.Lock()
	if p.readTimer != nil {
		p.readTimer.Stop()
	}
	p.readTimer = time.AfterFunc(hold, onHoldExpired)
	if p.sent == types.PresenceAvailable {
		p.mu.Unlock()
		return
	}
	p.mu.Unlock()

	if err := sendFn(context.Background(), types.PresenceAvailable); err != nil {
		log.Printf("SendPresence(available) before a read receipt failed: %v", err)
		p.mu.Lock()
		p.sent = ""
		p.mu.Unlock()
		return
	}
	p.mu.Lock()
	p.sent = types.PresenceAvailable
	p.mu.Unlock()
}

// subscribeUsers ensures the session is available before subscribing so
// WhatsApp does not silently drop subscriptions while we appear offline.
func (p *presenceTracker) subscribeUsers(
	jids []types.JID,
	sendFn func(context.Context, types.Presence) error,
	subscribeFn func(context.Context, types.JID) error,
	isOwn func(types.JID) bool,
) {
	if len(jids) == 0 {
		return
	}

	p.sendMu.Lock()
	defer p.sendMu.Unlock()

	p.mu.Lock()
	sent := p.sent
	desired := p.desired
	p.mu.Unlock()

	if sent != types.PresenceAvailable {
		if desired != types.PresenceAvailable {
			return
		}
		if err := sendFn(context.Background(), types.PresenceAvailable); err != nil {
			log.Printf("SendPresence(available) before subscribe failed: %v", err)
			p.mu.Lock()
			p.sent = ""
			p.mu.Unlock()
			return
		}
		p.mu.Lock()
		p.sent = types.PresenceAvailable
		p.mu.Unlock()
	}

	for _, jid := range jids {
		p.subscribeLocked(jid, subscribeFn, isOwn)
	}
}

func (p *presenceTracker) subscribeLocked(
	jid types.JID,
	subscribeFn func(context.Context, types.JID) error,
	isOwn func(types.JID) bool,
) {
	if jid.Server != types.DefaultUserServer && jid.Server != types.HiddenUserServer {
		return
	}
	jid = jid.ToNonAD()
	if isOwn != nil && isOwn(jid) {
		return
	}

	p.mu.Lock()
	if p.subscribed == nil {
		p.subscribed = make(map[types.JID]struct{})
	}
	if _, already := p.subscribed[jid]; already {
		p.mu.Unlock()
		return
	}
	p.mu.Unlock()

	if err := subscribeFn(context.Background(), jid); err != nil {
		log.Printf("Error subscribing to presence: %v", err)
		return
	}

	p.mu.Lock()
	p.subscribed[jid] = struct{}{}
	p.mu.Unlock()
}
