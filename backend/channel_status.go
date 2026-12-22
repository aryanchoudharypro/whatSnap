package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"strings"
	"sync"
	"time"

	"go.mau.fi/whatsmeow"
	waBinary "go.mau.fi/whatsmeow/binary"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	"google.golang.org/protobuf/proto"
)

// Channel statuses, as WA Web keeps them (WAWebNewsletterStatusFetchAction,
// WAWebHandleNewsletterStatus): fetched per followed channel with
// <statuses>, then kept current by the <status> stanzas channels push, stored
// locally with our own "seen" mark and like, and shown in the Status tab next
// to people's updates.

const (
	channelStatusPrefix = "channelstatus_"
	// WA Web throttles a channel's refetch to once in 10 s; the Status tab
	// asks every time it is opened, so we keep the fetched list a little
	// longer and let the pushed stanzas fill in between.
	channelStatusTTL = 2 * time.Minute
	// web_channel_status_likes_sending_enabled
	flagChannelStatusLikes = 32428
)

var channelStatusFetched sync.Map // *Account -> *channelStatusFetch

type channelStatusFetch struct {
	mu      sync.Mutex
	fetched time.Time
}

func channelStatusID(channel string, msgID types.MessageID) string {
	return channelStatusPrefix + channel + "_" + string(msgID)
}

func isChannelStatusID(id string) bool {
	return strings.HasPrefix(id, channelStatusPrefix)
}

func (acc *Account) ensureChannelStatusTable() {
	acc.db.Exec(`CREATE TABLE IF NOT EXISTS channel_statuses (
		id TEXT PRIMARY KEY,
		channel_jid TEXT NOT NULL,
		msg_id TEXT NOT NULL,
		server_id INTEGER NOT NULL DEFAULT 0,
		timestamp INTEGER NOT NULL DEFAULT 0,
		raw BLOB,
		text TEXT NOT NULL DEFAULT '',
		media_type TEXT NOT NULL DEFAULT '',
		media_mimetype TEXT NOT NULL DEFAULT '',
		media_path TEXT NOT NULL DEFAULT '',
		viewed INTEGER NOT NULL DEFAULT 0,
		my_reaction TEXT NOT NULL DEFAULT ''
	)`)
}

// channelStatusContent is what the Status tab shows of a channel status:
// its text or caption, and what kind of media it carries.
func channelStatusContent(msg *waE2E.Message) (text, mediaType, mimetype string) {
	msg = unwrapMessage(msg)
	if msg == nil {
		return "", "", ""
	}
	switch {
	case msg.GetImageMessage() != nil:
		m := msg.GetImageMessage()
		return strings.TrimSpace(m.GetCaption()), "image", m.GetMimetype()
	case msg.GetVideoMessage() != nil:
		m := msg.GetVideoMessage()
		return strings.TrimSpace(m.GetCaption()), "video", m.GetMimetype()
	case msg.GetAudioMessage() != nil:
		m := msg.GetAudioMessage()
		if m.GetPTT() {
			return "", "voice", m.GetMimetype()
		}
		return "", "audio", m.GetMimetype()
	case msg.GetExtendedTextMessage() != nil:
		return strings.TrimSpace(msg.GetExtendedTextMessage().GetText()), "", ""
	case msg.GetConversation() != "":
		return strings.TrimSpace(msg.GetConversation()), "", ""
	}
	return "", "", ""
}

// storeChannelStatus keeps one channel status, leaving our own seen mark,
// like and downloaded file alone when it is already here. It reports
// whether the status is new.
func (acc *Account) storeChannelStatus(channel string, msgID types.MessageID, serverID types.MessageServerID, ts time.Time, msg *waE2E.Message) (string, bool) {
	text, mediaType, mimetype := channelStatusContent(msg)
	if text == "" && mediaType == "" {
		return "", false
	}
	raw, err := proto.Marshal(msg)
	if err != nil {
		return "", false
	}
	id := channelStatusID(channel, msgID)
	var exists int
	acc.db.QueryRow(`SELECT COUNT(*) FROM channel_statuses WHERE id = ?`, id).Scan(&exists)
	_, err = acc.db.Exec(`INSERT INTO channel_statuses (id, channel_jid, msg_id, server_id, timestamp, raw, text, media_type, media_mimetype)
		VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
		ON CONFLICT(id) DO UPDATE SET server_id = excluded.server_id, timestamp = excluded.timestamp, raw = excluded.raw,
			text = excluded.text, media_type = excluded.media_type, media_mimetype = excluded.media_mimetype`,
		id, channel, string(msgID), int64(serverID), ts.Unix(), raw, text, mediaType, mimetype)
	if err != nil {
		log.Printf("Channel status %s not stored: %v", id, err)
		return "", false
	}
	return id, exists == 0
}

func (acc *Account) removeChannelStatus(id string) {
	var path string
	acc.db.QueryRow(`SELECT media_path FROM channel_statuses WHERE id = ?`, id).Scan(&path)
	acc.db.Exec(`DELETE FROM channel_statuses WHERE id = ?`, id)
	if path != "" {
		os.Remove(path)
	}
}

func (acc *Account) purgeExpiredChannelStatuses() {
	cutoff := time.Now().Add(-24 * time.Hour).Unix()
	rows, err := acc.db.Query(`SELECT id FROM channel_statuses WHERE timestamp <= ?
		OR channel_jid NOT IN (SELECT jid FROM chats WHERE COALESCE(is_channel, 0) = 1)`, cutoff)
	if err != nil {
		return
	}
	var ids []string
	for rows.Next() {
		var id string
		if rows.Scan(&id) == nil {
			ids = append(ids, id)
		}
	}
	rows.Close()
	for _, id := range ids {
		acc.removeChannelStatus(id)
	}
}

// refreshChannelStatuses asks each followed channel for its statuses, like
// WA Web's fetchNewsletterStatuses, unless that was done a moment ago. A
// status the server no longer lists was deleted by the channel. It reports
// whether anything changed.
func (acc *Account) refreshChannelStatuses(force bool) bool {
	if !acc.serverFlagOn(flagChannelStatusView) {
		return false
	}
	v, _ := channelStatusFetched.LoadOrStore(acc, &channelStatusFetch{})
	f := v.(*channelStatusFetch)
	f.mu.Lock()
	defer f.mu.Unlock()
	if !force && time.Since(f.fetched) < channelStatusTTL {
		return false
	}
	var channels []string
	rows, err := acc.db.Query(`SELECT jid FROM chats WHERE COALESCE(is_channel, 0) = 1 AND jid LIKE '%@newsletter'`)
	if err == nil {
		for rows.Next() {
			var jid string
			if rows.Scan(&jid) == nil {
				channels = append(channels, jid)
			}
		}
		rows.Close()
	}
	cutoff := time.Now().Add(-24 * time.Hour)
	changed := false
	for _, channel := range channels {
		jid, err := types.ParseJID(channel)
		if err != nil {
			continue
		}
		ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
		statuses, err := acc.wa().GetNewsletterStatuses(ctx, jid, &whatsmeow.GetNewsletterMessagesParams{Count: 30})
		cancel()
		if err != nil {
			log.Printf("Channel statuses for %s didn't load: %v", jid, err)
			continue
		}
		listed := map[string]bool{}
		for _, st := range statuses {
			if st.Message == nil || st.Timestamp.Before(cutoff) {
				continue
			}
			id, isNew := acc.storeChannelStatus(channel, st.MessageID, st.MessageServerID, st.Timestamp, st.Message)
			if id != "" {
				listed[id] = true
			}
			changed = changed || isNew
		}
		var gone []string
		if rows, err := acc.db.Query(`SELECT id FROM channel_statuses WHERE channel_jid = ?`, channel); err == nil {
			for rows.Next() {
				var id string
				if rows.Scan(&id) == nil && !listed[id] {
					gone = append(gone, id)
				}
			}
			rows.Close()
		}
		for _, id := range gone {
			acc.removeChannelStatus(id)
			changed = true
		}
	}
	f.fetched = time.Now()
	return changed
}

// channelStatusGroups is WA Web's channel status rows in Updates: each
// followed channel's statuses from the last 24 hours, oldest first, with
// whether we've seen each one, as Status tab groups.
func (acc *Account) channelStatusGroups() []map[string]interface{} {
	if !acc.serverFlagOn(flagChannelStatusView) {
		return nil
	}
	acc.purgeExpiredChannelStatuses()
	canLike := acc.serverFlagOn(flagChannelStatusLikes)
	rows, err := acc.db.Query(`SELECT cs.id, cs.channel_jid, COALESCE(c.name, ''), cs.timestamp, cs.raw, cs.text,
			cs.media_type, cs.media_mimetype, cs.media_path, cs.viewed, cs.my_reaction
		FROM channel_statuses cs LEFT JOIN chats c ON c.jid = cs.channel_jid
		ORDER BY cs.timestamp ASC`)
	if err != nil {
		return nil
	}
	type group struct {
		name  string
		items []map[string]interface{}
	}
	var order []string
	groups := map[string]*group{}
	for rows.Next() {
		var id, channel, name, text, mediaType, mimetype, mediaPath, reaction string
		var ts int64
		var raw []byte
		var viewed bool
		if rows.Scan(&id, &channel, &name, &ts, &raw, &text, &mediaType, &mimetype, &mediaPath, &viewed, &reaction) != nil {
			continue
		}
		g, ok := groups[channel]
		if !ok {
			if name == "" {
				name = channel
			}
			g = &group{name: name}
			groups[channel] = g
			order = append(order, channel)
		}
		var background, textColor uint32
		var font int32
		if mediaType == "" {
			background, textColor, font = textStatusColors(raw)
		}
		g.items = append(g.items, map[string]interface{}{
			"id": id, "text": text, "mediaType": mediaType, "mediaMimetype": mimetype,
			"mediaFilename": "", "mediaPath": mediaPath, "timestamp": ts, "viewed": viewed,
			"viewers": 0, "myReaction": reaction, "background": background, "textColor": textColor, "font": font,
			"channel": true, "canLike": canLike,
		})
	}
	rows.Close()
	muted := acc.statusMuted()
	out := make([]map[string]interface{}, 0, len(order))
	for _, channel := range order {
		g := groups[channel]
		allViewed := true
		for _, it := range g.items {
			if !it["viewed"].(bool) {
				allViewed = false
			}
		}
		out = append(out, map[string]interface{}{
			"posterJid": channel, "posterName": g.name + " (channel)", "fromMe": false,
			"allViewed": allViewed, "muted": muted[channel], "statuses": g.items, "channel": true,
		})
	}
	return out
}

// receiveChannelStatus handles a <status> a followed channel pushed, as
// WAWebHandleNewsletterStatus does: a new status joins the Status tab right
// away, a revoked one leaves it. It is never a post in the channel itself.
func (acc *Account) receiveChannelStatus(v *events.Message) {
	channel := v.Info.Chat.ToNonAD().String()
	id := channelStatusID(channel, v.Info.ID)
	if v.Info.Edit == types.EditAttributeAdminRevoke || v.Info.Edit == types.EditAttributeSenderRevoke {
		acc.removeChannelStatus(id)
		acc.broadcastEvent("status_deleted", map[string]interface{}{"id": id})
		return
	}
	if !acc.serverFlagOn(flagChannelStatusView) || v.Message == nil {
		return
	}
	ts := v.Info.Timestamp
	if ts.Before(time.Now().Add(-24 * time.Hour)) {
		return
	}
	stored, isNew := acc.storeChannelStatus(channel, v.Info.ID, v.Info.ServerID, ts, v.Message)
	if stored == "" || !isNew {
		return
	}
	text, mediaType, _ := channelStatusContent(v.Message)
	var name string
	acc.db.QueryRow(`SELECT COALESCE(name, '') FROM chats WHERE jid = ?`, channel).Scan(&name)
	if name == "" {
		name = channel
	}
	var background, textColor uint32
	var font int32
	if mediaType == "" {
		if raw, err := proto.Marshal(v.Message); err == nil {
			background, textColor, font = textStatusColors(raw)
		}
	}
	log.Printf("Channel status %s arrived from %s", v.Info.ID, channel)
	acc.broadcastEvent("status_update", map[string]interface{}{
		"id": stored, "posterJid": channel, "posterName": name + " (channel)", "fromMe": false, "text": text,
		"mediaType": mediaType, "timestamp": ts.Unix(), "background": background, "textColor": textColor,
		"font": font, "channel": true, "canLike": acc.serverFlagOn(flagChannelStatusLikes),
	})
}

type channelStatusRef struct {
	channel  types.JID
	msgID    string
	serverID int64
}

func (acc *Account) channelStatusRef(id string) (channelStatusRef, bool) {
	var channel, msgID string
	var serverID int64
	if acc.db.QueryRow(`SELECT channel_jid, msg_id, server_id FROM channel_statuses WHERE id = ?`, id).
		Scan(&channel, &msgID, &serverID) != nil {
		return channelStatusRef{}, false
	}
	jid, err := types.ParseJID(channel)
	if err != nil {
		return channelStatusRef{}, false
	}
	return channelStatusRef{channel: jid, msgID: msgID, serverID: serverID}, true
}

// markChannelStatusViewed is WA Web's sendNewsletterStatusViewReceipt: a
// view receipt of class status naming the status by server id, then the
// status is seen here.
func (acc *Account) markChannelStatusViewed(id string) {
	res, err := acc.db.Exec(`UPDATE channel_statuses SET viewed = 1 WHERE id = ? AND viewed = 0`, id)
	if err != nil {
		return
	}
	if n, _ := res.RowsAffected(); n == 0 {
		return
	}
	ref, ok := acc.channelStatusRef(id)
	if !ok || ref.serverID <= 0 {
		return
	}
	go func() {
		ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
		defer cancel()
		err := acc.wa().DangerousInternals().SendNode(ctx, waBinary.Node{
			Tag: "receipt",
			Attrs: waBinary.Attrs{
				"to": ref.channel, "id": ref.msgID, "type": "view", "class": "status",
			},
			Content: []waBinary.Node{{Tag: "list", Content: []waBinary.Node{{
				Tag: "item", Attrs: waBinary.Attrs{"server_id": ref.serverID},
			}}}},
		})
		if err != nil {
			log.Printf("Channel status view receipt for %s not sent: %v", ref.msgID, err)
		}
	}()
}

// likeChannelStatus is WA Web's sendNewsletterStatusReaction: a <status
// type="reaction"> naming the status by server id, or the same with
// edit="7" and an empty reaction to take the like back.
func (acc *Account) likeChannelStatus(id string, liked bool) {
	go func() {
		ref, ok := acc.channelStatusRef(id)
		if !ok || ref.serverID <= 0 {
			acc.broadcastEvent("error", map[string]string{"message": "That status update isn't here any more."})
			return
		}
		if !acc.serverFlagOn(flagChannelStatusLikes) {
			acc.broadcastEvent("error", map[string]string{"message": "Liking channel status updates isn't available for this account yet."})
			return
		}
		emoji := ""
		if liked {
			emoji = whatsmeow.StatusLikeEmoji
		}
		reaction := waBinary.Node{Tag: "reaction"}
		attrs := waBinary.Attrs{
			"to": ref.channel, "id": string(acc.wa().GenerateMessageID()), "server_id": ref.serverID, "type": "reaction",
		}
		if liked {
			reaction.Attrs = waBinary.Attrs{"code": emoji}
		} else {
			attrs["edit"] = string(types.EditAttributeSenderRevoke)
		}
		reqID := attrs["id"].(string)
		di := acc.wa().DangerousInternals()
		respCh := di.WaitResponse(reqID)
		ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
		defer cancel()
		if err := di.SendNode(ctx, waBinary.Node{Tag: "status", Attrs: attrs, Content: []waBinary.Node{reaction}}); err != nil {
			di.CancelResponse(reqID, respCh)
			acc.broadcastEvent("error", map[string]string{"message": "Couldn't like the status: " + sendErrorText(err)})
			return
		}
		select {
		case ack := <-respCh:
			if errCode, ok := ack.Attrs["error"]; ok {
				acc.broadcastEvent("error", map[string]string{"message": fmt.Sprintf("Couldn't like the status (server error %v).", errCode)})
				return
			}
		case <-ctx.Done():
			di.CancelResponse(reqID, respCh)
			acc.broadcastEvent("error", map[string]string{"message": "Couldn't like the status: no answer from WhatsApp."})
			return
		}
		acc.db.Exec(`UPDATE channel_statuses SET my_reaction = ? WHERE id = ?`, emoji, id)
		acc.broadcastEvent("status_reacted", map[string]interface{}{"id": id, "emoji": emoji, "like": true})
	}()
}

// prepareChannelStatusMedia downloads a channel status's photo, video or
// audio. Channel media isn't end-to-end encrypted, so the stored message
// is all it takes; the file is kept until the status goes.
func (acc *Account) prepareChannelStatusMedia(id string) (path, mediaType, mimetype string, err error) {
	var raw []byte
	var cached string
	if err = acc.db.QueryRow(`SELECT raw, media_path, media_type, media_mimetype FROM channel_statuses WHERE id = ?`, id).
		Scan(&raw, &cached, &mediaType, &mimetype); err != nil {
		return "", "", "", fmt.Errorf("that status update isn't here any more")
	}
	if cached != "" {
		if _, statErr := os.Stat(cached); statErr == nil {
			return cached, mediaType, mimetype, nil
		}
	}
	path, mediaType, mimetype, _, err = acc.downloadRawMediaToFile(whatsmeow.WithMediaDownloadMode(context.Background(), true), id, raw, nil)
	if err != nil {
		return "", "", "", err
	}
	acc.db.Exec(`UPDATE channel_statuses SET media_path = ? WHERE id = ?`, path, id)
	return path, mediaType, mimetype, nil
}
