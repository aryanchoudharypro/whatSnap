package main

import (
	"context"
	"encoding/json"
	"fmt"
	"log"
	"net"
	"strings"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/proto/waCommon"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/proto/waWeb"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	"google.golang.org/protobuf/proto"
)

type eventRSVP struct {
	response    waE2E.EventResponseMessage_EventResponseType
	extraGuests int
}

var eventResponseNames = map[string]waE2E.EventResponseMessage_EventResponseType{
	"going":     waE2E.EventResponseMessage_GOING,
	"not_going": waE2E.EventResponseMessage_NOT_GOING,
	"maybe":     waE2E.EventResponseMessage_MAYBE,
}

func eventResponseName(r waE2E.EventResponseMessage_EventResponseType) string {
	for name, t := range eventResponseNames {
		if t == r {
			return name
		}
	}
	return ""
}

func (acc *Account) loadEvent(eventID string) (*waE2E.EventMessage, bool) {
	var raw []byte
	if acc.db.QueryRow(`SELECT raw FROM messages WHERE id = ?`, eventID).Scan(&raw) != nil || len(raw) == 0 {
		return nil, false
	}
	msg := &waE2E.Message{}
	if proto.Unmarshal(raw, msg) != nil {
		return nil, false
	}
	event := unwrapMessage(msg).GetEventMessage()
	return event, event != nil
}

func storeEventResponse(ex sqlExecer, eventID, responder string, resp *waE2E.EventResponseMessage, ts int64) {
	if eventID == "" || responder == "" || resp == nil {
		return
	}
	if ms := resp.GetTimestampMS(); ms > 0 {
		ts = ms / 1000
	}
	if _, err := ex.Exec(`INSERT INTO event_responses (event_id, responder, response, extra_guests, timestamp) VALUES (?, ?, ?, ?, ?)
		ON CONFLICT(event_id, responder) DO UPDATE SET response=excluded.response, extra_guests=excluded.extra_guests, timestamp=excluded.timestamp
		WHERE excluded.timestamp >= event_responses.timestamp`,
		eventID, responder, int32(resp.GetResponse()), resp.GetExtraGuestCount(), ts); err != nil {
		log.Printf("storing RSVP for event %s failed: %v", eventID, err)
	}
}

func (acc *Account) eventResponses(eventID string) map[string]eventRSVP {
	responses := map[string]eventRSVP{}
	rows, err := acc.db.Query(`SELECT responder, response, extra_guests FROM event_responses WHERE event_id = ?`, eventID)
	if err != nil {
		return responses
	}
	defer rows.Close()
	for rows.Next() {
		var responder string
		var response int32
		var extra int
		if rows.Scan(&responder, &response, &extra) == nil {
			responses[responder] = eventRSVP{waE2E.EventResponseMessage_EventResponseType(response), extra}
		}
	}
	return responses
}

func eventResponsesText(responses map[string]eventRSVP, me string) string {
	var going, guests, maybe, notGoing int
	for _, r := range responses {
		switch r.response {
		case waE2E.EventResponseMessage_GOING:
			going++
			guests += r.extraGuests
		case waE2E.EventResponseMessage_MAYBE:
			maybe++
		case waE2E.EventResponseMessage_NOT_GOING:
			notGoing++
		}
	}
	if going+maybe+notGoing == 0 {
		return "No responses yet."
	}
	goingText := fmt.Sprintf("%d going", going+guests)
	switch {
	case guests == 1:
		goingText += " (including 1 guest)"
	case guests > 1:
		goingText += fmt.Sprintf(" (including %d guests)", guests)
	}
	text := fmt.Sprintf("%s, %d maybe, %d can't go.", goingText, maybe, notGoing)
	switch responses[me].response {
	case waE2E.EventResponseMessage_GOING:
		text += " You're going."
	case waE2E.EventResponseMessage_MAYBE:
		text += " You said maybe."
	case waE2E.EventResponseMessage_NOT_GOING:
		text += " You can't go."
	}
	return text
}

func (acc *Account) eventResultsForMessage(id string) string {
	event, ok := acc.loadEvent(id)
	if !ok || event.GetIsCanceled() {
		return ""
	}
	return eventResponsesText(acc.eventResponses(id), acc.ownVoterKey())
}

func (acc *Account) decryptEventResponse(v *events.Message) (*waE2E.EventResponseMessage, error) {
	evt := *v
	evt.Message = unwrapMessage(v.Message)
	return acc.wa().DecryptEventResponse(context.Background(), &evt)
}

func (acc *Account) applyEventResponse(v *events.Message) {
	eventID := unwrapMessage(v.Message).GetEncEventResponseMessage().GetEventCreationMessageKey().GetID()
	resp, err := acc.decryptEventResponse(v)
	if err != nil {
		log.Printf("RSVP to event %s couldn't be decrypted: %v", eventID, err)
		return
	}
	storeEventResponse(acc.db, eventID, acc.pollVoterKey(v.Info.Sender), resp, v.Info.Timestamp.Unix())
	chat, _ := acc.resolveLIDChat(v)
	acc.broadcastPollResults(chat.String(), eventID)
}

func (acc *Account) historyEventResponses(exec sqlExecer, chat types.JID, webMsg *waWeb.WebMessageInfo) {
	eventID := webMsg.GetKey().GetID()
	for _, er := range webMsg.GetEventResponses() {
		key := er.GetEventResponseMessageKey()
		var responder string
		switch {
		case key.GetFromMe():
			responder = acc.ownVoterKey()
		case key.GetParticipant() != "":
			if j, err := types.ParseJID(key.GetParticipant()); err == nil {
				responder = acc.pollVoterKey(j)
			}
		default:
			if j, err := types.ParseJID(key.GetRemoteJID()); err == nil {
				responder = acc.pollVoterKey(j)
			} else {
				responder = acc.pollVoterKey(chat)
			}
		}
		storeEventResponse(exec, eventID, responder, er.GetEventResponseMessage(), er.GetTimestampMS()/1000)
	}
}

type EventRefData struct {
	JID         string `json:"jid"`
	MessageID   string `json:"message_id"`
	Response    string `json:"response"`
	ExtraGuests int    `json:"extra_guests"`
}

func (acc *Account) handleGetEvent(conn net.Conn, raw json.RawMessage) {
	var data EventRefData
	if json.Unmarshal(raw, &data) != nil {
		return
	}
	event, ok := acc.loadEvent(data.MessageID)
	if !ok {
		acc.sendEvent(conn, "error", map[string]string{"message": "This event can't be opened here."})
		return
	}
	if event.GetIsCanceled() {
		acc.sendEvent(conn, "error", map[string]string{"message": "This event was cancelled."})
		return
	}
	mine := acc.eventResponses(data.MessageID)[acc.ownVoterKey()]
	when := ""
	if start := event.GetStartTime(); start > 0 {
		when = time.Unix(start, 0).Format("Monday 2 January 2006, 15:04")
	}
	acc.sendEvent(conn, "event_details", map[string]interface{}{
		"jid":                  data.JID,
		"message_id":           data.MessageID,
		"name":                 strings.TrimSpace(event.GetName()),
		"when":                 when,
		"location":             strings.TrimSpace(event.GetLocation().GetName()),
		"response":             eventResponseName(mine.response),
		"extra_guests":         mine.extraGuests,
		"extra_guests_allowed": event.GetExtraGuestsAllowed(),
		"results":              acc.eventResultsForMessage(data.MessageID),
	})
}

func (acc *Account) handleSendEventResponse(conn net.Conn, raw json.RawMessage) {
	var data EventRefData
	if json.Unmarshal(raw, &data) != nil {
		return
	}
	go func() {
		fail := func(msg string) { acc.sendEvent(conn, "error", map[string]string{"message": msg}) }
		response, known := eventResponseNames[data.Response]
		if !known {
			fail("Choose going, maybe or not going.")
			return
		}
		event, ok := acc.loadEvent(data.MessageID)
		if !ok {
			fail("This event can't be answered here.")
			return
		}
		if event.GetIsCanceled() {
			fail("This event was cancelled.")
			return
		}
		extra := data.ExtraGuests
		if response != waE2E.EventResponseMessage_GOING || !event.GetExtraGuestsAllowed() || extra < 0 {
			extra = 0
		}
		chat, err := types.ParseJID(data.JID)
		if err != nil {
			fail("invalid jid")
			return
		}
		msg, err := acc.wa().BuildEventResponse(context.Background(), acc.secretMessageInfo(chat, data.MessageID), response, extra)
		if err != nil {
			fail("Couldn't answer the event: " + err.Error())
			return
		}
		if _, err := acc.wa().SendMessage(context.Background(), chat, msg, whatsmeow.SendRequestExtra{}); err != nil {
			fail("Couldn't send your answer: " + err.Error())
			return
		}
		storeEventResponse(acc.db, data.MessageID, acc.ownVoterKey(), &waE2E.EventResponseMessage{
			Response:        response.Enum(),
			TimestampMS:     proto.Int64(time.Now().UnixMilli()),
			ExtraGuestCount: proto.Int32(int32(extra)),
		}, time.Now().Unix())
		results := acc.broadcastPollResults(data.JID, data.MessageID)
		acc.sendEvent(conn, "event_answered", map[string]interface{}{
			"message_id":  data.MessageID,
			"response":    data.Response,
			"pollResults": results,
		})
	}()
}

type SendEventData struct {
	JID         string `json:"jid"`
	Name        string `json:"name"`
	Description string `json:"description"`
	Date        string `json:"date"`
	Time        string `json:"time"`
	Location    string `json:"location"`
	ExtraGuests bool   `json:"extra_guests_allowed"`
	ReplyToID   string `json:"reply_to_id"`
	ReplySender string `json:"reply_to_sender"`
}

func parseEventStart(date, clock string, loc *time.Location) (time.Time, error) {
	date, clock = strings.TrimSpace(date), strings.TrimSpace(clock)
	if date == "" {
		if clock != "" {
			return time.Time{}, fmt.Errorf("type the date the event starts on, as well as the time")
		}
		return time.Time{}, nil
	}
	var day time.Time
	var err error
	for _, layout := range []string{"2006-01-02", "2/1/2006", "02/01/2006", "2.1.2006", "2 Jan 2006", "2 January 2006"} {
		if day, err = time.ParseInLocation(layout, date, loc); err == nil {
			break
		}
	}
	if err != nil {
		return time.Time{}, fmt.Errorf("the date isn't one I can read; type it like 2026-10-05")
	}
	if clock == "" {
		return day, nil
	}
	var at time.Time
	for _, layout := range []string{"15:04", "15.04", "3:04pm", "3:04 pm", "3pm", "3 pm", "3:04PM", "3:04 PM", "3PM", "3 PM"} {
		if at, err = time.ParseInLocation(layout, clock, loc); err == nil {
			break
		}
	}
	if err != nil {
		return time.Time{}, fmt.Errorf("the time isn't one I can read; type it like 18:30")
	}
	return time.Date(day.Year(), day.Month(), day.Day(), at.Hour(), at.Minute(), 0, 0, loc), nil
}

func (acc *Account) handleSendEvent(conn net.Conn, raw json.RawMessage) {
	var data SendEventData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	fail := func(msg string) { acc.sendEvent(conn, "error", map[string]string{"message": msg}) }
	jid, err := types.ParseJID(data.JID)
	if err != nil {
		fail("invalid jid")
		return
	}
	if isChannelJID(data.JID) {
		fail("Events can't be posted in channels.")
		return
	}
	start, err := parseEventStart(data.Date, data.Time, time.Local)
	if err != nil {
		fail("Can't create the event: " + err.Error() + ".")
		return
	}
	creation := whatsmeow.EventCreation{
		Name:               strings.TrimSpace(data.Name),
		Description:        strings.TrimSpace(data.Description),
		StartTime:          start,
		ExtraGuestsAllowed: data.ExtraGuests,
	}
	if place := strings.TrimSpace(data.Location); place != "" {
		creation.Location = &waE2E.LocationMessage{Name: proto.String(place)}
	}
	msg, err := acc.wa().BuildEventCreation(creation)
	if err != nil {
		fail("The event needs a name.")
		return
	}
	go func() {
		ctxInfo, quotedID, quotedText, quotedSender := acc.buildAttachmentContext(data.ReplyToID, data.ReplySender)
		msg.EventMessage.ContextInfo = ctxInfo
		displayText := acc.extractTextRaw(msg)
		id := acc.wa().GenerateMessageID()
		acc.startSendingBuiltMessage(id, jid, msg, displayText, quotedID, quotedText, quotedSender)
		acc.finishSendingBuiltMessage(conn, id, jid, msg, displayText)
	}()
}

type ScheduleCallData struct {
	JID   string `json:"jid"`
	Title string `json:"title"`
	Date  string `json:"date"`
	Time  string `json:"time"`
	Video bool   `json:"video"`
}

func (acc *Account) handleScheduleCall(conn net.Conn, raw json.RawMessage) {
	var data ScheduleCallData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	fail := func(msg string) { acc.sendEvent(conn, "error", map[string]string{"message": msg}) }
	jid, err := types.ParseJID(data.JID)
	if err != nil {
		fail("invalid jid")
		return
	}
	if isChannelJID(data.JID) {
		fail("Calls can't be scheduled in channels.")
		return
	}
	title := strings.TrimSpace(data.Title)
	if title == "" {
		fail("Enter a call title.")
		return
	}
	start, err := parseEventStart(data.Date, data.Time, time.Local)
	if err != nil || start.IsZero() {
		if err != nil {
			fail("Can't schedule the call: " + err.Error() + ".")
		} else {
			fail("Choose both a date and time for the scheduled call.")
		}
		return
	}
	callType := waE2E.ScheduledCallCreationMessage_VOICE
	if data.Video {
		callType = waE2E.ScheduledCallCreationMessage_VIDEO
	}
	msg := &waE2E.Message{
		ScheduledCallCreationMessage: &waE2E.ScheduledCallCreationMessage{
			ScheduledTimestampMS: proto.Int64(start.UnixMilli()),
			CallType:             callType.Enum(),
			Title:                proto.String(title),
		},
	}
	go func() {
		displayText := acc.extractTextRaw(msg)
		id := acc.wa().GenerateMessageID()
		acc.startSendingBuiltMessage(id, jid, msg, displayText, "", "", "")
		acc.finishSendingBuiltMessage(conn, id, jid, msg, displayText)
		acc.broadcastEvent("scheduled_calls_changed", map[string]interface{}{})
	}()
}

func (acc *Account) handleGetScheduledCalls(conn net.Conn) {
	go func() {
		type scheduledCallJSON struct {
			ID       string `json:"id"`
			JID      string `json:"jid"`
			ChatName string `json:"chat_name"`
			Title    string `json:"title"`
			When     string `json:"when"`
			TS       int64  `json:"timestamp"`
		}
		out := []scheduledCallJSON{}
		if acc.db == nil {
			acc.sendEvent(conn, "scheduled_calls", out)
			return
		}
		rows, err := acc.db.Query(`SELECT id, jid, COALESCE(text, ''), COALESCE(timestamp, 0)
			FROM messages WHERE text LIKE '[Scheduled Call]%' ORDER BY timestamp DESC LIMIT 100`)
		if err != nil {
			acc.sendEvent(conn, "scheduled_calls", out)
			return
		}
		defer rows.Close()
		nameFor := acc.nameResolver()
		for rows.Next() {
			var id, jid, txt string
			var ts int64
			if rows.Scan(&id, &jid, &txt, &ts) != nil {
				continue
			}
			if strings.HasPrefix(txt, "[Scheduled Call cancelled]") {
				continue
			}
			detail := strings.TrimSpace(strings.TrimPrefix(txt, "[Scheduled Call]"))
			lines := strings.SplitN(detail, "\n", 2)
			title := strings.TrimSpace(lines[0])
			when := ""
			if len(lines) > 1 {
				when = strings.TrimSpace(lines[1])
				if parsed, perr := time.ParseInLocation("Mon 2 Jan 2006, 15:04", when, time.Local); perr == nil {
					ts = parsed.Unix()
				}
			}
			out = append(out, scheduledCallJSON{
				ID: id, JID: jid, ChatName: nameFor(jid), Title: title, When: when, TS: ts,
			})
		}
		acc.sendEvent(conn, "scheduled_calls", out)
	}()
}

func (acc *Account) handleCancelScheduledCall(conn net.Conn, raw json.RawMessage) {
	var data struct {
		ID  string `json:"id"`
		JID string `json:"jid"`
	}
	if err := json.Unmarshal(raw, &data); err != nil || strings.TrimSpace(data.ID) == "" || strings.TrimSpace(data.JID) == "" {
		return
	}
	fail := func(msg string) { acc.sendEvent(conn, "error", map[string]string{"message": msg}) }
	jid, err := types.ParseJID(data.JID)
	if err != nil {
		fail("invalid jid")
		return
	}
	go func() {
		wa := acc.wa()
		if wa == nil || !wa.IsLoggedIn() {
			fail("WhatsApp is not connected.")
			return
		}
		var fromMeInt int
		if acc.db != nil {
			_ = acc.db.QueryRow(`SELECT COALESCE(from_me, 0) FROM messages WHERE id = ? AND jid = ?`, data.ID, data.JID).Scan(&fromMeInt)
		}
		editMsg := &waE2E.Message{
			ScheduledCallEditMessage: &waE2E.ScheduledCallEditMessage{
				Key: &waCommon.MessageKey{
					RemoteJID: proto.String(jid.String()),
					FromMe:    proto.Bool(fromMeInt != 0),
					ID:        proto.String(data.ID),
				},
				EditType: waE2E.ScheduledCallEditMessage_CANCEL.Enum(),
			},
		}
		if _, err := wa.SendMessage(context.Background(), jid, editMsg); err != nil {
			fail("Couldn't cancel the scheduled call: " + err.Error())
			return
		}
		if acc.db != nil {
			_, _ = acc.db.Exec(`UPDATE messages SET text = '[Scheduled Call cancelled]' WHERE id = ? AND jid = ?`, data.ID, data.JID)
		}
		acc.broadcastEvent("message_edited", map[string]interface{}{
			"jid":        data.JID,
			"message_id": data.ID,
			"text":       "[Scheduled Call cancelled]",
			"edited_at":  time.Now().Unix(),
			"final":      true,
		})
		acc.broadcastEvent("scheduled_calls_changed", map[string]interface{}{})
	}()
}
