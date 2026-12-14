//! "Remind me" on a message: a notification about it after a while, kept in
//! the settings so it comes even after whatSnap was closed in between.

use std::{cell::RefCell, rc::Rc};

use wxdragon::prelude::*;

use crate::{AppState, settings::Reminder, ui::window::WindowParts};

/// When a reminder can be set for, in seconds from now.
const CHOICES: [(&str, i64); 5] = [
	("In 20 minutes", 20 * 60),
	("In 1 hour", 60 * 60),
	("In 3 hours", 3 * 60 * 60),
	("Tomorrow at this time", 24 * 60 * 60),
	("In a week", 7 * 24 * 60 * 60),
];

fn now() -> i64 {
	std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

pub(crate) fn has_reminder(s: &AppState, message_id: &str) -> bool {
	s.settings.reminders.iter().any(|r| r.message_id == message_id)
}

/// Asks when to be reminded of a message of the open chat, or takes back the
/// reminder it has.
pub(crate) fn remind_about_message(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, message_id: String) {
	let announcer = parts.conversations_parts.messages_announcer;
	if has_reminder(&state.borrow(), &message_id) {
		let mut s = state.borrow_mut();
		s.settings.reminders.retain(|r| r.message_id != message_id);
		s.settings.save();
		drop(s);
		crate::platform::announce::announce(announcer, crate::i18n::tr("Reminder cancelled."));
		return;
	}
	let (jid, chat_name, text) = {
		let s = state.borrow();
		let Some(jid) = s.selected_chat.clone() else { return };
		let Some(msg) = s.messages.iter().find(|m| m.id == message_id) else { return };
		let name = s.display_names.get(&jid).or_else(|| s.contacts.get(&jid)).cloned().unwrap_or_else(|| jid.clone());
		(jid, name, snippet(&msg.text))
	};
	let labels: Vec<&str> = CHOICES.iter().map(|(label, _)| crate::i18n::tr(label)).collect();
	let dialog = SingleChoiceDialog::builder(
		&parts.frame,
		crate::i18n::tr("When should whatSnap remind you of this message?"),
		crate::i18n::tr("Remind Me"),
		&labels,
	)
	.build();
	if dialog.show_modal() != wxdragon::id::ID_OK {
		return;
	}
	let Some(&(_, after)) = CHOICES.get(dialog.get_selection() as usize) else { return };
	let due = now() + after;
	{
		let mut s = state.borrow_mut();
		s.settings.reminders.push(Reminder { jid, message_id, chat_name, text, due });
		s.settings.save();
	}
	let at = whatsnap::LocalTime::from_unix(due).map(|t| t.format(whatsnap::clock_format())).unwrap_or_default();
	crate::platform::announce::announce(announcer, &crate::i18n::tr_fmt("whatSnap will remind you at {}.", &[&at]));
}

/// The first line of a message, short enough for a notification.
fn snippet(text: &str) -> String {
	let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
	match line.char_indices().nth(120) {
		Some((cut, _)) => format!("{}...", &line[..cut]),
		None => line.to_string(),
	}
}

/// Takes the reminders that are due out of the settings.
fn take_due(reminders: &mut Vec<Reminder>, now: i64) -> Vec<Reminder> {
	let (due, later) = std::mem::take(reminders).into_iter().partition(|r| r.due <= now);
	*reminders = later;
	due
}

/// Shows the reminders that are due. Runs on the UI timer, so it does nothing
/// when there are none.
pub(crate) fn tick(s: &mut AppState, parts: &WindowParts) {
	if s.settings.reminders.is_empty() {
		return;
	}
	let due = take_due(&mut s.settings.reminders, now());
	if due.is_empty() {
		return;
	}
	s.settings.save();
	for reminder in due {
		let locked = s.locked_jids.contains(&reminder.jid);
		let title = crate::i18n::tr_fmt("Reminder: {}", &[&reminder.chat_name]);
		let body =
			if locked { crate::i18n::tr("A message in a locked chat").to_string() } else { reminder.text.clone() };
		crate::ui::chat_ui::show_chat_notification_for(&reminder.jid, &title, &body, None, locked, false);
		crate::audio::play_notification_sound(
			crate::NotificationSound::MessageBackground,
			s.settings.sounds_enabled,
			s.settings.output_device_name.clone(),
		);
		crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &format!("{title}. {body}"));
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn reminder(id: &str, due: i64) -> Reminder {
		Reminder {
			jid: "1@s.whatsapp.net".into(),
			message_id: id.into(),
			chat_name: "A".into(),
			text: "hi".into(),
			due,
		}
	}

	#[test]
	fn only_the_reminders_that_are_due_come_out() {
		let mut all = vec![reminder("a", 100), reminder("b", 300), reminder("c", 200)];
		let due: Vec<String> = take_due(&mut all, 200).into_iter().map(|r| r.message_id).collect();
		assert_eq!(due, ["a", "c"]);
		assert_eq!(all.len(), 1);
		assert_eq!(all[0].message_id, "b");
	}

	#[test]
	fn a_long_message_is_cut_for_the_notification() {
		assert_eq!(snippet("\n  See you at eight  \nsecond line"), "See you at eight");
		let long = "a".repeat(200);
		assert_eq!(snippet(&long).chars().count(), 123);
	}
}
