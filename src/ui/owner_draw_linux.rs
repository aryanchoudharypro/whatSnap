//! Owner-drawn controls on Linux: GTK controls keep their own look, so the
//! install hooks do nothing. Pictures and the own-JID state are real.

use std::cell::RefCell;

use wxdragon::prelude::*;

mod glyph {
	pub const CHATS: char = '\u{E8BD}';
	pub const STATUS: char = '\u{EA3A}';
	pub const STARRED: char = '\u{E734}';
	pub const ARCHIVED: char = '\u{E7B8}';
	pub const COMMUNITIES: char = '\u{E716}';
	pub const CHANNELS: char = '\u{E789}';
	pub const CALLS: char = '\u{E717}';
	pub const SEARCH: char = '\u{E721}';
	pub const VIDEO: char = '\u{E714}';
	pub const EMOJI: char = '\u{E76E}';
	pub const ADD: char = '\u{E710}';
	pub const SEND: char = '\u{E724}';
	pub const MIC: char = '\u{E720}';
	pub const CLOSE: char = '\u{E711}';
	pub const DELETE: char = '\u{E74D}';
	pub const PAUSE: char = '\u{E769}';
	pub const PLAY: char = '\u{E768}';
	pub const HANG_UP: char = '\u{E778}';
	pub const MIC_OFF: char = '\u{EC54}';
	pub const SCREEN: char = '\u{E7F4}';
	pub const ADD_PERSON: char = '\u{E8FA}';
	pub const HAND: char = '\u{270B}';
	pub const EDIT: char = '\u{E70F}';
	pub const LOCK: char = '\u{E72E}';
	pub const ADMIN: char = '\u{E8D7}';
	pub const REMOVE_PERSON: char = '\u{E8E0}';
	pub const LINK: char = '\u{E71B}';
	pub const BACK: char = '\u{E76B}';
	pub const FORWARD: char = '\u{E76C}';
	pub const VOLUME: char = '\u{E767}';
	pub const VOLUME_OFF: char = '\u{E74F}';
	pub const MORE: char = '\u{E712}';
}

pub(crate) fn install_nav(_list: &ListBox) {}

pub(crate) fn install_icon_button(button: &Button, _background: Colour) {
	button.set_tooltip(&button.get_label().replace('&', ""));
	let side = button.get_char_height() * 2 + 10;
	button.set_min_size(Size::new(side, side));
}

pub(crate) fn install_tile(button: &Button, _background: Colour) {
	button.set_tooltip(&button.get_label());
	let line = button.get_char_height();
	button.set_min_size(Size::new(line * 4 + 4, line * 4 + 12));
}

pub(crate) fn install_header(button: &Button, _background: Colour) {
	HEADER.with(|h| *h.borrow_mut() = Some(*button));
	button.set_min_size(Size::new(160, button.get_char_height() * 3 + 8));
}

/// The foot of the navigation strip holds the own picture on Windows; on
/// Linux it adds no Tab stop either, so only its height is reported.
pub(crate) fn install_nav_footer(panel: &Panel, _frame: &Frame, _settings_id: i32) -> i32 {
	let line = panel.get_char_height();
	line * 3 + 16
}

pub(crate) fn round_picture(path: &str, side: u32) -> Option<wxdragon::bitmap::Bitmap> {
	let (w, h, mut rgba) = crate::media::image_decode::decode_rgba_in_box(path, side, side).ok()?;
	let (cx, cy, r) = (w as f32 / 2.0, h as f32 / 2.0, w.min(h) as f32 / 2.0);
	for y in 0..h {
		for x in 0..w {
			let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
			let cover = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
			let a = &mut rgba[((y * w + x) * 4 + 3) as usize];
			*a = (*a as f32 * cover) as u8;
		}
	}
	wxdragon::bitmap::Bitmap::from_rgba(&rgba, w, h)
}

pub(crate) fn install_media_list(_list: &ListBox, _message: impl Fn(usize) -> Option<(String, bool)> + 'static) {}

pub(crate) fn install_people_list(_list: &ListBox, _jid: impl Fn(usize) -> Option<String> + 'static) {}

pub(crate) fn refresh_media_lists() {}

thread_local! {
	static OWN_JID: RefCell<String> = RefCell::new(String::new());
	static HEADER: RefCell<Option<Button>> = const { RefCell::new(None) };
	static HEADER_JID: RefCell<String> = RefCell::new(String::new());
}

/// The signed-in account's own JID, without its device part.
pub(crate) fn own_jid() -> String {
	OWN_JID.with(|j| j.borrow().clone())
}

pub(crate) fn set_own_jid(jid: &str) {
	let bare = match jid.split_once('@') {
		Some((user, server)) => format!("{}@{}", user.split(':').next().unwrap_or(user), server),
		None => jid.to_string(),
	};
	OWN_JID.with(|j| *j.borrow_mut() = bare);
}

pub(crate) fn repaint_header() {
	HEADER.with(|h| {
		if let Some(button) = *h.borrow() {
			button.refresh(false, None);
		}
	});
}

pub(crate) fn set_header_chat(jid: &str) {
	HEADER_JID.with(|j| *j.borrow_mut() = jid.to_string());
	repaint_header();
}

// Kept so the glyph table stays checked on Linux too.
#[allow(dead_code)]
fn glyphs() -> [char; 3] {
	[glyph::CHATS, glyph::STATUS, glyph::CALLS]
}
