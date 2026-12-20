use std::cell::{Cell, RefCell};

use wxdragon::prelude::*;

use super::{dialog_look, theme};

const EMOTICONS: &[(&str, &str, &str, &str)] = &[
	("(y)", "\u{1F44D}", "thumbs up", "Sounds good (y)"),
	("(Y)", "\u{1F44D}", "thumbs up", "See you at 6 (Y)"),
	("(n)", "\u{1F44E}", "thumbs down", "Not a fan (n)"),
	("(N)", "\u{1F44E}", "thumbs down", "The traffic today (N)"),
	(":-)", "\u{1F642}", "slightly smiling face", "Thanks :-)"),
	(":-(", "\u{1F641}", "slightly frowning face", "I missed the bus :-("),
	(":-p", "\u{1F61B}", "face with tongue", "Just kidding :-p"),
	(":-P", "\u{1F61B}", "face with tongue", "Caught you :-P"),
	(":-\\", "\u{1F615}", "confused face", "Wait, what :-\\"),
	(":-D", "\u{1F600}", "grinning face", "That's hilarious :-D"),
	(":-o", "\u{1F62E}", "face with open mouth", "No way :-o"),
	(";-)", "\u{1F609}", "winking face", "Our secret ;-)"),
	(":-*", "\u{1F618}", "face blowing a kiss", "Good night :-*"),
	(":-|", "\u{1F610}", "neutral face", "Another Monday :-|"),
	(":'(", "\u{1F622}", "crying face", "I'll miss you :'("),
	("^_^", "\u{1F601}", "beaming face with smiling eyes", "Happy birthday ^_^"),
	("<3", "\u{2764}\u{FE0F}", "red heart", "Love you <3"),
	(">_<", "\u{1F606}", "grinning squinting face", "Oops >_<"),
];

fn replacement(before: &str) -> Option<(&'static str, &'static str)> {
	EMOTICONS.iter().find(|(text, ..)| before.ends_with(text)).map(|&(text, emoji, ..)| (text, emoji))
}

struct Last {
	start: i64,
	len: i64,
	text: &'static str,
}

thread_local! {
	static LAST: RefCell<Option<Last>> = const { RefCell::new(None) };
	static REPLACING: Cell<bool> = const { Cell::new(false) };
}

fn replace_range(field: &TextCtrl, from: i64, to: i64, with: &str) {
	REPLACING.with(|r| r.set(true));
	field.set_selection(from, to);
	field.replace(from, to, with);
	REPLACING.with(|r| r.set(false));
}

pub fn text_changed(field: &TextCtrl, enabled: bool) {
	if REPLACING.with(Cell::get) {
		return;
	}
	LAST.with(|l| l.borrow_mut().take());
	if !enabled || !field.has_focus() {
		return;
	}
	let (start, end) = field.get_selection();
	if start != end {
		return;
	}
	let value = field.get_value();
	// GTK text positions count characters, which is what `chars` gives us.
	let before: String = value.chars().take(end.max(0) as usize).collect();
	let Some((typed, emoji)) = replacement(&before) else { return };
	let from = end - typed.chars().count() as i64;
	replace_range(field, from, end, emoji);
	LAST.with(|l| {
		*l.borrow_mut() = Some(Last { start: from, len: emoji.chars().count() as i64, text: typed })
	});
}

pub fn undo_on_backspace(field: &TextCtrl) -> bool {
	let Some(last) = LAST.with(|l| l.borrow_mut().take()) else { return false };
	let (start, end) = field.get_selection();
	if start != end || end != last.start + last.len {
		return false;
	}
	replace_range(field, last.start, end, last.text);
	true
}

fn help_text() -> String {
	let mut text = crate::i18n::tr(
		"Replace text with emoji turns these into emoji as soon as you type their last character. Press Backspace straight after to get the text back. You can turn it off on the Chats tab of Settings.",
	)
	.to_string();
	text.push_str("\r\n");
	for (typed, emoji, name, example) in EMOTICONS {
		let sent = example.replace(typed, emoji);
		text.push_str("\r\n");
		text.push_str(&crate::i18n::tr_fmt(
			"Type {} for {} {}. Example: \"{}\" becomes \"{}\".",
			&[&typed, &emoji, &crate::i18n::tr(name), &example, &sent],
		));
	}
	text
}

pub fn show_help(parent: &impl WxWidget) {
	let dlg = Dialog::builder(parent, crate::i18n::tr("Replace Text With Emoji"))
		.with_size(520, 420)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	theme::style_content(&dlg);
	let panel = Panel::builder(&dlg).build();
	theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();
	let label = StaticText::builder(&panel).with_label(crate::i18n::tr("Text that turns into emoji")).build();
	theme::style_muted_label(&label);
	sizer.add(&label, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	let view = TextCtrl::builder(&panel)
		.with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly | TextCtrlStyle::Rich2)
		.build();
	view.set_font(&theme::Fonts::body());
	view.set_value(&help_text());
	sizer.add(&view, 1, SizerFlag::Expand | SizerFlag::All, 10);
	let close_btn =
		Button::builder(&panel).with_id(wxdragon::id::ID_CANCEL).with_label(crate::i18n::tr("Close")).build();
	dialog_look::pill_button(&close_btn, false, theme::Palette::CONTENT_BG());
	dialog_look::button_row(&sizer, &[&close_btn]);
	panel.set_sizer(sizer, true);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dlg.set_sizer(outer, true);
	dlg.center();
	close_btn.on_click(move |_| dlg.end_modal(wxdragon::id::ID_CANCEL));
	super::keys::escape_cancels_anywhere(dlg);
	view.set_focus();
	view.set_selection(0, 0);
	dlg.show_modal();
	dlg.destroy();
}

#[cfg(test)]
mod tests {
	use super::{help_text, replacement};

	#[test]
	fn the_help_shows_each_example_as_sent() {
		let help = help_text();
		assert!(help.contains(
			"Type :-) for \u{1F642} slightly smiling face. Example: \"Thanks :-)\" becomes \"Thanks \u{1F642}\"."
		));
		assert!(help.contains("Type <3 for"));
		assert_eq!(help.matches("\r\nType ").count(), super::EMOTICONS.len());
	}

	#[test]
	fn an_emoticon_just_typed_is_found() {
		assert_eq!(replacement("hi :-)"), Some((":-)", "\u{1F642}")));
		assert_eq!(replacement("love <3"), Some(("<3", "\u{2764}\u{FE0F}")));
		assert_eq!(replacement("ok (Y)"), Some(("(Y)", "\u{1F44D}")));
	}

	#[test]
	fn other_text_is_left_alone() {
		assert_eq!(replacement("hi :)"), None);
		assert_eq!(replacement(":-) and more"), None);
		assert_eq!(replacement(""), None);
	}
}
