//! Desktop notifications on Linux, through `notify-send` (libnotify).
//! Clicks and inline replies aren't available this way; a click on the
//! notification only opens the desktop's default action, so chats still
//! open from the app itself. Clearing is tracked here but the desktop
//! keeps a shown notification until it expires.

use std::{
	collections::HashMap,
	sync::{Mutex, MutexGuard, OnceLock},
	time::Instant,
};

pub const APP_ID: &str = "whatSnap";
pub const REPLY_INPUT: &str = "reply";

pub fn start_menu_shortcut_path() -> String {
	String::new()
}

fn shown_chats() -> MutexGuard<'static, HashMap<String, Instant>> {
	static SHOWN: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
	SHOWN.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

fn notify(title: &str, body: &str) -> crate::error::Result<()> {
	let mut child = std::process::Command::new("notify-send")
		// "--", or a message that starts with a dash is read as an option.
		.args(["--app-name=whatSnap", "--", title, &escape_markup(body)])
		.spawn()
		.map_err(|e| crate::error::Error::msg(format!("notify-send: {e}")))?;
	crate::util::spawn_named("notify-send", move || child.wait());
	Ok(())
}

/// Desktops read a notification's body as markup.
fn escape_markup(text: &str) -> String {
	text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn show_chat_toast(
	jid: &str,
	title: &str,
	body: &str,
	_account: Option<&str>,
	is_locked: bool,
	_can_reply: bool,
) -> crate::error::Result<()> {
	let body = if is_locked { crate::i18n::tr("1 new message").to_string() } else { body.to_string() };
	notify(title, &body)?;
	shown_chats().insert(jid.to_string(), Instant::now());
	Ok(())
}

pub fn show_plain_toast(title: &str, body: &str) -> crate::error::Result<()> {
	notify(title, body)
}

pub fn clear_chat_toasts(jid: &str) {
	shown_chats().remove(jid);
}

/// A chat list just came in: forget the toasts of chats it shows as read.
/// A toast younger than a few seconds is left alone, since the list may
/// predate its message.
pub fn clear_read_chat_toasts(is_read: impl Fn(&str) -> bool) {
	const SETTLE: std::time::Duration = std::time::Duration::from_secs(5);
	let read: Vec<String> = shown_chats()
		.iter()
		.filter(|(jid, at)| at.elapsed() >= SETTLE && is_read(jid))
		.map(|(jid, _)| jid.clone())
		.collect();
	for jid in read {
		clear_chat_toasts(&jid);
	}
}

#[cfg(test)]
mod tests {
	#[test]
	fn a_message_is_not_read_as_markup() {
		assert_eq!(super::escape_markup("<b>1 & 2</b>"), "&lt;b&gt;1 &amp; 2&lt;/b&gt;");
	}
}
