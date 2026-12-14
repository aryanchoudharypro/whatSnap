package main

import (
	"context"
	"errors"
	"slices"
	"sync"
	"testing"

	"go.mau.fi/whatsmeow/types"
)

func TestPresenceDefersSubscribeUntilAvailable(t *testing.T) {
	var p presenceTracker
	p.init()

	lid := types.NewJID("1234567890", types.HiddenUserServer)
	pn := types.NewJID("628123456789", types.DefaultUserServer)
	var events []string
	sendFn := func(_ context.Context, state types.Presence) error {
		events = append(events, "presence:"+string(state))
		return nil
	}
	subFn := func(_ context.Context, jid types.JID) error {
		events = append(events, "sub:"+jid.String())
		return nil
	}

	p.setActiveUsers([]types.JID{lid, pn})
	p.subscribeUsers([]types.JID{lid, pn}, sendFn, subFn, nil)
	if len(events) != 0 {
		t.Fatalf("subscribed while unavailable: %v", events)
	}

	p.setDesired(types.PresenceAvailable)
	p.syncDesired(false, sendFn, subFn, nil, nil)

	want := []string{"presence:available", "sub:" + lid.String(), "sub:" + pn.String()}
	if !slices.Equal(events, want) {
		t.Fatalf("events = %v, want %v", events, want)
	}
}

func TestPresenceFlushesAvailableBeforeSubscribeAndDeduplicates(t *testing.T) {
	var p presenceTracker
	p.init()

	lid := types.NewJID("1234567890", types.HiddenUserServer)
	pn := types.NewJID("628123456789", types.DefaultUserServer)
	var events []string
	sendFn := func(_ context.Context, state types.Presence) error {
		events = append(events, "presence:"+string(state))
		return nil
	}
	subFn := func(_ context.Context, jid types.JID) error {
		events = append(events, "sub:"+jid.String())
		return nil
	}

	p.setDesired(types.PresenceAvailable)
	p.setActiveUsers([]types.JID{lid, pn, lid})
	p.subscribeUsers([]types.JID{lid, pn}, sendFn, subFn, nil)

	want := []string{"presence:available", "sub:" + lid.String(), "sub:" + pn.String()}
	if !slices.Equal(events, want) {
		t.Fatalf("events = %v, want %v", events, want)
	}

	p.subscribeUsers([]types.JID{lid, pn}, sendFn, subFn, nil)
	if len(events) != 3 {
		t.Fatalf("expected deduplicated subscribe, got %v", events)
	}
}

func TestPresenceResubscribesAfterUnavailableAndRetryAfterError(t *testing.T) {
	var p presenceTracker
	p.init()

	target := types.NewJID("628123456789", types.DefaultUserServer)
	failNext := true
	var subCount int
	var unavailableCallbacks int
	sendFn := func(_ context.Context, state types.Presence) error {
		if failNext && state == types.PresenceAvailable {
			failNext = false
			return errors.New("no push name")
		}
		return nil
	}
	subFn := func(_ context.Context, _ types.JID) error {
		subCount++
		return nil
	}

	p.setActiveUsers([]types.JID{target})
	p.setDesired(types.PresenceAvailable)
	p.syncDesired(false, sendFn, subFn, nil, nil)
	if subCount != 0 {
		t.Fatalf("subscribed despite SendPresence error: %d", subCount)
	}

	p.syncDesired(false, sendFn, subFn, nil, nil)
	if subCount != 1 {
		t.Fatalf("expected 1 subscribe after retry, got %d", subCount)
	}

	p.setDesired(types.PresenceUnavailable)
	p.syncDesired(false, sendFn, subFn, func() { unavailableCallbacks++ }, nil)
	if unavailableCallbacks != 1 {
		t.Fatalf("expected unavailable callback, got %d", unavailableCallbacks)
	}

	p.setDesired(types.PresenceAvailable)
	p.syncDesired(false, sendFn, subFn, nil, nil)
	if subCount != 2 {
		t.Fatalf("expected re-subscribe after returning available, got %d", subCount)
	}
}

func TestPresenceSerializesConcurrentConnectAndAvailable(t *testing.T) {
	var p presenceTracker
	p.init()

	var mu sync.Mutex
	var sent []types.Presence
	sendFn := func(_ context.Context, state types.Presence) error {
		mu.Lock()
		sent = append(sent, state)
		mu.Unlock()
		return nil
	}
	subFn := func(_ context.Context, _ types.JID) error { return nil }

	var wg sync.WaitGroup
	wg.Add(2)
	go func() {
		defer wg.Done()
		p.syncDesired(true, sendFn, subFn, nil, nil)
	}()
	go func() {
		defer wg.Done()
		p.setDesired(types.PresenceAvailable)
		p.syncDesired(false, sendFn, subFn, nil, nil)
	}()
	wg.Wait()

	if len(sent) == 0 || sent[len(sent)-1] != types.PresenceAvailable {
		t.Fatalf("last sent presence = %v, want %s", sent, types.PresenceAvailable)
	}
}
