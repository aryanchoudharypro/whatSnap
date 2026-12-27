package main

import (
	"fmt"
	"strings"
	"testing"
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
