package main

import (
	"encoding/json"
	"fmt"
	"strings"
	"testing"

	"go.mau.fi/whatsmeow/proto/waAICommon"
	"go.mau.fi/whatsmeow/proto/waE2E"
)

func TestUnifiedResponseText(t *testing.T) {
	data := []byte(`{"response_id":"r","sections":[
	{"view_model":{"__typename":"GenAISingleLayoutViewModel","primitive":{"__typename":"GenAIMarkdownTextUXPrimitive","text":"See {{a}}the docs{{/a}} and {{c}}1{{/c}}.","inline_entities":[
	  {"key":"a","metadata":{"__typename":"GenAIInlineLinkItem","url":"https://example.com/x","display_name":"Docs"}},
	  {"key":"c","metadata":{"__typename":"GenAISearchCitationItem","sources":[{"source_url":"https://news.example/a","source_display_name":"News"}]}}]}}},
	{"view_model":{"__typename":"GenAIGridLayoutViewModel","primitives":[{"__typename":"GenATableUXPrimitive","rows":[{"cells":["a","b"]},{"cells":["1","2"]}]},{"__typename":"GenAIImagePrimitive"},{"__typename":"GenAIUnknownFuture"}]}},
	{"view_model":{"__typename":"GenAISingleLayoutViewModel","primitive":{"__typename":"GenAIFollowUpSuggestionPillPrimitive","prompt_text":"Tell me more"}}}],
	"embedded_screens":[{"content":[{"viewModel":{"sources":[{"source_url":"https://news.example/a","source_display_name":"News"},{"source_url":"https://news.example/a"}]}}]}]}`)
	want := "See Docs (https://example.com/x) and [News].\na | b\n1 | 2\n[Image]\nSources:\n- News (https://news.example/a)\nSuggested follow-ups:\n- Tell me more"
	if got := unifiedResponseText(data); got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestUnifiedEntityTextEdges(t *testing.T) {
	for in, want := range map[string]string{
		"plain":                        "plain",
		"{{a}}x{{/a}} {{b}}y":          "x {{b}}y",
		"{{ {{a}}x{{/a}}":              "{{ x",
		"{{a}}unclosed":                "{{a}}unclosed",
		"{{a}}one{{/a}}{{a}}two{{/a}}": "onetwo",
	} {
		if got := unifiedEntityText(in, nil); got != want {
			t.Errorf("%q: got %q want %q", in, got, want)
		}
	}
}

func TestUnifiedResponseTextDeeplyNested(t *testing.T) {
	// Two hundred levels of nesting: the walk used to recurse once
	// per level. Past the depth cap the innermost content is
	// dropped, the top level still renders, and the walk returns.
	data := []byte(`{"sections":[{"view_model":{"primitive":{"__typename":"GenAIMarkdownTextUXPrimitive","text":"bottom"}}}]}`)
	for i := 0; i < 200; i++ {
		data = []byte(`{"nested_responses":[` + string(data) + `]}`)
	}
	data = []byte(`{"sections":[{"view_model":{"primitive":{"__typename":"GenAIMarkdownTextUXPrimitive","text":"top"}}}],"nested_responses":[` + string(data) + `]}`)
	got := unifiedResponseText(data)
	if !strings.Contains(got, "top") {
		t.Fatalf("top level lost: %q", got)
	}
	if strings.Contains(got, "bottom") {
		t.Fatalf("content past the depth cap rendered: %q", got)
	}
}

func TestUnifiedResponseTextWideNestingStops(t *testing.T) {
	// Six hundred nested responses under one root: past the node
	// cap the later ones are skipped.
	var children []string
	for i := 0; i < 600; i++ {
		children = append(children, fmt.Sprintf(`{"sections":[{"view_model":{"primitive":{"__typename":"GenAIMarkdownTextUXPrimitive","text":"child %d"}}}]}`, i))
	}
	data := []byte(`{"nested_responses":[` + strings.Join(children, ",") + `]}`)
	got := unifiedResponseText(data)
	if !strings.Contains(got, "child 0") {
		t.Fatalf("first child lost: %q", got)
	}
	if strings.Contains(got, "child 599") {
		t.Fatalf("content past the node cap rendered: %q", got)
	}
}

func TestUnifiedResponseTextListCard(t *testing.T) {
	payload := func(version, event, kind, data string) string {
		envelope, _ := json.Marshal(fmt.Sprintf(`{"stream_event_row":{"event_name":%q,"payload":{"kind":%q,"data":%s}}}`, event, kind, data))
		return fmt.Sprintf(`{"__typename":"XMSGGenAIJarvisPayload","envelope_schema_version":%s,"jarvis_envelope":%s}`, version, envelope)
	}
	const event, list = "delta.presentation", "generic_list"
	const both = `{"title":" Trip ideas ","subtitle":"3 places","items":[]}`
	text := `[{"view_model":{"primitive":{"__typename":"GenAIMarkdownTextUXPrimitive","text":"Hello"}}}]`
	pill := `[{"view_model":{"primitive":{"__typename":"GenAIFollowUpSuggestionPillPrimitive","prompt_text":"More"}}}]`
	for name, c := range map[string]struct{ sections, payload, want string }{
		"title and subtitle": {`[]`, payload(`"1"`, event, list, both), "Trip ideas\n\n3 places"},
		"title only":         {`[]`, payload(`"1"`, event, list, `{"title":"Trip ideas","subtitle":7}`), "Trip ideas"},
		"subtitle only":      {`[]`, payload(`"1"`, event, list, `{"title":null,"subtitle":"3 places"}`), "3 places"},
		"normal text wins":   {text, payload(`"1"`, event, list, both), "Hello"},
		"with follow-up":     {pill, payload(`"1"`, event, list, both), "Trip ideas\n\n3 places\nSuggested follow-ups:\n- More"},
		"other card kind":    {`[]`, payload(`"1"`, event, "browser_task", both), ""},
		"other event":        {`[]`, payload(`"1"`, "delta.text", list, both), ""},
		"other version":      {`[]`, payload(`"2"`, event, list, both), ""},
		"data not an object": {`[]`, payload(`"1"`, event, list, `"x"`), ""},
		"no data":            {`[]`, payload(`"1"`, event, list, `null`), ""},
		"broken payload":     {text, `{"__typename":5}`, "Hello"},
		"payload not object": {text, `"x"`, "Hello"},
		"null payload":       {text, `null`, "Hello"},
	} {
		got := unifiedResponseText([]byte(`{"sections":` + c.sections + `,"passthrough_payload":` + c.payload + `}`))
		if got != c.want {
			t.Errorf("%s: got %q want %q", name, got, c.want)
		}
	}
}

func TestRichResponseMessageListCard(t *testing.T) {
	data := `{"sections":[],"passthrough_payload":{"__typename":"XMSGGenAIJarvisPayload","envelope_schema_version":"1",` +
		`"jarvis_envelope":"{\"stream_event_row\":{\"event_name\":\"delta.presentation\",\"payload\":{\"kind\":\"generic_list\",\"data\":{\"title\":\"Trip ideas\",\"subtitle\":\"3 places\"}}}}"}}`
	msg := &waE2E.Message{RichResponseMessage: &waE2E.AIRichResponseMessage{
		UnifiedResponse: &waAICommon.AIRichResponseUnifiedResponse{Data: []byte(data)},
	}}
	if got := (&Account{}).extractText(msg); got != "Trip ideas\n\n3 places" {
		t.Fatalf("got %q", got)
	}
}
