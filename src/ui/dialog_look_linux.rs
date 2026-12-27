//! Dialog styling on Linux: fields and buttons keep the GTK look; the
//! layout parts (which rows go where) are the same as on Windows.

use wxdragon::prelude::*;

use super::theme::{self, Palette};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Field {
	Line,
	Search,
	Box,
}

pub(crate) fn field_style(style: TextCtrlStyle) -> TextCtrlStyle {
	style
}

pub(crate) fn add_field(sizer: &BoxSizer, field: &TextCtrl, kind: Field, proportion: i32) {
	field.set_font(&theme::Fonts::body());
	if !theme::use_custom_colours() {
		sizer.add(field, proportion, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
		return;
	}
	match kind {
		Field::Line => {
			field.set_background_color(Palette::CONTENT_BG());
			sizer.add(field, proportion, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
		}
		Field::Search | Field::Box => {
			field.set_background_color(Palette::FIELD_BG());
			let row = BoxSizer::builder(Orientation::Horizontal).build();
			row.add_spacer(if kind == Field::Search { 52 } else { 20 });
			row.add(field, 1, SizerFlag::Expand, 0);
			row.add_spacer(20);
			sizer.add_sizer(&row, proportion, SizerFlag::Expand | SizerFlag::Top, 16);
		}
	}
}

pub(crate) fn paint_fields(_panel: &Panel, _fields: &[(TextCtrl, Field)]) {}

pub(crate) fn paint_field(_dc: &impl DeviceContext, _field: &TextCtrl, _kind: Field) {}

pub(crate) fn button_row(sizer: &BoxSizer, buttons: &[&Button]) {
	let row = BoxSizer::builder(Orientation::Horizontal).build();
	row.add_stretch_spacer(1);
	for (i, button) in buttons.iter().enumerate() {
		row.add(*button, 0, SizerFlag::Left, if i == 0 { 0 } else { 8 });
	}
	sizer.add_sizer(&row, 0, SizerFlag::Expand | SizerFlag::All, 14);
}

fn strip_mnemonic(label: &str) -> String {
	let mut out = String::with_capacity(label.len());
	let mut chars = label.chars();
	while let Some(c) = chars.next() {
		if c == '&' {
			if let Some(next) = chars.next() {
				out.push(next);
			}
		} else {
			out.push(c);
		}
	}
	out
}

pub(crate) fn size_pill_button(button: &Button) {
	let text = button.get_text_extent(&strip_mnemonic(&button.get_label()));
	let line = button.get_char_height();
	button.set_min_size(Size::new((text.width + line * 2 + 8).max(line * 5), line * 2 + 8));
}

pub(crate) fn pill_button(button: &Button, primary: bool, _background: Colour) {
	button.set_font(&if primary { theme::Fonts::body_strong() } else { theme::Fonts::body() });
	size_pill_button(button);
}

/// A switch is a plain check box on Linux.
pub(crate) fn switch(check: &CheckBox, _background: Colour) {
	check.set_font(&theme::Fonts::body());
	let line = check.get_char_height();
	check.set_min_size(Size::new(-1, line + 14));
}

pub(crate) fn contact_rows(_list: &ListBox, _jid: impl Fn(usize) -> Option<String> + 'static) {}

pub(crate) fn contact_check_rows(_list: &CheckListBox, _jid: impl Fn(usize) -> Option<String> + 'static) {}

pub(crate) fn round_window_corners() {}
