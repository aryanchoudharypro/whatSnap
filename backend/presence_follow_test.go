package main

import (
	"testing"

	"go.mau.fi/whatsmeow/types"
)

func TestPresenceFollowWaitsForAvailable(t *testing.T) {
	var p presenceFollow
	chat := types.NewJID("123", types.DefaultUserServer)
	if p.open(chat) {
		t.Fatal("subscribed while the server still sees us unavailable")
	}
	if got := p.setAvailable(true); got != chat {
		t.Fatalf("going available didn't hand back the open chat: %v", got)
	}
	if !p.open(chat) {
		t.Fatal("a chat opened while available wasn't subscribed")
	}
}

func TestPresenceFollowResubscribesAfterIdle(t *testing.T) {
	var p presenceFollow
	chat := types.NewJID("123", types.DefaultUserServer)
	p.setAvailable(true)
	p.open(chat)
	if got := p.setAvailable(false); !got.IsEmpty() {
		t.Fatalf("going unavailable asked to subscribe %v", got)
	}
	if got := p.setAvailable(true); got != chat {
		t.Fatalf("coming back from idle didn't resubscribe the open chat: %v", got)
	}
}

func TestPresenceFollowNothingOpen(t *testing.T) {
	var p presenceFollow
	if got := p.setAvailable(true); !got.IsEmpty() {
		t.Fatalf("subscribed %v with no chat open", got)
	}
}
