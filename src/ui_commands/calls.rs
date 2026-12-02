use std::{cell::RefCell, rc::Rc};

use live_region::Priority;
use wxdragon::prelude::*;

use crate::{
	AppState, CallVideo,
	audio::{play_call_fail_sound, stop_call_ringing_sound},
	calls::{
		helpers::{
			SYSTEM_AUDIO_ANNOUNCEMENT, announce_call, local_camera_announcement, local_screen_share_announcement,
		},
		video_send::{self, VideoSource},
	},
	ui::window::WindowParts,
};

pub(crate) fn can_call(s: &AppState, jid: &str) -> bool {
	!s.blocked_jids.contains(jid)
		&& !jid.ends_with("@newsletter")
		&& !jid.ends_with("@broadcast")
		&& !s.community_jids.contains(jid)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct JoinableCall {
	pub call_id: String,
	pub group_jid: String,
	pub creator_name: String,
	pub video: bool,
	pub connected: u64,
}

pub(crate) const JOIN_ROW_PREFIX: &str = "join:";
pub(crate) const SCHED_ROW_PREFIX: &str = "sched:";

pub(crate) fn joinable_call_label(s: &AppState, call: &JoinableCall) -> String {
	let kind = if call.video { "Group video call" } else { "Group voice call" };
	let place = match s.contacts.get(&call.group_jid) {
		Some(name) if !call.group_jid.is_empty() => crate::i18n::tr_fmt(" in {}", &[name]),
		_ if !call.creator_name.is_empty() => crate::i18n::tr_fmt(" started by {}", &[&call.creator_name]),
		_ => String::new(),
	};
	let people = match call.connected {
		0 => String::new(),
		1 => crate::i18n::tr(", 1 person in it").to_string(),
		n => crate::i18n::tr_fmt(", {} people in it", &[&n]),
	};
	format!("{}{}{}{}", crate::i18n::tr(kind), place, people, ongoing_call_suffix())
}

pub(crate) const ONGOING_CALL_SUFFIX: &str = ". Going on now, press Enter to join";

pub(crate) const ACTIVE_CALL_SUFFIX: &str = ". In progress, press Enter to return to it";

pub(crate) fn active_call_suffix() -> &'static str {
	crate::i18n::tr(ACTIVE_CALL_SUFFIX)
}

/// The call this account is in right now, as a row for the top of the Calls tab:
/// its label and the row id (the call id behind the join prefix, so Enter on it
/// brings the call window back).
pub(crate) fn active_call_row(s: &AppState) -> Option<(String, String)> {
	let call_id = s.active_call_id.as_deref()?;
	if s.call_shows_incoming() || s.call_peer_name.is_empty() {
		return None;
	}
	let label = if s.call_video.video_call {
		crate::i18n::tr_fmt("Video call with {}", &[&s.call_peer_name])
	} else {
		crate::i18n::tr_fmt("Call with {}", &[&s.call_peer_name])
	};
	let label = format!("{}{}", label, active_call_suffix());
	Some((label, format!("{JOIN_ROW_PREFIX}{call_id}")))
}

/// Rebuilds the Calls tab when the call this account is in starts or ends, so its row appears and goes.
pub(crate) fn refresh_active_call_row(s: &mut AppState, parts: &WindowParts) {
	if s.active_tab == 6 {
		crate::ui::message_display::apply_chat_filter(s, parts);
	}
}

pub(crate) fn ongoing_call_suffix() -> &'static str {
	crate::i18n::tr(ONGOING_CALL_SUFFIX)
}

pub(crate) fn joinable_call_for_chat<'a>(s: &'a AppState, jid: &str) -> Option<&'a JoinableCall> {
	s.joinable_calls.iter().find(|c| !c.group_jid.is_empty() && c.group_jid == jid)
}

pub(crate) fn apply_call_buttons(s: &AppState, parts: &WindowParts, jid: &str) {
	let can_call = can_call(s, jid);
	let joinable = can_call && joinable_call_for_chat(s, jid).is_some();
	let c = &parts.conversations_parts;
	c.place_call_btn.show(can_call && !joinable);
	c.place_video_call_btn.show(can_call && !joinable);
	c.join_call_btn.show(joinable);
}

pub(crate) fn mark_joinable_rows(s: &AppState, parts: &WindowParts) {
	let Some(jid) = s.selected_chat.as_deref() else { return };
	let is_group = jid.ends_with("@g.us");
	let list = &parts.conversations_parts.messages_list;
	for (i, item) in s.display_items.iter().enumerate() {
		let whatsnap::DisplayItem::Single(msg) = item else { continue };
		let Some(call_id) = msg.id.strip_prefix("call:").filter(|_| msg.is_call()) else { continue };
		let mut text = item.format_display(is_group);
		if s.joinable_calls.iter().any(|c| c.call_id == call_id && c.group_jid == jid) {
			text.push_str(ongoing_call_suffix());
		}
		if list.get_string(i as u32).as_deref() != Some(text.as_str()) {
			list.set_string(i as u32, &text);
		}
	}
}

pub(crate) fn joinable_call_for_row(s: &AppState, msg: &whatsnap::Msg) -> Option<String> {
	let call_id = msg.id.strip_prefix("call:")?;
	s.joinable_calls.iter().any(|c| c.call_id == call_id).then(|| call_id.to_string())
}

pub(crate) fn on_joinable_calls(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, data: &serde_json::Value) {
	let calls: Vec<JoinableCall> = data
		.get("calls")
		.and_then(|c| c.as_array())
		.map(|list| {
			list.iter()
				.map(|c| JoinableCall {
					call_id: c.get("call_id").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
					group_jid: c.get("group_jid").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
					creator_name: c.get("creator_name").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
					video: c.get("video").and_then(|v| v.as_bool()).unwrap_or(false),
					connected: c.get("connected").and_then(|v| v.as_u64()).unwrap_or(0),
				})
				.filter(|c| !c.call_id.is_empty())
				.collect()
		})
		.unwrap_or_default();
	let mut s = state.borrow_mut();
	if s.joinable_calls == calls {
		return;
	}
	s.joinable_calls = calls;
	if s.active_tab == 6 {
		crate::ui::message_display::apply_chat_filter(&mut s, parts);
	}
	if let Some(jid) = s.selected_chat.clone() {
		apply_call_buttons(&s, parts, &jid);
		parts.conversations_parts.top_btns_panel.layout();
		mark_joinable_rows(&s, parts);
	}
}

pub(crate) fn join_group_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, call_id: Option<String>) {
	let mut s = state.borrow_mut();
	if call_id.is_some() && call_id == s.active_call_id {
		drop(s);
		parts.call_parts.frame.show(true);
		parts.call_parts.frame.iconize(false);
		parts.call_parts.frame.raise();
		return;
	}
	let call = match call_id {
		Some(id) => s.joinable_calls.iter().find(|c| c.call_id == id).cloned(),
		None => s.selected_chat.as_deref().and_then(|jid| joinable_call_for_chat(&s, jid)).cloned(),
	};
	let Some(call) = call else {
		drop(s);
		announce_call(parts, crate::i18n::tr("That call has ended."), Priority::High);
		return;
	};
	if s.active_call_id.is_some() || s.call_placing {
		drop(s);
		announce_call(parts, crate::i18n::tr("You're already in a call."), Priority::High);
		return;
	}
	let msg = serde_json::json!({
		"action": "join_group_call",
		"data": { "call_id": call.call_id, "video": false }
	});
	let _ = s.ws_tx.send(msg.to_string());
	if !call.group_jid.is_empty() {
		s.selected_chat = Some(call.group_jid.clone());
	}
	s.call_placing = true;
	s.call_pending_cancel = false;
	let group_name = s.contacts.get(&call.group_jid).cloned().unwrap_or_else(|| call.group_jid.clone());
	s.call_is_incoming = false;
	s.call_peer_name = group_name.clone();
	s.call_start_muted = s.settings.call_start_muted;
	s.call_connected_segment_start = None;
	s.call_connected_duration = std::time::Duration::ZERO;
	s.call_is_reconnecting = false;
	s.call_video = CallVideo { video_call: call.video, ..Default::default() };
	s.call_peer_is_saved = true;
	let c = &parts.call_parts;
	let win_title = crate::calls::helpers::format_call_window_title(false, true, call.video, &group_name, true, None);
	c.frame.set_title(&win_title);
	c.status_label.set_label(crate::i18n::tr("Joining call..."));
	c.caller_info.set_value(&crate::calls::helpers::call_outgoing_info_text(
		&group_name,
		None,
		call.video,
		true,
		crate::i18n::tr("Calling..."),
	));
	crate::calls::helpers::update_call_avatar(parts, &call.group_jid);
	c.caller_info.show(true);
	c.accept_btn.show(false);
	c.reject_btn.show(false);
	c.dismiss_btn.show(false);
	c.callback_btn.show(false);
	c.close_btn.show(false);
	c.mute_btn.set_label(crate::i18n::tr(if s.call_start_muted { "Unmute microphone" } else { "Mute microphone" }));
	c.mute_btn.show(true);
	c.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
	c.device_settings_btn.show(true);
	c.input_device_group.show(false);
	c.output_device_group.show(false);
	c.camera_device_group.show(false);
	c.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	c.camera_btn.show(false);
	c.add_participant_btn.show(false);
	crate::ui_commands::call_extras::hide_call_buttons(parts);
	c.leave_btn.set_label(crate::i18n::tr("Leave call"));
	c.leave_btn.show(true);
	crate::calls::helpers::show_call_device_combos(&s, parts);
	c.frame.show(true);
	drop(s);
	announce_call(parts, crate::i18n::tr("Joining call..."), Priority::High);
}

fn place_call_impl(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, video: bool) {
	if crate::ui_commands::blocking::stop_if_blocked(state, parts) {
		return;
	}
	let jid = {
		let s = state.borrow();
		if s.active_tab == 6 {
			let search_val = parts.conversations_parts.search_field.get_value().trim().to_string();
			let digits: String = search_val.chars().filter(|c| c.is_ascii_digit()).collect();
			let is_phone = !digits.is_empty() && search_val.chars().all(|c| c.is_ascii_digit() || "+- ()".contains(c));
			let has_matching_row = s.filtered_chats.iter().any(|j| !j.is_empty());
			let direct_dial = is_phone
				&& digits.len() >= 3
				&& (digits.len() >= 7 || search_val.starts_with('+') || !has_matching_row);
			if direct_dial {
				let own_jid = crate::ui::owner_draw::own_jid();
				let own_digits = own_jid.split('@').next().unwrap_or("");
				let normalized = whatsnap::phone::normalize_for_dial(own_digits, &search_val);
				format!("{}@s.whatsapp.net", normalized)
			} else {
				// A heading row has an empty jid and is never dialed.
				let row = |i: usize| s.filtered_chats.get(i).filter(|j| !j.is_empty()).cloned();
				let sel = parts.conversations_parts.conversations_list.get_selection().map(|i| i as usize);
				if let Some(target) = sel.and_then(&row) {
					target
				} else if !search_val.is_empty() {
					match (0..s.filtered_chats.len()).find_map(&row) {
						Some(target) => target,
						None => {
							drop(s);
							announce_call(
								parts,
								crate::i18n::tr("No matching contact or phone number to call."),
								Priority::High,
							);
							return;
						}
					}
				} else {
					drop(s);
					announce_call(
						parts,
						crate::i18n::tr("Select a contact or call from the list first."),
						Priority::High,
					);
					return;
				}
			}
		} else if let Some(j) = s.selected_chat.as_ref().filter(|j| can_call(&s, j)) {
			j.clone()
		} else {
			return;
		}
	};
	let jid = if let Some(sched_id) = jid.strip_prefix(SCHED_ROW_PREFIX) {
		let target = state
			.borrow()
			.scheduled_calls
			.iter()
			.find(|it| it.id == sched_id)
			.map(|it| it.jid.clone())
			.filter(|j| !j.is_empty());
		let Some(target) = target else { return };
		target
	} else {
		jid
	};
	let join = match jid.strip_prefix(JOIN_ROW_PREFIX) {
		Some(call_id) => Some(call_id.to_string()),
		None => joinable_call_for_chat(&state.borrow(), &jid).map(|c| c.call_id.clone()),
	};
	if join.is_some() {
		join_group_call(state, parts, join);
		return;
	}
	if state.borrow().active_tab != 6 {
		state.borrow_mut().selected_chat = Some(jid.clone());
	}
	dial(state, parts, jid, video);
}

pub(crate) fn call_contact(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, video: bool) {
	if crate::ui_commands::blocking::stop_if_blocked_jid(state, parts, &jid) || !can_call(&state.borrow(), &jid) {
		return;
	}
	dial(state, parts, jid, video);
}

pub(crate) fn place_call_targets(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	targets: Vec<String>,
	video: bool,
) {
	if targets.is_empty() {
		return;
	}
	if targets.len() == 1 {
		call_contact(state, parts, targets.into_iter().next().unwrap_or_default(), video);
		return;
	}
	if let Some(blocked_jid) = {
		let s = state.borrow();
		targets.iter().find(|j| s.blocked_jids.contains(*j)).cloned()
	} && crate::ui_commands::blocking::stop_if_blocked_jid(state, parts, &blocked_jid)
	{
		return;
	}
	{
		let s = state.borrow();
		if s.active_call_id.is_some() || s.call_placing {
			drop(s);
			announce_call(
				parts,
				crate::i18n::tr("You are already on a call. End the current call before placing a new one."),
				Priority::High,
			);
			return;
		}
	}
	let msg = serde_json::json!({
		"action": "place_call",
		"data": { "jid": targets[0], "targets": targets, "video": video }
	});
	let mut s = state.borrow_mut();
	let _ = s.ws_tx.send(msg.to_string());
	s.call_placing = true;
	s.call_pending_cancel = false;

	let names: Vec<String> = targets
		.iter()
		.map(|jid| {
			s.contacts
				.get(jid)
				.filter(|n| !n.is_empty())
				.cloned()
				.unwrap_or_else(|| crate::ui::contact_picker::display_name_for_jid(jid))
		})
		.collect();
	let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
	let name = crate::calls::helpers::join_names(&name_refs);

	s.call_is_incoming = false;
	s.call_last_target = Some((targets[0].clone(), video));
	s.call_peer_name = name.clone();
	s.call_start_muted = s.settings.call_start_muted;
	s.call_connected_segment_start = None;
	s.call_connected_duration = std::time::Duration::ZERO;
	s.call_is_reconnecting = false;
	s.call_video = CallVideo {
		is_video: false,
		peer_name: None,
		peer_phone: None,
		peer_camera_on: Some(false),
		local_camera_on: false,
		local_screen_on: false,
		camera_before_share: false,
		autostart_camera: video,
		video_call: video,
		..Default::default()
	};
	s.call_peer_is_saved = true;
	let win_title = crate::calls::helpers::ad_hoc_group_call_title(video, &name);
	parts.call_parts.frame.set_title(&win_title);
	let status_lbl = crate::i18n::tr_fmt("Starting group call with {}", &[&name]);
	parts.call_parts.status_label.set_label(&status_lbl);
	parts.call_parts.caller_info.set_value(&crate::calls::helpers::call_outgoing_info_text(
		&name,
		None,
		video,
		true,
		crate::i18n::tr("Calling..."),
	));
	crate::calls::helpers::update_call_avatar(parts, &targets[0]);
	parts.call_parts.caller_info.show(true);
	parts.call_parts.accept_btn.show(false);
	parts.call_parts.reject_btn.show(false);
	parts.call_parts.dismiss_btn.show(false);
	parts.call_parts.callback_btn.show(false);
	parts.call_parts.close_btn.show(false);
	parts.call_parts.mute_btn.set_label(crate::i18n::tr(if s.call_start_muted {
		"Unmute microphone"
	} else {
		"Mute microphone"
	}));
	parts.call_parts.mute_btn.show(true);
	parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
	parts.call_parts.device_settings_btn.show(true);
	parts.call_parts.input_device_group.show(false);
	parts.call_parts.output_device_group.show(false);
	parts.call_parts.camera_device_group.show(false);
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	parts.call_parts.camera_btn.show(false);
	hide_screen_share_controls(parts);
	parts.call_parts.add_participant_btn.show(false);
	crate::ui_commands::call_extras::hide_call_buttons(parts);
	parts.call_parts.leave_btn.set_label(crate::i18n::tr("Leave call"));
	parts.call_parts.leave_btn.show(true);
	crate::calls::helpers::show_call_device_combos(&s, parts);
	parts.call_parts.frame.show(true);
	drop(s);

	announce_call(parts, crate::i18n::tr("Placing group call..."), Priority::High);
}

fn dial(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, video: bool) {
	{
		let s = state.borrow();
		if s.active_call_id.is_some() || s.call_placing {
			drop(s);
			announce_call(
				parts,
				crate::i18n::tr("You are already on a call. End the current call before placing a new one."),
				Priority::High,
			);
			return;
		}
	}
	let msg = serde_json::json!({
		"action": "place_call",
		"data": { "jid": jid, "video": video }
	});
	let mut s = state.borrow_mut();
	let _ = s.ws_tx.send(msg.to_string());
	s.call_placing = true;
	s.call_pending_cancel = false;

	let is_group = jid.ends_with("@g.us");
	let (name, phone) = if is_group {
		(s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone()), None)
	} else {
		crate::calls::helpers::resolve_call_peer_name_and_phone(
			&s.contacts,
			&s.all_contacts,
			&jid,
			Some(&jid),
			None,
			None,
		)
	};
	s.call_is_incoming = false;
	s.call_last_target = Some((jid.clone(), video));
	s.call_peer_name = name.clone();
	s.call_start_muted = s.settings.call_start_muted;
	s.call_connected_segment_start = None;
	s.call_connected_duration = std::time::Duration::ZERO;
	s.call_is_reconnecting = false;
	let signals_video = video && !is_group;
	s.call_video = CallVideo {
		is_video: signals_video,
		peer_name: if is_group { None } else { Some(name.clone()) },
		peer_phone: phone,
		peer_camera_on: Some(false),
		local_camera_on: false,
		local_screen_on: false,
		camera_before_share: false,
		autostart_camera: video,
		video_call: video,
		..Default::default()
	};
	let is_saved = !is_group
		&& (s.contacts.contains_key(&jid) || s.all_contacts.iter().any(|c| c.jid == jid && !c.name.is_empty()));
	s.call_peer_is_saved = is_saved;
	let win_title = crate::calls::helpers::format_call_window_title(false, is_group, video, &name, is_saved, None);
	parts.call_parts.frame.set_title(&win_title);
	if is_group {
		let status_lbl = crate::i18n::tr_fmt("Starting group call in {}", &[&name]);
		parts.call_parts.status_label.set_label(&status_lbl);
		parts.call_parts.caller_info.set_value(&crate::calls::helpers::call_outgoing_info_text(
			&name,
			None,
			video,
			true,
			crate::i18n::tr("Calling..."),
		));
	} else {
		show_outgoing_call_status(&s, parts, crate::i18n::tr("Calling..."));
	}
	crate::calls::helpers::update_call_avatar(parts, &jid);
	parts.call_parts.caller_info.show(true);
	parts.call_parts.accept_btn.show(false);
	parts.call_parts.reject_btn.show(false);
	parts.call_parts.dismiss_btn.show(false);
	parts.call_parts.callback_btn.show(false);
	parts.call_parts.close_btn.show(false);
	parts.call_parts.mute_btn.set_label(crate::i18n::tr(if s.call_start_muted {
		"Unmute microphone"
	} else {
		"Mute microphone"
	}));
	parts.call_parts.mute_btn.show(true);
	parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
	parts.call_parts.device_settings_btn.show(true);
	parts.call_parts.input_device_group.show(false);
	parts.call_parts.output_device_group.show(false);
	parts.call_parts.camera_device_group.show(false);
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	parts.call_parts.camera_btn.show(false);
	hide_screen_share_controls(parts);
	parts.call_parts.add_participant_btn.show(false);
	crate::ui_commands::call_extras::hide_call_buttons(parts);
	parts.call_parts.leave_btn.set_label(crate::i18n::tr(if is_group { "Leave call" } else { "End call" }));
	parts.call_parts.leave_btn.show(true);
	crate::calls::helpers::show_call_device_combos(&s, parts);
	parts.call_parts.frame.show(true);
	drop(s);

	let placing_msg = match (is_group, video) {
		(true, _) => crate::i18n::tr("Placing group call..."),
		(false, true) => crate::i18n::tr("Placing video call..."),
		(false, false) => crate::i18n::tr("Placing call..."),
	};
	announce_call(parts, placing_msg, Priority::High);
}

/// Shows where a 1:1 call we placed has got to, the way WhatsApp's call
/// screen does: the status ("Calling...", "Ringing...", "Connecting...") as
/// the heading, and who we're calling with their number under it.
pub(crate) fn show_outgoing_call_status(s: &AppState, parts: &WindowParts, status: &str) {
	let c = &parts.call_parts;
	c.status_label.set_label(status);
	c.caller_info.set_value(&crate::calls::helpers::call_outgoing_info_text(
		&s.call_peer_name,
		s.call_video.peer_phone.as_deref(),
		s.call_video.video_call,
		false,
		status,
	));
}

/// The backend's `call_progress` event: the other phone got our call
/// ("ringing") or they answered ("connecting"). Only a 1:1 call we placed
/// that hasn't connected yet shows it.
pub(crate) fn on_call_progress(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, data: &serde_json::Value) {
	let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
	let progress = data.get("state").and_then(|p| p.as_str()).unwrap_or("");
	let s = state.borrow();
	let waiting = (s.active_call_id.as_deref() == Some(call_id) || s.call_placing)
		&& !s.call_is_incoming
		&& s.call_video.peer_name.is_some()
		&& s.active_call_audio.is_none();
	if let Some(status) = crate::calls::helpers::outgoing_call_status(progress).filter(|_| waiting) {
		show_outgoing_call_status(&s, parts, status);
		announce_call(parts, status, Priority::High);
		if progress == "ringing" {
			let needs_ringback = !s.call_ringback_on;
			let self_phone = s.call_self_phone.clone();
			drop(s);
			if needs_ringback {
				let mut s = state.borrow_mut();
				crate::audio::start_call_ringback(&mut s, &self_phone);
			}
		} else if progress == "connecting" {
			drop(s);
			let mut s = state.borrow_mut();
			crate::audio::stop_call_ringing_sound(&mut s);
		}
	}
}

pub(crate) fn place_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	place_call_impl(state, parts, false);
}

pub(crate) fn place_video_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	place_call_impl(state, parts, true);
}

pub(crate) fn answer_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	crate::backend::events::call_log(parts, &s, "answer pressed", "");
	if s.call_answer_deadline.is_some() {
		return;
	}
	if let Some(call_id) = &s.active_call_id {
		let msg = serde_json::json!({
			"action": "answer_call",
			"data": { "call_id": call_id }
		});
		let _ = s.ws_tx.send(msg.to_string());
		stop_call_ringing_sound(&mut s);
		s.call_answer_deadline = Some(std::time::Instant::now());
		parts.conversations_parts.incoming_call_banner.show(false);
		parts.conversations_parts.panel.layout();
		parts.frame.layout();
		let is_group = s.call_video.peer_name.is_none();
		let win_title = crate::calls::helpers::format_call_window_title(
			false,
			is_group,
			s.call_video.video_call,
			&s.call_peer_name,
			s.call_peer_is_saved,
			None,
		);
		parts.call_parts.frame.set_title(&win_title);
		parts.call_parts.status_label.set_label(crate::i18n::tr("Connecting..."));
		parts.call_parts.device_settings_btn.show(true);
		parts.call_parts.leave_btn.show(true);
		parts.call_parts.accept_btn.show(false);
		parts.call_parts.reject_btn.show(false);
		parts.call_parts.dismiss_btn.show(false);
		parts.call_parts.callback_btn.show(false);
		parts.call_parts.close_btn.show(false);
		parts.call_parts.input_device_group.show(false);
		parts.call_parts.output_device_group.show(false);
		parts.call_parts.camera_device_group.show(false);
		parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
		parts.call_parts.leave_btn.set_focus();
		announce_call(parts, crate::i18n::tr("Connecting..."), Priority::High);
	}
}

pub(crate) fn call_hotkey(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	hotkey: crate::calls::hotkeys::CallHotkey,
) {
	if state.borrow().call_waiting.is_some() {
		match hotkey {
			crate::calls::hotkeys::CallHotkey::Answer => answer_waiting_call(state, parts),
			crate::calls::hotkeys::CallHotkey::Reject => decline_waiting_call(state, parts),
		}
		return;
	}
	let ringing = {
		let s = state.borrow();
		s.active_call_id.is_some() && s.call_answer_deadline.is_none() && s.call_is_incoming
	};
	if !ringing {
		return;
	}
	match hotkey {
		crate::calls::hotkeys::CallHotkey::Answer => answer_call(state, parts),
		crate::calls::hotkeys::CallHotkey::Reject => reject_call(state, parts),
	}
}

pub(crate) fn reject_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	crate::backend::events::call_log(parts, &s, "reject pressed", "");
	if let Some(call_id) = &s.active_call_id {
		let msg = serde_json::json!({
			"action": "reject_call",
			"data": { "call_id": call_id }
		});
		let _ = s.ws_tx.send(msg.to_string());
		parts.conversations_parts.incoming_call_banner.show(false);
		parts.conversations_parts.panel.layout();
		parts.frame.layout();
		parts.call_parts.frame.show(false);
		parts.call_parts.device_settings_btn.show(false);
		parts.call_parts.input_device_group.show(false);
		parts.call_parts.output_device_group.show(false);
		parts.call_parts.camera_device_group.show(false);
		parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
		parts.call_parts.dismiss_btn.show(false);
		parts.call_parts.callback_btn.show(false);
		parts.call_parts.close_btn.show(false);
		s.active_call_id = None;
		crate::audio::stop_call_reconnect_tone(&mut s);
		refresh_active_call_row(&mut s, parts);
		s.active_call_video_send = None;
		s.call_video_port = None;
		s.call_participants.clear();
		s.call_video = CallVideo::default();
		s.call_answer_deadline = None;
		s.incoming_call_caller = None;
		stop_call_ringing_sound(&mut s);
		play_call_fail_sound(&mut s);
	}
}

/// Hides the waiting call's buttons, stops its tone and forgets it.
pub(crate) fn clear_waiting_call(s: &mut AppState, parts: &WindowParts) {
	s.call_waiting = None;
	s.call_hotkeys = None;
	crate::audio::stop_call_waiting_tone(s);
	parts.call_parts.waiting_answer_btn.show(false);
	parts.call_parts.waiting_decline_btn.show(false);
	parts.call_parts.frame.layout();
}

/// Ends the current call and answers the one waiting (WhatsApp's "End and
/// accept"). The backend ends this call and sends the waiting one as an
/// incoming call marked to be answered at once.
pub(crate) fn answer_waiting_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	let Some((waiting_id, _)) = s.call_waiting.clone() else { return };
	crate::backend::events::call_log(parts, &s, "end and answer pressed", &waiting_id);
	let msg = serde_json::json!({
		"action": "answer_waiting_call",
		"data": { "call_id": waiting_id }
	});
	let _ = s.ws_tx.send(msg.to_string());
	clear_waiting_call(&mut s, parts);
	if s.active_call_id.is_some() {
		end_call_locally(&mut s, parts);
	}
	announce_call(parts, crate::i18n::tr("Answering..."), Priority::High);
}

/// Declines the waiting call and stays on the current one.
pub(crate) fn decline_waiting_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	let Some((waiting_id, _)) = s.call_waiting.clone() else { return };
	crate::backend::events::call_log(parts, &s, "decline waiting pressed", &waiting_id);
	let msg = serde_json::json!({
		"action": "decline_waiting_call",
		"data": { "call_id": waiting_id }
	});
	let _ = s.ws_tx.send(msg.to_string());
	clear_waiting_call(&mut s, parts);
	parts.call_parts.leave_btn.set_focus();
	announce_call(parts, crate::i18n::tr("Waiting call declined."), Priority::High);
}

pub(crate) fn leave_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	crate::backend::events::call_log(parts, &s, "leave pressed", "");
	if let Some(call_id) = &s.active_call_id {
		let msg = serde_json::json!({
			"action": "leave_call",
			"data": { "call_id": call_id }
		});
		let _ = s.ws_tx.send(msg.to_string());
		end_call_locally(&mut s, parts);
	} else if s.call_placing {
		s.call_pending_cancel = true;
		parts.conversations_parts.incoming_call_banner.show(false);
		parts.conversations_parts.panel.layout();
		parts.frame.layout();
		parts.call_parts.frame.show(false);
		parts.call_parts.device_settings_btn.show(false);
		parts.call_parts.input_device_group.show(false);
		parts.call_parts.output_device_group.show(false);
		parts.call_parts.camera_device_group.show(false);
		parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
		stop_call_ringing_sound(&mut s);
	}
}

/// The app's side of ending the current call: hide the call window, clear
/// the call state and play the end sound. The backend is told separately.
fn end_call_locally(s: &mut AppState, parts: &WindowParts) {
	parts.conversations_parts.incoming_call_banner.show(false);
	parts.conversations_parts.panel.layout();
	parts.frame.layout();
	parts.call_parts.frame.show(false);
	parts.call_parts.device_settings_btn.show(false);
	parts.call_parts.input_device_group.show(false);
	parts.call_parts.output_device_group.show(false);
	parts.call_parts.camera_device_group.show(false);
	parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
	s.active_call_id = None;
	refresh_active_call_row(s, parts);
	s.active_call_audio = None;
	s.active_call_video_send = None;
	s.call_video_port = None;
	s.call_participants.clear();
	s.call_video = CallVideo::default();
	s.call_answer_deadline = None;
	s.call_is_reconnecting = false;
	crate::audio::stop_call_reconnect_tone(s);
	stop_call_ringing_sound(s);
	play_call_fail_sound(s);
}

pub(crate) fn dismiss_incoming_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if !s.call_is_incoming || s.active_call_id.is_none() || s.active_call_audio.is_some() {
		return;
	}
	let caller = s.call_peer_name.clone();
	stop_call_ringing_sound(&mut s);
	drop(s);
	parts.call_parts.frame.show(false);
	let banner_lbl = crate::i18n::tr_fmt("Incoming call from {}", &[&caller]);
	parts.conversations_parts.incoming_call_banner_label.set_label(&banner_lbl);
	parts.conversations_parts.incoming_call_banner.show(true);
	parts.conversations_parts.panel.layout();
	parts.frame.layout();
	parts.conversations_parts.incoming_call_restore_btn.set_focus();
	announce_call(
		parts,
		crate::i18n::tr(
			"Incoming call minimized and muted. Banner available at top of window to answer, decline, or reopen.",
		),
		live_region::Priority::High,
	);
}

pub(crate) fn restore_incoming_call(_state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	parts.conversations_parts.incoming_call_banner.show(false);
	parts.conversations_parts.panel.layout();
	parts.frame.layout();
	parts.call_parts.frame.show(true);
	parts.call_parts.frame.raise();
	parts.call_parts.accept_btn.set_focus();
}

pub(crate) fn redial_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let target = state.borrow().call_last_target.clone();
	parts.call_parts.callback_btn.show(false);
	parts.call_parts.close_btn.show(false);
	if let Some((jid, is_video)) = target {
		dial(state, parts, jid, is_video);
	}
}

pub(crate) fn close_call_window(parts: &Rc<WindowParts>) {
	parts.call_parts.frame.show(false);
}

pub(crate) fn mute_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if let Some(audio) = &s.active_call_audio {
		let current = audio.is_muted.load(std::sync::atomic::Ordering::Relaxed);
		audio.is_muted.store(!current, std::sync::atomic::Ordering::Relaxed);
		let status = crate::i18n::tr(if !current { "Microphone muted." } else { "Microphone unmuted." });
		parts.call_parts.mute_btn.set_label(crate::i18n::tr(if !current {
			"Unmute microphone"
		} else {
			"Mute microphone"
		}));
		drop(s);
		announce_call(parts, status, Priority::High);
		let s = state.borrow();
		if let Some(call_id) = &s.active_call_id {
			let payload = serde_json::json!({
				"action": "mute_call",
				"data": { "call_id": call_id, "muted": !current }
			});
			let _ = s.ws_tx.send(payload.to_string());
		}
	} else if s.active_call_id.is_some() || s.call_placing || s.incoming_call_caller.is_some() {
		s.call_start_muted = !s.call_start_muted;
		let muted = s.call_start_muted;
		parts.call_parts.mute_btn.set_label(crate::i18n::tr(if muted {
			"Unmute microphone"
		} else {
			"Mute microphone"
		}));
		let status = crate::i18n::tr(if muted { "Microphone muted." } else { "Microphone unmuted." });
		drop(s);
		announce_call(parts, status, Priority::High);
	}
}

pub(crate) fn toggle_call_device_settings(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let c = &parts.call_parts;
	let is_shown = c.input_device_group.is_shown();
	if is_shown {
		c.input_device_group.show(false);
		c.output_device_group.show(false);
		c.camera_device_group.show(false);
		c.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
		c.frame.layout();
		c.device_settings_btn.set_focus();
		announce_call(parts, crate::i18n::tr("Audio and video settings closed."), live_region::Priority::Medium);
	} else {
		let s = state.borrow();
		crate::calls::helpers::show_call_device_combos(&s, parts);
		drop(s);
		c.input_device_group.show(true);
		c.output_device_group.show(true);
		// camera combo visibility is handled by show_call_device_combos based on is_video
		c.device_settings_btn.set_label(crate::i18n::tr("Hide device settings"));
		c.frame.layout();
		// Keep focus on device settings button, don't steal it
		announce_call(parts, crate::i18n::tr("Audio and video settings opened."), Priority::Medium);
	}
}

pub(crate) fn set_call_input_device(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, name: Option<String>) {
	let mut s = state.borrow_mut();
	if let Some(audio) = &s.active_call_audio {
		audio.set_input_device(name.clone());
	}
	s.settings.input_device_name = name;
	s.settings.save();
	announce_call(parts, crate::i18n::tr("Microphone changed."), Priority::High);
}

pub(crate) fn set_call_output_device(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, name: Option<String>) {
	let mut s = state.borrow_mut();
	if let Some(audio) = &s.active_call_audio {
		audio.set_output_device(name.clone());
	}
	if name != s.settings.call_output_device_name {
		s.settings.call_output_device_name = name;
		crate::audio::reopen_call_audio_stream(&mut s);
	}
	s.settings.save();
	announce_call(parts, crate::i18n::tr("Speaker changed."), Priority::High);
}

pub(crate) fn set_call_camera_device(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, name: Option<String>) {
	let mut s = state.borrow_mut();
	if let Some(video_send) = &s.active_call_video_send {
		video_send.set_device(name.clone());
	}
	s.settings.camera_device_name = name;
	s.settings.save();
	announce_call(parts, crate::i18n::tr("Camera changed."), Priority::High);
}

pub(crate) fn toggle_camera(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	let Some(call_id) = s.active_call_id.clone() else { return };

	if s.call_video.local_camera_on {
		s.active_call_video_send = None;
		s.call_video.local_camera_on = false;
		send_call_toggle(&s, "set_video", &call_id, false);
		parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
		let stopped_sharing = if s.call_video.local_screen_on {
			s.call_video.local_screen_on = false;
			s.call_video.screen_send = None;
			s.call_video.camera_before_share = false;
			set_system_audio(&mut s, false);
			send_call_toggle(&s, "set_screen_share", &call_id, false);
			parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
			true
		} else {
			false
		};
		drop(s);
		let message = if stopped_sharing {
			crate::i18n::tr("Camera off. Screen sharing stopped.").to_string()
		} else {
			local_camera_announcement(false).to_string()
		};
		announce_call(parts, &message, Priority::High);
		return;
	}

	let Some(port) = s.call_video_port else {
		if s.incoming_call_caller.is_some() || s.call_placing {
			s.call_video.autostart_camera = !s.call_video.autostart_camera;
			let on = s.call_video.autostart_camera;
			parts.call_parts.camera_btn.set_label(crate::i18n::tr(if on {
				"Turn camera off"
			} else {
				"Turn camera on"
			}));
			drop(s);
			announce_call(parts, local_camera_announcement(on), Priority::High);
			return;
		}
		drop(s);
		announce_call(
			parts,
			crate::i18n::tr("The camera isn't ready yet - wait for the call to connect."),
			Priority::High,
		);
		return;
	};
	let was_sharing = s.call_video.local_screen_on && s.call_video.screen_send.is_none();
	start_camera(&mut s, port);
	if was_sharing {
		s.call_video.local_screen_on = false;
		s.call_video.camera_before_share = false;
		set_system_audio(&mut s, false);
		send_call_toggle(&s, "set_screen_share", &call_id, false);
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
	} else {
		send_call_toggle(&s, "set_video", &call_id, true);
	}
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera off"));
	if !s.call_video.video_call {
		s.call_video.video_call = true;
		s.call_video.is_video = true;
		show_screen_share_controls(&s, parts);
	}
	let is_group = s.call_participants.len() > 1 || s.call_video.peer_name.is_none();
	let name = s.call_peer_name.clone();
	let is_saved = s.call_peer_is_saved;
	let is_incoming = s.call_shows_incoming();
	let elapsed = s.call_connected_duration + s.call_connected_segment_start.map(|t| t.elapsed()).unwrap_or_default();
	let secs = elapsed.as_secs();
	let clock = if secs > 0 { Some(crate::calls::helpers::format_call_duration(secs)) } else { None };
	let win_title =
		crate::calls::helpers::format_call_window_title(is_incoming, is_group, true, &name, is_saved, clock.as_deref());
	parts.call_parts.frame.set_title(&win_title);
	let running_info = crate::calls::helpers::call_running_info_text(
		s.call_info_direction(),
		true,
		&name,
		secs,
		s.call_is_reconnecting,
	);
	parts.call_parts.caller_info.set_value(&running_info);
	crate::calls::helpers::show_call_device_combos(&s, parts);
	drop(s);
	let message = if was_sharing {
		local_screen_share_announcement(false, None, true)
	} else {
		local_camera_announcement(true).to_string()
	};
	announce_call(parts, &message, Priority::High);
}

pub(crate) fn send_call_options(s: &AppState) {
	let msg = serde_json::json!({
		"action": "set_call_options",
		"data": { "dual_stream_screen_share": s.settings.dual_stream_screen_share }
	});
	let _ = s.ws_tx.send(msg.to_string());
}

fn send_call_toggle(s: &AppState, action: &str, call_id: &str, enabled: bool) {
	let msg = serde_json::json!({
		"action": action,
		"data": { "call_id": call_id, "enabled": enabled }
	});
	let _ = s.ws_tx.send(msg.to_string());
}

fn start_camera(s: &mut AppState, port: u16) {
	let device = s.settings.camera_device_name.clone();
	let ui_tx = s.ui_tx.clone();
	s.active_call_video_send = Some(video_send::start_video_send(port, VideoSource::Camera, device, ui_tx));
	s.call_video.local_camera_on = true;
}

pub(crate) fn toggle_screen_share(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	let Some(call_id) = s.active_call_id.clone() else { return };
	if !s.call_video.local_screen_on && !s.call_video.local_camera_on {
		drop(s);
		announce_call(
			parts,
			crate::i18n::tr("Camera must be turned on to share your screen. Turn your camera on first."),
			Priority::High,
		);
		return;
	}
	let Some(port) = s.call_video_port else {
		drop(s);
		announce_call(
			parts,
			crate::i18n::tr("Screen sharing isn't ready yet - wait for the call to connect."),
			Priority::High,
		);
		return;
	};

	if s.call_video.local_screen_on && s.call_video.screen_send.take().is_some() {
		// A dual-stream share: the camera never moved.
		s.call_video.local_screen_on = false;
		set_system_audio(&mut s, false);
		send_call_toggle(&s, "set_screen_share", &call_id, false);
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
		drop(s);
		announce_call(parts, &local_screen_share_announcement(false, None, false), Priority::High);
		return;
	}
	if s.call_video.local_screen_on {
		let camera_returns = s.call_video.camera_before_share;
		s.call_video.local_screen_on = false;
		s.call_video.camera_before_share = false;
		set_system_audio(&mut s, false);
		send_call_toggle(&s, "set_screen_share", &call_id, false);
		if camera_returns {
			start_camera(&mut s, port);
			parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera off"));
		} else {
			s.active_call_video_send = None;
			send_call_toggle(&s, "set_video", &call_id, false);
		}
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
		drop(s);
		announce_call(parts, &local_screen_share_announcement(false, None, camera_returns), Priority::High);
		return;
	}
	drop(s);

	let Some(choice) = crate::ui::dialogs::screen_picker::pick_share_target(&parts.call_parts.frame) else { return };
	let Some(with_sound) = ask_share_sound(parts) else { return };
	let mut s = state.borrow_mut();
	if s.active_call_id.as_deref() != Some(call_id.as_str()) || s.call_video.local_screen_on {
		return;
	}
	let Some(port) = s.call_video_port else { return };

	let camera_was_on = s.call_video.local_camera_on;
	let ui_tx = s.ui_tx.clone();
	let source = VideoSource::Screen(choice.target);
	if let Some(screen_port) = s.call_video.screen_port.filter(|_| camera_was_on) {
		s.call_video.screen_send = Some(video_send::start_video_send(screen_port, source, None, ui_tx));
		s.call_video.local_screen_on = true;
		let msg = serde_json::json!({
			"action": "set_screen_share",
			"data": { "call_id": call_id, "enabled": true, "dual": true }
		});
		let _ = s.ws_tx.send(msg.to_string());
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Stop sharing screen"));
		if with_sound {
			set_system_audio(&mut s, true);
		}
		drop(s);
		let shared = local_screen_share_announcement(true, choice.window_title.as_deref(), false);
		if with_sound {
			announce_call(parts, &format!("{shared} {}", SYSTEM_AUDIO_ANNOUNCEMENT), Priority::High);
		} else {
			announce_call(parts, &shared, Priority::High);
		}
		return;
	}
	s.active_call_video_send = Some(video_send::start_video_send(port, source, None, ui_tx));
	s.call_video.local_screen_on = true;
	s.call_video.local_camera_on = false;
	s.call_video.camera_before_share = camera_was_on;
	if !camera_was_on {
		send_call_toggle(&s, "set_video", &call_id, true);
	}
	send_call_toggle(&s, "set_screen_share", &call_id, true);
	parts.call_parts.screen_btn.set_label(crate::i18n::tr("Stop sharing screen"));
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	if with_sound {
		set_system_audio(&mut s, true);
	}
	drop(s);
	let shared = local_screen_share_announcement(true, choice.window_title.as_deref(), camera_was_on);
	if with_sound {
		announce_call(parts, &format!("{shared} {}", SYSTEM_AUDIO_ANNOUNCEMENT), Priority::High);
	} else {
		announce_call(parts, &shared, Priority::High);
	}
}

fn ask_share_sound(parts: &WindowParts) -> Option<bool> {
	let dialog = MessageDialog::builder(
		&parts.call_parts.frame,
		crate::i18n::tr(
			"Share your computer's sound along with your screen? The others will hear everything it plays, \
			 your screen reader included, while your microphone is on.",
		),
		crate::i18n::tr("Share screen"),
	)
	.with_style(
		MessageDialogStyle::YesNo
			| MessageDialogStyle::Cancel
			| MessageDialogStyle::NoDefault
			| MessageDialogStyle::IconQuestion,
	)
	.build();
	dialog.set_yes_no_labels(crate::i18n::tr("Share screen and sound"), crate::i18n::tr("Share screen only"));
	match dialog.show_modal() {
		id if id == wxdragon::id::ID_YES => Some(true),
		id if id == wxdragon::id::ID_NO => Some(false),
		_ => None,
	}
}

pub(crate) fn set_system_audio(s: &mut AppState, on: bool) {
	let ui_tx = s.ui_tx.clone();
	if let Some(audio) = s.active_call_audio.as_mut() {
		audio.share_system_audio(on, &ui_tx);
	}
}

pub(crate) fn show_screen_share_controls(s: &AppState, parts: &WindowParts) {
	let c = &parts.call_parts;
	let shown = s.call_video.video_call;
	c.screen_btn.set_label(crate::i18n::tr(if s.call_video.local_screen_on {
		"Stop sharing screen"
	} else {
		"Share screen"
	}));
	c.screen_btn.show(shown);
	c.frame.layout();
}

pub(crate) fn hide_screen_share_controls(parts: &WindowParts) {
	let c = &parts.call_parts;
	c.screen_btn.set_label(crate::i18n::tr("Share screen"));
	c.screen_btn.show(false);
}

pub(crate) fn system_audio_failed(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, reason: String) {
	let mut s = state.borrow_mut();
	if !s.active_call_audio.as_ref().is_some_and(|audio| audio.sharing_system_audio()) {
		return;
	}
	set_system_audio(&mut s, false);
	drop(s);
	let reason_text = crate::i18n::translate_backend_message(&reason);
	let msg = crate::i18n::tr_fmt("Couldn't share your computer's sound: {}", &[&reason_text]);
	announce_call(parts, &msg, Priority::High);
}

/// WhatsApp's mic health warning: the microphone gives only silence while
/// the call isn't muted, or picks up sound again after that.
pub(crate) fn mic_health(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, silent: bool) {
	let in_call = state.try_borrow().map(|s| s.active_call_audio.is_some()).unwrap_or(false);
	if !in_call {
		return;
	}
	let msg = if silent {
		crate::i18n::tr(
			"Your microphone isn't picking up any sound. Check that it's connected and not muted in Windows.",
		)
	} else {
		crate::i18n::tr("Your microphone is picking up sound again.")
	};
	announce_call(parts, msg, Priority::High);
}

/// The capture thread couldn't read the screen at all, so the share never
/// started - the screen counterpart of `camera_failed`.
pub(crate) fn screen_share_failed(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, reason: String) {
	let mut s = state.borrow_mut();
	if !s.call_video.local_screen_on {
		return;
	}
	if s.call_video.screen_send.take().is_some() {
		s.call_video.local_screen_on = false;
		set_system_audio(&mut s, false);
		if let Some(call_id) = s.active_call_id.clone() {
			send_call_toggle(&s, "set_screen_share", &call_id, false);
		}
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
		drop(s);
		let reason_text = crate::i18n::translate_backend_message(&reason);
		let msg = crate::i18n::tr_fmt("Couldn't share the screen: {}", &[&reason_text]);
		announce_call(parts, &msg, Priority::High);
		return;
	}
	s.active_call_video_send = None;
	s.call_video.local_screen_on = false;
	s.call_video.camera_before_share = false;
	set_system_audio(&mut s, false);
	if let Some(call_id) = s.active_call_id.clone() {
		send_call_toggle(&s, "set_screen_share", &call_id, false);
		send_call_toggle(&s, "set_video", &call_id, false);
	}
	parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
	drop(s);
	let reason_text = crate::i18n::translate_backend_message(&reason);
	let msg = crate::i18n::tr_fmt("Couldn't share the screen: {}", &[&reason_text]);
	announce_call(parts, &msg, Priority::High);
}

/// The screen being shared is reaching the others as a black picture, or has
/// stopped doing so. Said out loud because nothing else would tell someone
/// using a screen reader's screen curtain that the curtain is all anyone sees.
/// The other side's video: draw the newest picture, or hide the video when it
/// stopped or the call's receiver went away.
pub(crate) fn peer_video(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	event: crate::calls::video_receive::PeerVideoEvent,
) {
	use crate::calls::video_receive::{PeerVideoEvent, take_picture};
	let session = state.borrow().call_video.peer_video.as_ref().map(|v| v.session);
	match event {
		PeerVideoEvent::Picture => {
			let Some(picture) = session.and_then(take_picture) else { return };
			let (held, ignored) = {
				let s = state.borrow();
				(s.call_video.peer_video_held, s.call_video.peer_video_ignored)
			};
			if held {
				if !ignored {
					ask_to_show_peer_video(state, parts);
				}
				return;
			}
			let Some(bitmap) = wxdragon::bitmap::Bitmap::from_rgba(&picture.rgba, picture.width, picture.height) else {
				return;
			};
			parts.call_parts.peer_video.set_bitmap(&bitmap);
			if !parts.call_parts.peer_video.is_shown() {
				show_peer_video(parts, true);
			}
		}
		PeerVideoEvent::Stopped => {
			if session.is_some() {
				// Like WA Web's banner, the question goes with the video; it's
				// asked again if the video comes back.
				state.borrow_mut().call_video.peer_video_ignored = false;
				close_peer_video_prompt();
				show_peer_video(parts, false);
			}
		}
		PeerVideoEvent::Ended(ended) => {
			if session.is_none_or(|current| current == ended) {
				close_peer_video_prompt();
				show_peer_video(parts, false);
			}
		}
	}
}

thread_local! {
	static PEER_VIDEO_PROMPT: RefCell<Option<Dialog>> = const { RefCell::new(None) };
}

fn close_peer_video_prompt() {
	if let Some(dialog) = PEER_VIDEO_PROMPT.with(|p| p.borrow_mut().take()) {
		dialog.destroy();
	}
}

/// WA Web's banner for video from someone who isn't a saved contact:
/// "{name} is sharing video", Accept or Ignore. A small dialog over the call
/// window instead of a banner, so it takes focus and a screen reader reads it;
/// the call's controls stay usable while it's open. Escape ignores.
fn ask_to_show_peer_video(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	if PEER_VIDEO_PROMPT.with(|p| p.borrow().is_some()) {
		return;
	}
	let name = state.borrow().call_peer_name.clone();
	let message = crate::i18n::tr_fmt("{} is sharing video", &[&name]);
	let dialog = Dialog::builder(&parts.call_parts.frame, &message).with_style(DialogStyle::DefaultDialogStyle).build();
	crate::ui::theme::style_content(&dialog);
	let panel = Panel::builder(&dialog).build();
	crate::ui::theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();
	let text = StaticText::builder(&panel).with_label(&message).build();
	text.set_font(&crate::ui::theme::Fonts::body_strong());
	sizer.add(&text, 0, SizerFlag::All, 12);
	let accept_btn = Button::builder(&panel).with_label(crate::i18n::tr("Accept")).build();
	crate::ui::dialog_look::pill_button(&accept_btn, true, crate::ui::theme::Palette::CONTENT_BG());
	let ignore_btn = Button::builder(&panel).with_label(crate::i18n::tr("Ignore")).build();
	crate::ui::dialog_look::pill_button(&ignore_btn, false, crate::ui::theme::Palette::CONTENT_BG());
	crate::ui::dialog_look::button_row(&sizer, &[&accept_btn, &ignore_btn]);
	panel.set_sizer(sizer, true);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dialog.set_sizer_and_fit(outer, true);
	dialog.center();

	let accept_state = Rc::clone(state);
	accept_btn.on_click(move |_| {
		accept_state.borrow_mut().call_video.peer_video_held = false;
		dialog.close(false);
	});
	let ignore_state = Rc::clone(state);
	ignore_btn.on_click(move |_| {
		ignore_state.borrow_mut().call_video.peer_video_ignored = true;
		dialog.close(false);
	});
	let escape_state = Rc::clone(state);
	dialog.bind_internal(EventType::CHAR_HOOK, move |event| {
		let event = WindowEventData::new(event);
		if let WindowEventData::Keyboard(ref key) = event
			&& crate::ui::keys::is_escape(key.get_key_code())
		{
			event.skip(false);
			escape_state.borrow_mut().call_video.peer_video_ignored = true;
			dialog.close(false);
		} else {
			event.skip(true);
		}
	});
	let call_frame = parts.call_parts.frame;
	dialog.on_close(move |event| {
		event.skip(false);
		PEER_VIDEO_PROMPT.with(|p| p.borrow_mut().take());
		dialog.destroy();
		call_frame.raise();
	});
	PEER_VIDEO_PROMPT.with(|p| *p.borrow_mut() = Some(dialog));
	dialog.show(true);
	accept_btn.set_focus();
}

/// Shows the video in the avatar's place, or puts the avatar back. Nothing is
/// announced: the camera announcements already say when it comes and goes,
/// and focus stays where it was.
fn show_peer_video(parts: &Rc<WindowParts>, show: bool) {
	let c = &parts.call_parts;
	if c.peer_video.is_shown() == show {
		return;
	}
	c.peer_video.show(show);
	c.avatar_bitmap.show(!show);
	if show {
		let size = c.frame.get_size();
		if size.width < 760 || size.height < 820 {
			c.frame.set_size(Size::new(size.width.max(760), size.height.max(820)));
		}
	}
	c.panel.layout();
	c.frame.layout();
}

pub(crate) fn screen_share_black(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, black: bool) {
	if !state.borrow().call_video.local_screen_on {
		return;
	}
	announce_call(
		parts,
		crate::i18n::tr(if black {
			"Your screen is being shared as a black picture. If your screen reader's screen curtain is on, turn it off so the others can see your screen."
		} else {
			"Your screen is visible to the others now."
		}),
		live_region::Priority::High,
	);
}

pub(crate) fn camera_failed(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, reason: String) {
	let mut s = state.borrow_mut();
	if s.call_video.local_screen_on && s.call_video.screen_send.is_none() {
		return;
	}
	s.active_call_video_send = None;
	s.call_video.local_camera_on = false;
	if let Some(call_id) = s.active_call_id.clone() {
		send_call_toggle(&s, "set_video", &call_id, false);
	}
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	drop(s);
	let reason_text = crate::i18n::translate_backend_message(&reason);
	let msg = crate::i18n::tr_fmt("Couldn't start the camera: {}", &[&reason_text]);
	announce_call(parts, &msg, Priority::High);
}

const MENU_CALL: i32 = 4501;
const MENU_VIDEO_CALL: i32 = 4502;
const MENU_OPEN_CHAT: i32 = 4503;
const MENU_DELETE_CONTACT: i32 = 4504;
const MENU_DELETE_CALL: i32 = 4506;
const MENU_CLEAR_CALL_LOG: i32 = 4507;
const MENU_TOGGLE_FAVORITE: i32 = 4508;
const MENU_SELECT_CALLS: i32 = 4509;
const MENU_SCHEDULE_CALL_WITH: i32 = 4510;
const MENU_COPY_NUMBER: i32 = 4511;
const MENU_SAVE_CONTACT: i32 = 4512;

fn call_id_at(s: &AppState, idx: usize) -> Option<String> {
	s.filtered_call_ids.get(idx).filter(|id| !id.is_empty()).cloned()
}

fn call_ids_at(s: &AppState, idx: usize) -> Vec<String> {
	if let Some(group) = s.filtered_call_groups.get(idx)
		&& !group.is_empty()
	{
		return group.clone();
	}
	call_id_at(s, idx).into_iter().collect()
}

/// Deletes the call or merged contact call thread on a Recent calls row. Single
/// calls delete immediately; multi-call threads confirm so one accidental key
/// never wipes a person's whole history.
pub(crate) fn delete_call_at(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let sched_target = {
		let s = state.borrow();
		if s.active_tab != 6 {
			return;
		}
		s.filtered_chats
			.get(idx)
			.and_then(|j| j.strip_prefix(SCHED_ROW_PREFIX))
			.and_then(|id| s.scheduled_calls.iter().find(|it| it.id == id).cloned())
	};
	if let Some(it) = sched_target {
		let title = if it.title.is_empty() {
			crate::i18n::tr("Scheduled call").to_string()
		} else {
			it.title
		};
		let chat_name = if it.chat_name.is_empty() {
			resolve_peer_name_and_subtitle(&state.borrow(), &it.jid).0
		} else {
			it.chat_name
		};
		cancel_scheduled_call_confirm(state, parts, it.id, it.jid, title, chat_name);
		return;
	}
	let (call_ids, target_name) = {
		let s = state.borrow();
		if s.active_tab != 6 {
			return;
		}
		let ids = call_ids_at(&s, idx);
		let name = s
			.filtered_chats
			.get(idx)
			.filter(|j| !j.is_empty())
			.map(|j| resolve_peer_name_and_subtitle(&s, j.strip_prefix(JOIN_ROW_PREFIX).unwrap_or(j)).0)
			.unwrap_or_default();
		(ids, name)
	};
	if call_ids.is_empty() {
		return;
	}
	if call_ids.len() > 1 {
		let msg = if target_name.is_empty() {
			crate::i18n::tr_fmt(
				"Delete all {} calls in this group? To delete just one call, press Tab to open Call history.",
				&[&call_ids.len()],
			)
		} else {
			crate::i18n::tr_fmt(
				"Delete all {} calls with {}? To delete just one call, press Tab to open Call history.",
				&[&call_ids.len(), &target_name],
			)
		};
		let confirm = MessageDialog::builder(&parts.frame, &msg, crate::i18n::tr("Delete Calls"))
			.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconWarning)
			.build();
		confirm.set_yes_no_labels(crate::i18n::tr("Delete all"), crate::i18n::tr("Cancel"));
		if confirm.show_modal() != wxdragon::id::ID_YES {
			return;
		}
	}
	delete_call_ids_vec(state, parts, call_ids);
}

fn delete_call_by_id(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, call_id: &str) {
	delete_call_ids_vec(state, parts, vec![call_id.to_string()]);
}

fn delete_call_ids_vec(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, call_ids: Vec<String>) {
	let count = call_ids.len();
	if count == 0 {
		return;
	}
	let mut s = state.borrow_mut();
	let payload = serde_json::json!({ "action": "delete_call_logs", "data": { "call_ids": call_ids } });
	let _ = s.ws_tx.send(payload.to_string());
	s.call_logs.retain(|e| !call_ids.iter().any(|id| id == &e.id));
	for id in &call_ids {
		s.calls_selected_ids.remove(id);
	}
	if s.active_tab == 6 {
		crate::ui::message_display::apply_chat_filter(&mut s, parts);
	}
	crate::platform::tray::refresh_nav_unread_labels(&s, parts);
	update_select_bar_label(&s, parts);
	let msg = if count == 1 {
		crate::i18n::tr("Call deleted.").to_string()
	} else {
		crate::i18n::tr_fmt("{} calls deleted.", &[&count])
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
}

fn update_select_bar_label(s: &AppState, parts: &WindowParts) {
	let n = s.calls_selected_ids.len();
	let txt = match n {
		1 => crate::i18n::tr("1 selected").to_string(),
		_ => crate::i18n::tr_fmt("{} selected", &[&n]),
	};
	parts.conversations_parts.calls_select_count_label.set_label(&txt);
	parts.conversations_parts.calls_select_delete_btn.enable(n > 0);
	let all_visible_selected = !s.filtered_call_groups.is_empty()
		&& s.filtered_call_groups
			.iter()
			.flatten()
			.any(|id| !id.is_empty())
		&& s.filtered_call_groups
			.iter()
			.flatten()
			.filter(|id| !id.is_empty())
			.all(|id| s.calls_selected_ids.contains(id));
	parts.conversations_parts.calls_select_all_btn.set_label(crate::i18n::tr(if all_visible_selected {
		"Clear all"
	} else {
		"Select all"
	}));
}

pub(crate) fn toggle_group_by_contact(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let grouped = {
		let mut s = state.borrow_mut();
		s.calls_group_by_contact = !s.calls_group_by_contact;
		if s.active_tab == 6 {
			crate::ui::message_display::apply_chat_filter(&mut s, parts);
			refresh_calls_filter_controls(&s, parts);
		}
		crate::ui::window::refresh_menu_bar(&s, &parts.frame);
		s.calls_group_by_contact
	};
	let msg = if grouped {
		crate::i18n::tr("Calls grouped by contact (dialer view).")
	} else {
		crate::i18n::tr("Chronological call history view.")
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, msg);
}

pub(crate) fn select_all_calls(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if s.active_tab != 6 || !s.calls_select_mode {
		return;
	}
	let visible: Vec<String> = s
		.filtered_call_groups
		.iter()
		.flatten()
		.filter(|id| !id.is_empty())
		.cloned()
		.collect();
	if visible.is_empty() {
		return;
	}
	let all_selected = visible.iter().all(|id| s.calls_selected_ids.contains(id));
	if all_selected {
		for id in &visible {
			s.calls_selected_ids.remove(id);
		}
	} else {
		for id in visible {
			s.calls_selected_ids.insert(id);
		}
	}
	let total = s.calls_selected_ids.len();
	update_select_bar_label(&s, parts);
	crate::ui::message_display::apply_chat_filter(&mut s, parts);
	drop(s);
	let spoken = if all_selected {
		crate::i18n::tr("Selection cleared.").to_string()
	} else {
		crate::i18n::tr_fmt("All calls selected. {} total.", &[&total])
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
}

pub(crate) fn call_filter_menu_item_label(s: &AppState, filter: crate::CallFilter) -> String {
	let base = crate::i18n::tr(filter.menu_label());
	if filter == crate::CallFilter::All {
		return base.to_string();
	}
	let count = crate::ui::message_display::call_filter_count(s, filter);
	if count > 0 { format!("{base} ({count})") } else { base.to_string() }
}

pub(crate) fn refresh_calls_filter_controls(s: &AppState, parts: &WindowParts) {
	let cp = &parts.conversations_parts;
	let mut need_layout = false;
	let show_reset = s.active_tab == 6 && s.calls_filter != crate::CallFilter::All;
	if cp.calls_reset_filter_btn.is_shown() != show_reset {
		if !show_reset && cp.calls_reset_filter_btn.has_focus() {
			cp.conversations_list.set_focus();
		}
		cp.calls_reset_filter_btn.show(show_reset);
		need_layout = true;
	}
	let show_view = s.active_tab == 6 && s.calls_filter.shows_recent_calls();
	if cp.calls_view_btn.is_shown() != show_view {
		if !show_view && cp.calls_view_btn.has_focus() {
			cp.conversations_list.set_focus();
		}
		cp.calls_view_btn.show(show_view);
		need_layout = true;
	}
	if show_view {
		let lbl = crate::i18n::tr(if s.calls_group_by_contact { "Grouped" } else { "Timeline" });
		if cp.calls_view_btn.get_label() != lbl {
			cp.calls_view_btn.set_label(lbl);
			need_layout = true;
		}
		cp.calls_view_btn.set_name(crate::i18n::tr(if s.calls_group_by_contact {
			"View: Grouped by contact. Activate to switch to chronological order"
		} else {
			"View: Chronological order. Activate to group by contact"
		}));
		let tip_base = crate::i18n::tr(if s.calls_group_by_contact {
			"Grouped by contact (Dialer view) — click to show chronological call history"
		} else {
			"Chronological call history — click to group calls by contact"
		});
		let tip = match s.keymap.shortcut_text("group_calls") {
			Some(key) => format!("{tip_base} ({key})"),
			None => tip_base.to_string(),
		};
		cp.calls_view_btn.set_tooltip(&tip);
	}
	if s.active_tab == 6
		&& !cp.calls_filter_combo.has_focus()
		&& !crate::ui::window::combo_is_dropped(&cp.calls_filter_combo)
	{
		let desired: Vec<String> = crate::CallFilter::ALL
			.iter()
			.map(|&f| {
				let base = crate::i18n::tr(f.choice_label());
				if f == crate::CallFilter::All {
					base.to_string()
				} else {
					let count = crate::ui::message_display::call_filter_count(s, f);
					if count > 0 { format!("{base} ({count})") } else { base.to_string() }
				}
			})
			.collect();
		let same = cp.calls_filter_combo.get_count() as usize == desired.len()
			&& (0..desired.len())
				.all(|i| cp.calls_filter_combo.get_string(i as u32).as_deref() == Some(desired[i].as_str()));
		if !same {
			cp.calls_filter_combo.freeze();
			cp.calls_filter_combo.clear();
			for lbl in &desired {
				cp.calls_filter_combo.append(lbl);
			}
			cp.calls_filter_combo.set_selection(s.calls_filter.index() as u32);
			cp.calls_filter_combo.thaw();
			need_layout = true;
		}
	}
	if s.calls_select_mode && s.active_tab == 6 {
		update_select_bar_label(s, parts);
	}
	if need_layout {
		cp.panel.layout();
	}
}

pub(crate) fn set_calls_filter(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, filter: usize) {
	let filter = crate::CallFilter::from_index(filter);
	let mut s = state.borrow_mut();
	s.calls_filter = filter;
	let idx = filter.index() as u32;
	if parts.conversations_parts.calls_filter_combo.get_selection() != Some(idx) {
		parts.conversations_parts.calls_filter_combo.set_selection(idx);
	}
	if s.active_tab == 6 {
		crate::ui::message_display::apply_chat_filter(&mut s, parts);
		refresh_calls_filter_controls(&s, parts);
	}
	crate::ui::window::refresh_menu_bar(&s, &parts.frame);
	let rows = s.filtered_chats.iter().filter(|j| !j.is_empty()).count();
	let has_search = !s.search_query.trim().is_empty();
	drop(s);
	let name = crate::i18n::tr(filter.announced_name());
	let spoken = if has_search {
		match rows {
			0 => crate::i18n::tr_fmt("{}, no matching calls for your search.", &[&name]),
			1 => crate::i18n::tr_fmt("{}, 1 item matching search.", &[&name]),
			n => crate::i18n::tr_fmt("{}, {} items matching search.", &[&name, &n]),
		}
	} else {
		match rows {
			0 => crate::i18n::tr_fmt("{}, no matching calls.", &[&name]),
			1 => crate::i18n::tr_fmt("{}, 1 item.", &[&name]),
			n => crate::i18n::tr_fmt("{}, {} items.", &[&name, &n]),
		}
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
}

pub(crate) fn toggle_select_mode(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if s.active_tab != 6 {
		return;
	}
	s.calls_select_mode = !s.calls_select_mode;
	s.calls_selected_ids.clear();
	let on = s.calls_select_mode;
	parts.conversations_parts.calls_select_panel.show(on);
	update_select_bar_label(&s, parts);
	crate::ui::message_display::apply_chat_filter(&mut s, parts);
	parts.conversations_parts.panel.layout();
	drop(s);
	crate::platform::announce::announce(
		parts.conversations_parts.messages_announcer,
		crate::i18n::tr(if on {
			"Select calls mode on. Press Space on a call row to select or unselect it."
		} else {
			"Selection cancelled."
		}),
	);
}

pub(crate) fn toggle_row_selected(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let mut s = state.borrow_mut();
	if s.active_tab != 6 || !s.calls_select_mode {
		return;
	}
	let ids = call_ids_at(&s, idx);
	if ids.is_empty() {
		drop(s);
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("Only call history rows can be selected here."),
		);
		return;
	}
	let all_selected = ids.iter().all(|id| s.calls_selected_ids.contains(id));
	if all_selected {
		for id in &ids {
			s.calls_selected_ids.remove(id);
		}
	} else {
		for id in &ids {
			s.calls_selected_ids.insert(id.clone());
		}
	}
	let total = s.calls_selected_ids.len();
	update_select_bar_label(&s, parts);
	crate::ui::message_display::apply_chat_filter(&mut s, parts);
	drop(s);
	let spoken = if all_selected {
		crate::i18n::tr_fmt("Unselected. {} selected.", &[&total])
	} else {
		crate::i18n::tr_fmt("Selected. {} selected.", &[&total])
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
}

pub(crate) fn delete_selected_calls(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let selected: Vec<String> = state.borrow().calls_selected_ids.iter().cloned().collect();
	if selected.is_empty() {
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("Select one or more calls first."),
		);
		return;
	}
	if selected.len() > 1 {
		let msg = crate::i18n::tr_fmt("Delete {} selected calls from your call log?", &[&selected.len()]);
		let confirm = MessageDialog::builder(&parts.frame, &msg, crate::i18n::tr("Delete Selected Calls"))
			.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconWarning)
			.build();
		confirm.set_yes_no_labels(crate::i18n::tr("Delete"), crate::i18n::tr("Cancel"));
		if confirm.show_modal() != wxdragon::id::ID_YES {
			return;
		}
	}
	delete_call_ids_vec(state, parts, selected);
	if state.borrow().calls_select_mode {
		let mut s = state.borrow_mut();
		s.calls_select_mode = false;
		s.calls_selected_ids.clear();
		parts.conversations_parts.calls_select_panel.show(false);
		crate::ui::message_display::apply_chat_filter(&mut s, parts);
		parts.conversations_parts.panel.layout();
	}
}

pub(crate) fn show_calls_more_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let (select_on, has_calls, grouped_on, active_filter, filter_labels) = {
		let s = state.borrow();
		let labels: Vec<(crate::CallFilter, String)> =
			crate::CallFilter::ALL.iter().map(|&f| (f, call_filter_menu_item_label(&s, f))).collect();
		(s.calls_select_mode, !s.call_logs.is_empty(), s.calls_group_by_contact, s.calls_filter, labels)
	};
	const CREATE_LINK: i32 = 4520;
	const JOIN_LINK: i32 = 4521;
	const SCHEDULE: i32 = 4522;
	const SCHEDULED_LIST: i32 = 4523;
	const FAVORITES: i32 = 4524;
	const SELECT_CALLS: i32 = 4525;
	const CLEAR_LOG: i32 = 4526;
	const EXPORT_CSV: i32 = 4527;
	const GROUP_TOGGLE: i32 = 4528;
	const FILTER_BASE: i32 = 4550;

	let mut filter_builder = Menu::builder();
	for (f, label) in &filter_labels {
		filter_builder = filter_builder.append_radio_item(
			FILTER_BASE + f.index() as i32,
			label,
			crate::i18n::tr(f.search_label()),
		);
	}
	let filter_menu = filter_builder.build();
	filter_menu.check_item(FILTER_BASE + active_filter.index() as i32, true);
	let st_filter = state.clone();
	let pt_filter = parts.clone();
	filter_menu.on_selected(move |evt| {
		let offset = evt.get_id() - FILTER_BASE;
		if (0..crate::CallFilter::ALL.len() as i32).contains(&offset) {
			set_calls_filter(&st_filter, &pt_filter, offset as usize);
		}
	});

	let mut builder = Menu::builder()
		.append_item(CREATE_LINK, crate::i18n::tr("Create &call link..."), crate::i18n::tr("Make a shareable call link"))
		.append_item(JOIN_LINK, crate::i18n::tr("&Join call link..."), crate::i18n::tr("Join a call from a link"))
		.append_separator()
		.append_item(SCHEDULE, crate::i18n::tr("S&chedule call..."), crate::i18n::tr("Schedule a voice or video call in a chat"))
		.append_item(SCHEDULED_LIST, crate::i18n::tr("&Scheduled calls..."), crate::i18n::tr("See scheduled call invites"))
		.append_separator()
		.append_item(FAVORITES, crate::i18n::tr("Manage &favorites..."), crate::i18n::tr("Add, remove, or reorder favorite contacts"))
		.append_check_item(
			GROUP_TOGGLE,
			crate::i18n::tr("&Group calls by contact (Dialer view)"),
			crate::i18n::tr("Show each contact's latest call status once in Recent calls"),
		)
		.append_item(
			SELECT_CALLS,
			crate::i18n::tr(if select_on { "Cancel &selection" } else { "&Select calls" }),
			crate::i18n::tr("Select multiple call history rows to delete them together"),
		);
	if has_calls {
		builder = builder
			.append_separator()
			.append_item(
				EXPORT_CSV,
				crate::i18n::tr("&Export call log (CSV)..."),
				crate::i18n::tr("Save your call history as a spreadsheet CSV file"),
			)
			.append_item(
				CLEAR_LOG,
				crate::i18n::tr("C&lear call log..."),
				crate::i18n::tr("Permanently delete your whole call history"),
			);
	}
	let mut menu = builder.build();
	menu.insert_submenu(
		0,
		filter_menu,
		crate::i18n::tr("&Filter calls"),
		crate::i18n::tr("Choose which calls to show"),
	);
	menu.insert_separator(1);
	if let Some(item) = menu.find_item(GROUP_TOGGLE) {
		item.check(grouped_on);
	}
	let st = state.clone();
	let pt = parts.clone();
	menu.on_selected(move |evt| match evt.get_id() {
		CREATE_LINK => crate::ui_commands::call_extras::create_call_link(&st, &pt),
		JOIN_LINK => crate::ui_commands::call_extras::ask_call_link(&st, &pt),
		SCHEDULE => crate::ui::dialogs::calls_dialogs::show_schedule_call_dialog(&st, &pt),
		SCHEDULED_LIST => crate::ui::dialogs::calls_dialogs::show_scheduled_calls_dialog(&st, &pt),
		FAVORITES => crate::ui::dialogs::calls_dialogs::show_manage_favorites_dialog(&st, &pt),
		GROUP_TOGGLE => toggle_group_by_contact(&st, &pt),
		SELECT_CALLS => toggle_select_mode(&st, &pt),
		EXPORT_CSV => export_call_log_csv(&st, &pt),
		CLEAR_LOG => clear_call_log(&st, &pt),
		_ => {}
	});
	let pos = parts.conversations_parts.calls_more_btn.get_size();
	parts.conversations_parts.calls_more_btn.popup_menu(&mut menu, Some(Point::new(0, pos.height)));
	menu.destroy_menu();
}

pub(crate) fn parse_call_duration_secs(entry: &crate::CallLogEntry) -> i64 {
	if entry.duration > 0 {
		return entry.duration;
	}
	let text = entry.text.to_ascii_lowercase();
	let tokens: Vec<&str> = text.split(|c: char| !c.is_ascii_alphanumeric() && c != ':').filter(|s| !s.is_empty()).collect();
	let mut total = 0i64;
	let mut idx = 0;
	while idx < tokens.len() {
		if tokens[idx].contains(':') {
			let parts: Vec<i64> = tokens[idx].split(':').filter_map(|p| p.parse().ok()).collect();
			match parts.as_slice() {
				[m, s] => total += m * 60 + s,
				[h, m, s] => total += h * 3600 + m * 60 + s,
				_ => {}
			}
			idx += 1;
			continue;
		}
		if let Ok(n) = tokens[idx].parse::<i64>()
			&& let Some(unit) = tokens.get(idx + 1).copied()
		{
			if unit.starts_with("hour") || unit == "hr" || unit == "hrs" || unit == "h" {
				total += n * 3600;
				idx += 2;
				continue;
			}
			if unit.starts_with("min") || unit == "m" {
				total += n * 60;
				idx += 2;
				continue;
			}
			if unit.starts_with("sec") || unit == "s" {
				total += n;
				idx += 2;
				continue;
			}
		}
		idx += 1;
	}
	total
}

pub(crate) fn format_talk_time(total_secs: i64) -> String {
	if total_secs <= 0 {
		return String::new();
	}
	let h = total_secs / 3600;
	let m = (total_secs % 3600) / 60;
	let s = total_secs % 60;
	if h > 0 {
		format!("{h}h {m}m")
	} else if m > 0 {
		format!("{m}m {s}s")
	} else {
		format!("{s}s")
	}
}

pub(crate) fn peer_call_stats_summary(peer_logs: &[&crate::CallLogEntry]) -> String {
	if peer_logs.is_empty() {
		return String::new();
	}
	let total = peer_logs.len();
	let missed = peer_logs
		.iter()
		.filter(|e| !e.from_me && (e.result == "missed" || e.text.starts_with("Missed ")))
		.count();
	let talk_secs: i64 = peer_logs.iter().map(|e| parse_call_duration_secs(e)).sum();
	let talk = format_talk_time(talk_secs);
	let calls_part = if total == 1 {
		crate::i18n::tr("1 call").to_string()
	} else {
		crate::i18n::tr_fmt("{} calls", &[&total])
	};
	let mut pieces = vec![calls_part];
	if missed > 0 {
		pieces.push(crate::i18n::tr_fmt("{} missed", &[&missed]));
	}
	if !talk.is_empty() {
		pieces.push(crate::i18n::tr_fmt("{} talk time", &[&talk]));
	}
	pieces.join(" · ")
}

fn csv_escape(field: &str) -> String {
	if field.contains([',', '"', '\n', '\r']) {
		format!("\"{}\"", field.replace('"', "\"\""))
	} else {
		field.to_string()
	}
}

pub(crate) fn export_call_log_csv(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let entries = {
		let s = state.borrow();
		if s.call_logs.is_empty() {
			crate::platform::announce::announce(
				parts.conversations_parts.messages_announcer,
				crate::i18n::tr("Your call log is empty."),
			);
			return;
		}
		s.call_logs.clone()
	};
	let dialog = FileDialog::builder(&parts.frame)
		.with_message(crate::i18n::tr("Export call log as CSV"))
		.with_default_file("whatsnap-call-log.csv")
		.with_wildcard(crate::i18n::tr("CSV spreadsheet (*.csv)|*.csv|All files (*.*)|*.*"))
		.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
		.build();
	let path = if dialog.show_modal() == wxdragon::id::ID_OK { dialog.get_path() } else { None };
	dialog.destroy();
	let Some(dest) = path else { return };

	let mut out = String::from("\u{FEFF}Timestamp,Date & Time,Contact,JID,Direction,Type,Details,Call Link,Participants\r\n");
	let count = entries.len();
	let s = state.borrow();
	for entry in &entries {
		let name = resolve_peer_name_and_subtitle(&s, &entry.jid).0;
		let when = if entry.timestamp > 0 {
			whatsnap::LocalTime::from_unix(entry.timestamp).map(whatsnap::day_and_time).unwrap_or_default()
		} else {
			String::new()
		};
		let direction = if entry.from_me { "Outgoing" } else { "Incoming" };
		let kind = if entry.is_video { "Video" } else { "Voice" };
		let details = crate::calls::call_rows::translate_call_text(&entry.text);
		let link = if entry.call_link.is_empty() {
			String::new()
		} else {
			let lkind = if entry.is_video { "video" } else { "voice" };
			format!("https://call.whatsapp.com/{lkind}/{}", entry.call_link)
		};
		let participants = entry
			.participants
			.iter()
			.map(|p| {
				let pn = if p.name.is_empty() { resolve_peer_name_and_subtitle(&s, &p.jid).0 } else { p.name.clone() };
				if p.connected { format!("{pn} (Joined)") } else { format!("{pn} (Didn't join)") }
			})
			.collect::<Vec<_>>()
			.join("; ");
		let row = [
			entry.timestamp.to_string(),
			when,
			name,
			entry.jid.clone(),
			direction.to_string(),
			kind.to_string(),
			details,
			link,
			participants,
		]
		.iter()
		.map(|v| csv_escape(v))
		.collect::<Vec<_>>()
		.join(",");
		out.push_str(&row);
		out.push_str("\r\n");
	}
	drop(s);

	if let Err(err) = std::fs::write(&dest, out.as_bytes()) {
		let msg = crate::i18n::tr_fmt("Could not save call log CSV: {}", &[&err.to_string()]);
		MessageDialog::builder(&parts.frame, &msg, crate::i18n::tr("Export Call Log"))
			.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
			.build()
			.show_modal();
		return;
	}
	crate::platform::announce::announce(
		parts.conversations_parts.messages_announcer,
		&crate::i18n::tr_fmt("Exported {} call entries to CSV.", &[&count]),
	);
}

fn resolve_peer_name_and_subtitle(s: &AppState, jid: &str) -> (String, String) {
	let name = s
		.contacts
		.get(jid)
		.filter(|n| !n.is_empty())
		.cloned()
		.or_else(|| {
			s.call_logs
				.iter()
				.find(|e| e.jid == jid && !e.peer_name.is_empty())
				.map(|e| e.peer_name.clone())
		})
		.unwrap_or_else(|| {
			let raw_user = jid.split('@').next().unwrap_or(jid);
			let digits = raw_user.split(':').next().unwrap_or(raw_user);
			if digits.chars().all(|c| c.is_ascii_digit()) && !digits.is_empty() {
				whatsnap::phone::format_international(digits).unwrap_or_else(|| format!("+{digits}"))
			} else {
				jid.to_string()
			}
		});
	let phone = s
		.call_contacts
		.iter()
		.chain(s.call_frequent.iter())
		.find(|t| t.jid == jid && !t.phone.is_empty())
		.map(|t| {
			if t.phone.bytes().all(|b| b.is_ascii_digit()) {
				crate::ui::contact_picker::format_phone_digits(&t.phone)
			} else {
				t.phone.clone()
			}
		})
		.or_else(|| {
			let raw = jid.strip_suffix("@s.whatsapp.net")?.split(':').next()?;
			(!raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit()))
				.then(|| whatsnap::phone::format_international(raw).unwrap_or_else(|| format!("+{raw}")))
		})
		.unwrap_or_default();
	(name, phone)
}

fn format_detail_entry(entry: &crate::CallLogEntry) -> String {
	let desc = crate::calls::call_rows::translate_call_text(&entry.text);
	let time_str = if entry.timestamp > 0 {
		whatsnap::LocalTime::from_unix(entry.timestamp)
			.map(whatsnap::day_and_time)
			.unwrap_or_else(|| crate::ui::message_display::format_call_log_time(entry.timestamp))
	} else {
		String::new()
	};
	if time_str.is_empty() { desc } else { format!("{desc} — {time_str}") }
}

fn sync_details_list(list: &ListBox, items: &[String]) {
	let same = list.get_count() as usize == items.len()
		&& (0..items.len()).all(|i| list.get_string(i as u32).as_deref() == Some(items[i].as_str()));
	if !same {
		let refs: Vec<&str> = items.iter().map(String::as_str).collect();
		list.set_items(&refs);
	}
}

pub(crate) fn refresh_calls_details_pane(s: &mut AppState, parts: &WindowParts) {
	let cp = &parts.conversations_parts;
	if s.active_tab == 6 {
		let base_heading = crate::i18n::tr(s.calls_filter.heading());
		let list_heading = if s.calls_filter != crate::CallFilter::All {
			let count = s.filtered_chats.iter().filter(|j| !j.is_empty()).count();
			format!("{base_heading} ({count})")
		} else {
			base_heading.to_string()
		};
		if cp.conversations_label.get_label() != list_heading {
			cp.conversations_label.set_label(&list_heading);
			cp.panel.layout();
		}
		let list_name = crate::ui::message_display::active_list_accessible_name(s);
		cp.conversations_list.set_name(&list_name);
	}
	if s.calls_select_mode && s.active_tab == 6 {
		s.calls_detail_ids.clear();
		s.calls_detail_actions.clear();
		s.calls_detail_target = None;
		crate::ui::conversations::set_calls_header_jid(&cp.calls_header_panel, "");
		let n = s.calls_selected_ids.len();
		cp.calls_title_label.set_label(&crate::i18n::tr_fmt("Select calls ({} selected)", &[&n]));
		cp.calls_subtitle_label.set_label(crate::i18n::tr(
			"Press Space on a call row to select or unselect it, Delete to remove selected calls, or Escape to cancel.",
		));
		cp.calls_call_btn.show(false);
		cp.calls_video_btn.show(false);
		cp.calls_msg_btn.show(false);
		cp.calls_fav_btn.show(false);
		cp.calls_details_label.show(false);
		cp.calls_details_list.show(false);
		cp.calls_btn_panel.layout();
		return;
	}

	let sel_jid = if s.active_tab == 6 {
		cp.conversations_list
			.get_selection()
			.and_then(|idx| s.filtered_chats.get(idx as usize))
			.filter(|j| !j.is_empty())
			.cloned()
	} else {
		None
	};

	let Some(row_jid) = sel_jid else {
		s.calls_detail_ids.clear();
		s.calls_detail_actions.clear();
		s.calls_detail_target = None;
		crate::ui::conversations::set_calls_header_jid(&cp.calls_header_panel, "");
		cp.calls_title_label.set_label(crate::i18n::tr("Calls overview"));
		let total_calls = s.call_logs.len();
		let missed_calls = s
			.call_logs
			.iter()
			.filter(|e| !e.from_me && (e.result == "missed" || e.text.starts_with("Missed ")))
			.count();
		let fav_count = s.favorite_jids.len();
		let sched_count = s.scheduled_calls.len();
		let summary = if total_calls == 0 && fav_count == 0 && sched_count == 0 {
			crate::i18n::tr("No calls yet. Start one on the left or pick an action below.").to_string()
		} else {
			let mut parts_txt = vec![
				crate::i18n::tr_fmt("{} missed", &[&missed_calls]),
				crate::i18n::tr_fmt("{} calls", &[&total_calls]),
				crate::i18n::tr_fmt("{} favorites", &[&fav_count]),
			];
			if sched_count > 0 {
				parts_txt.push(crate::i18n::tr_fmt("{} scheduled", &[&sched_count]));
			}
			parts_txt.join(" · ")
		};
		cp.calls_subtitle_label.set_label(&summary);
		cp.calls_call_btn.set_label(crate::i18n::tr("Create call link"));
		cp.calls_call_btn.set_tooltip(crate::i18n::tr("Create a shareable call link"));
		cp.calls_call_btn.show(true);
		cp.calls_video_btn.set_label(crate::i18n::tr("Join call link"));
		cp.calls_video_btn.set_tooltip(crate::i18n::tr("Join an existing call from a link"));
		cp.calls_video_btn.show(true);
		cp.calls_msg_btn.set_label(crate::i18n::tr("Schedule call"));
		cp.calls_msg_btn.set_tooltip(crate::i18n::tr("Schedule a voice or video call in a chat"));
		cp.calls_msg_btn.show(true);
		let sched_lbl = if sched_count > 0 {
			crate::i18n::tr_fmt("Scheduled calls ({})", &[&sched_count])
		} else {
			crate::i18n::tr("Scheduled calls").to_string()
		};
		cp.calls_fav_btn.set_label(&sched_lbl);
		cp.calls_fav_btn.set_tooltip(crate::i18n::tr("View and manage scheduled calls"));
		cp.calls_fav_btn.show(true);
		cp.calls_details_label.show(false);
		cp.calls_details_list.show(false);
		cp.calls_btn_panel.layout();
		return;
	};

	if let Some(sched_id) = row_jid.strip_prefix(SCHED_ROW_PREFIX) {
		if let Some(it) = s.scheduled_calls.iter().find(|it| it.id == sched_id).cloned() {
			let title = if it.title.is_empty() {
				crate::i18n::tr("Scheduled call").to_string()
			} else {
				it.title.clone()
			};
			let peer_name = if !it.chat_name.is_empty() {
				it.chat_name.clone()
			} else {
				resolve_peer_name_and_subtitle(s, &it.jid).0
			};
			let rel = crate::ui::dialogs::calls_dialogs::format_schedule_countdown(it.timestamp);
			let when_part = match (it.when.is_empty(), rel.is_empty()) {
				(false, false) => format!("{} ({})", it.when, rel),
				(false, true) => it.when.clone(),
				(true, false) => rel,
				(true, true) => String::new(),
			};
			s.calls_detail_target = (!it.jid.is_empty()).then(|| it.jid.clone());
			crate::ui::conversations::set_calls_header_jid(&cp.calls_header_panel, &it.jid);
			cp.calls_title_label.set_label(&title);
			let sub = if when_part.is_empty() {
				peer_name.clone()
			} else {
				format!("{peer_name} · {when_part}")
			};
			cp.calls_subtitle_label.set_label(&sub);
			let voice_lbl = crate::i18n::tr_fmt("Call {}", &[&peer_name]);
			cp.calls_call_btn.set_label(&voice_lbl);
			cp.calls_call_btn.set_tooltip(&voice_lbl);
			cp.calls_call_btn.show(!it.jid.is_empty());
			let video_lbl = crate::i18n::tr_fmt("Video call {}", &[&peer_name]);
			cp.calls_video_btn.set_label(&video_lbl);
			cp.calls_video_btn.set_tooltip(&video_lbl);
			cp.calls_video_btn.show(!it.jid.is_empty());
			let msg_lbl = crate::i18n::tr_fmt("Message {}", &[&peer_name]);
			cp.calls_msg_btn.set_label(&msg_lbl);
			cp.calls_msg_btn.set_tooltip(&msg_lbl);
			cp.calls_msg_btn.show(!it.jid.is_empty());
			let is_fav = !it.jid.is_empty() && s.favorite_jids.contains(&it.jid);
			let fav_lbl = if is_fav {
				crate::i18n::tr_fmt("Remove {} from favorites", &[&peer_name])
			} else {
				crate::i18n::tr_fmt("Add {} to favorites", &[&peer_name])
			};
			cp.calls_fav_btn.set_label(&fav_lbl);
			cp.calls_fav_btn.set_tooltip(&fav_lbl);
			cp.calls_fav_btn.show(!it.jid.is_empty());

			let mut rows = Vec::new();
			let mut ids = Vec::new();
			let mut actions = Vec::new();
			rows.push(crate::i18n::tr_fmt("Title: {} — press Enter or Ctrl+C to copy", &[&title]));
			ids.push(String::new());
			actions.push(crate::CallDetailAction::CopyText {
				value: title.clone(),
				spoken: crate::i18n::tr("Title copied.").to_string(),
			});
			rows.push(crate::i18n::tr_fmt("With: {} — press Enter or Ctrl+C to copy", &[&peer_name]));
			ids.push(String::new());
			actions.push(crate::CallDetailAction::CopyText {
				value: peer_name.clone(),
				spoken: crate::i18n::tr("Contact name copied.").to_string(),
			});
			if !when_part.is_empty() {
				rows.push(crate::i18n::tr_fmt("Scheduled: {} — press Enter or Ctrl+C to copy", &[&when_part]));
				ids.push(String::new());
				actions.push(crate::CallDetailAction::CopyText {
					value: when_part.clone(),
					spoken: crate::i18n::tr("Scheduled time copied.").to_string(),
				});
			}
			if !it.jid.is_empty() {
				rows.push(crate::i18n::tr_fmt("Voice call {} now — press Enter", &[&peer_name]));
				ids.push(String::new());
				actions.push(crate::CallDetailAction::CallLog {
					id: String::new(),
					jid: it.jid.clone(),
					is_video: false,
				});
				rows.push(crate::i18n::tr_fmt("Video call {} now — press Enter", &[&peer_name]));
				ids.push(String::new());
				actions.push(crate::CallDetailAction::CallLog {
					id: String::new(),
					jid: it.jid.clone(),
					is_video: true,
				});
			}
			rows.push(crate::i18n::tr("Cancel scheduled call — press Enter or Delete").to_string());
			ids.push(String::new());
			actions.push(crate::CallDetailAction::CancelScheduled {
				id: it.id,
				jid: it.jid,
				title: title.clone(),
				chat_name: peer_name,
			});
			s.calls_detail_ids = ids;
			s.calls_detail_actions = actions;
			let details_title = crate::i18n::tr("Scheduled call details");
			cp.calls_details_label.set_label(details_title);
			cp.calls_details_label.show(true);
			cp.calls_details_list.set_name(details_title);
			sync_details_list(&cp.calls_details_list, &rows);
			cp.calls_details_list.show(true);
			cp.calls_btn_panel.layout();
			return;
		}
	}

	if let Some(call_id) = row_jid.strip_prefix(JOIN_ROW_PREFIX) {
		let join_info = s.joinable_calls.iter().find(|c| c.call_id == call_id).cloned();
		let log_entry = s.call_logs.iter().find(|e| e.id == call_id).cloned();
		let target_jid = join_info
			.as_ref()
			.map(|c| c.group_jid.clone())
			.filter(|j| !j.is_empty())
			.or_else(|| log_entry.as_ref().map(|e| e.jid.clone()))
			.unwrap_or_default();
		let is_active = s.active_call_id.as_deref() == Some(call_id);
		let name = if !target_jid.is_empty() {
			resolve_peer_name_and_subtitle(s, &target_jid).0
		} else if let Some(ref c) = join_info
			&& !c.creator_name.is_empty()
		{
			c.creator_name.clone()
		} else if is_active && !s.call_peer_name.is_empty() {
			s.call_peer_name.clone()
		} else {
			crate::i18n::tr("Group call").to_string()
		};

		let subtitle = if is_active {
			crate::i18n::tr("Call in progress").to_string()
		} else if let Some(ref c) = join_info {
			match c.connected {
				0 => crate::i18n::tr("Ongoing call — press Join to enter").to_string(),
				1 => crate::i18n::tr("Ongoing call · 1 participant connected").to_string(),
				n => crate::i18n::tr_fmt("Ongoing call · {} participants connected", &[&n]),
			}
		} else {
			crate::i18n::tr("Ongoing call").to_string()
		};

		let can_msg = !target_jid.is_empty();
		s.calls_detail_target = can_msg.then(|| target_jid.clone());
		crate::ui::conversations::set_calls_header_jid(&cp.calls_header_panel, &target_jid);
		cp.calls_title_label.set_label(&name);
		cp.calls_subtitle_label.set_label(&subtitle);
		let join_lbl = crate::i18n::tr_fmt("Join {}", &[&name]);
		cp.calls_call_btn.set_label(&join_lbl);
		cp.calls_call_btn.set_tooltip(&join_lbl);
		cp.calls_call_btn.show(true);
		cp.calls_video_btn.show(false);
		if can_msg {
			let msg_lbl = crate::i18n::tr_fmt("Message {}", &[&name]);
			cp.calls_msg_btn.set_label(&msg_lbl);
			cp.calls_msg_btn.set_tooltip(&msg_lbl);
			cp.calls_msg_btn.show(true);
			let is_fav = s.favorite_jids.contains(&target_jid);
			let fav_lbl = if is_fav {
				crate::i18n::tr_fmt("Remove {} from favorites", &[&name])
			} else {
				crate::i18n::tr_fmt("Add {} to favorites", &[&name])
			};
			cp.calls_fav_btn.set_label(&fav_lbl);
			cp.calls_fav_btn.set_tooltip(&fav_lbl);
			cp.calls_fav_btn.show(true);
		} else {
			cp.calls_msg_btn.show(false);
			cp.calls_fav_btn.show(false);
		}

		let mut rows = Vec::new();
		let mut ids = Vec::new();
		let mut actions = Vec::new();
		let is_video = join_info.as_ref().map(|c| c.video).unwrap_or(is_active && s.call_video.video_call);
		rows.push(
			crate::i18n::tr(if is_video { "Group video call — Ongoing" } else { "Group voice call — Ongoing" })
				.to_string(),
		);
		ids.push(String::new());
		actions.push(crate::CallDetailAction::JoinCall { call_id: call_id.to_string() });
		if let Some(ref c) = join_info
			&& !c.creator_name.is_empty()
		{
			rows.push(crate::i18n::tr_fmt("Started by {}", &[&c.creator_name]));
			ids.push(String::new());
			actions.push(crate::CallDetailAction::JoinCall { call_id: call_id.to_string() });
		}
		if !target_jid.is_empty() {
			for entry in s.call_logs.iter().filter(|e| e.jid == target_jid) {
				rows.push(format_detail_entry(entry));
				ids.push(entry.id.clone());
				actions.push(crate::CallDetailAction::CallLog {
					id: entry.id.clone(),
					jid: entry.jid.clone(),
					is_video: entry.is_video,
				});
			}
		}
		s.calls_detail_ids = ids;
		s.calls_detail_actions = actions;
		cp.calls_details_label.set_label(crate::i18n::tr("Ongoing call info"));
		cp.calls_details_label.show(true);
		cp.calls_details_list.set_name(crate::i18n::tr("Ongoing call info"));
		sync_details_list(&cp.calls_details_list, &rows);
		cp.calls_details_list.show(true);
		cp.calls_btn_panel.layout();
		return;
	}

	s.calls_detail_target = Some(row_jid.clone());
	crate::ui::conversations::set_calls_header_jid(&cp.calls_header_panel, &row_jid);
	let (peer_name, phone) = resolve_peer_name_and_subtitle(s, &row_jid);
	let peer_logs: Vec<&crate::CallLogEntry> = s.call_logs.iter().filter(|e| e.jid == row_jid).collect();
	let stats = peer_call_stats_summary(&peer_logs);
	let subtitle = if let Some(latest) = peer_logs.first() {
		let last = format_detail_entry(latest);
		if stats.is_empty() { last } else { format!("{stats} · {last}") }
	} else if !phone.is_empty() && phone != peer_name {
		phone.clone()
	} else if row_jid.ends_with("@g.us") {
		crate::i18n::tr("Group").to_string()
	} else {
		String::new()
	};

	cp.calls_title_label.set_label(&peer_name);
	cp.calls_subtitle_label.set_label(&subtitle);
	let latest_is_missed = peer_logs
		.first()
		.is_some_and(|e| !e.from_me && (e.result == "missed" || e.text.starts_with("Missed ")));
	let primary_call_lbl = if latest_is_missed {
		crate::i18n::tr_fmt("Call back {}", &[&peer_name])
	} else {
		crate::i18n::tr_fmt("Call {}", &[&peer_name])
	};
	cp.calls_call_btn.set_label(&primary_call_lbl);
	cp.calls_call_btn.set_tooltip(&primary_call_lbl);
	cp.calls_call_btn.show(true);
	let video_lbl = crate::i18n::tr_fmt("Video call {}", &[&peer_name]);
	cp.calls_video_btn.set_label(&video_lbl);
	cp.calls_video_btn.set_tooltip(&video_lbl);
	cp.calls_video_btn.show(true);
	let msg_lbl = crate::i18n::tr_fmt("Message {}", &[&peer_name]);
	cp.calls_msg_btn.set_label(&msg_lbl);
	cp.calls_msg_btn.set_tooltip(&msg_lbl);
	cp.calls_msg_btn.show(true);
	let is_fav = s.favorite_jids.contains(&row_jid);
	let fav_lbl = if is_fav {
		crate::i18n::tr_fmt("Remove {} from favorites", &[&peer_name])
	} else {
		crate::i18n::tr_fmt("Add {} to favorites", &[&peer_name])
	};
	cp.calls_fav_btn.set_label(&fav_lbl);
	cp.calls_fav_btn.set_tooltip(&fav_lbl);
	cp.calls_fav_btn.show(true);

	let mut rows = Vec::with_capacity(peer_logs.len().max(1));
	let mut ids = Vec::with_capacity(peer_logs.len().max(1));
	let mut actions = Vec::with_capacity(peer_logs.len().max(1));
	if peer_logs.is_empty() {
		rows.push(crate::i18n::tr_fmt("No recent calls with {}.", &[&peer_name]));
		ids.push(String::new());
		actions.push(crate::CallDetailAction::None);
	} else {
		for entry in &peer_logs {
			rows.push(format_detail_entry(entry));
			ids.push(entry.id.clone());
			actions.push(crate::CallDetailAction::CallLog {
				id: entry.id.clone(),
				jid: entry.jid.clone(),
				is_video: entry.is_video,
			});
		}
		let sel_call_id = cp
			.conversations_list
			.get_selection()
			.and_then(|idx| s.filtered_call_ids.get(idx as usize))
			.filter(|id| !id.is_empty())
			.cloned();
		let focus_entry = sel_call_id
			.as_ref()
			.and_then(|id| peer_logs.iter().find(|e| &e.id == id).copied())
			.or_else(|| peer_logs.first().copied());
		if let Some(entry) = focus_entry {
			if !entry.call_link.is_empty() {
				let link_kind = if entry.is_video { "video" } else { "voice" };
				let url = format!("https://call.whatsapp.com/{}/{}", link_kind, entry.call_link);
				rows.push(crate::i18n::tr_fmt("Call link: {}", &[&url]));
				ids.push(String::new());
				actions.push(crate::CallDetailAction::CallLink { url, is_video: entry.is_video });
			}
			if !entry.participants.is_empty() {
				let joined: Vec<&crate::CallLogParticipant> =
					entry.participants.iter().filter(|p| p.connected).collect();
				let missed_p: Vec<&crate::CallLogParticipant> =
					entry.participants.iter().filter(|p| !p.connected).collect();
				if !joined.is_empty() {
					rows.push(crate::i18n::tr_fmt("Joined ({})", &[&joined.len()]));
					ids.push(String::new());
					actions.push(crate::CallDetailAction::None);
					for p in joined {
						let pname = if p.name.is_empty() {
							resolve_peer_name_and_subtitle(s, &p.jid).0
						} else {
							p.name.clone()
						};
						rows.push(crate::i18n::tr_fmt("{} — Joined", &[&pname]));
						ids.push(String::new());
						actions.push(crate::CallDetailAction::Participant { jid: p.jid.clone(), name: pname });
					}
				}
				if !missed_p.is_empty() {
					rows.push(crate::i18n::tr_fmt("Didn't join ({})", &[&missed_p.len()]));
					ids.push(String::new());
					actions.push(crate::CallDetailAction::None);
					for p in missed_p {
						let pname = if p.name.is_empty() {
							resolve_peer_name_and_subtitle(s, &p.jid).0
						} else {
							p.name.clone()
						};
						rows.push(crate::i18n::tr_fmt("{} — Didn't join", &[&pname]));
						ids.push(String::new());
						actions.push(crate::CallDetailAction::Participant { jid: p.jid.clone(), name: pname });
					}
				}
			}
		}
	}
	let is_saved = s.call_contacts.iter().any(|c| c.jid == row_jid && !c.name.is_empty() && c.name != c.phone);
	if !phone.is_empty() {
		rows.push(crate::i18n::tr_fmt("Phone: {} — press Enter or Ctrl+C to copy", &[&phone]));
		ids.push(String::new());
		actions.push(crate::CallDetailAction::CopyText {
			spoken: crate::i18n::tr_fmt("Phone number {} copied.", &[&phone]),
			value: phone.clone(),
		});
		if !is_saved && !row_jid.ends_with("@g.us") {
			rows.push(crate::i18n::tr_fmt("Add {} to contacts — press Enter to save", &[&phone]));
			ids.push(String::new());
			let suggested_name = if peer_name != phone && !peer_name.starts_with('+') {
				peer_name.clone()
			} else {
				String::new()
			};
			actions.push(crate::CallDetailAction::SaveContact { name: suggested_name, phone });
		}
	}
	rows.push(crate::i18n::tr_fmt("Schedule a call with {} — press Enter", &[&peer_name]));
	ids.push(String::new());
	actions.push(crate::CallDetailAction::ScheduleWith { jid: row_jid });
	s.calls_detail_ids = ids;
	s.calls_detail_actions = actions;
	let sel_call_id = cp
		.conversations_list
		.get_selection()
		.and_then(|idx| s.filtered_call_ids.get(idx as usize))
		.filter(|id| !id.is_empty())
		.cloned();
	let details_title = if peer_logs.is_empty() {
		crate::i18n::tr_fmt("Call details for {}", &[&peer_name])
	} else {
		crate::i18n::tr_fmt("Call history with {} ({})", &[&peer_name, &peer_logs.len()])
	};
	cp.calls_details_label.set_label(&details_title);
	cp.calls_details_label.show(true);
	cp.calls_details_list.set_name(&details_title);
	sync_details_list(&cp.calls_details_list, &rows);
	if !cp.calls_details_list.has_focus()
		&& let Some(ref cid) = sel_call_id
		&& let Some(pos) = s.calls_detail_ids.iter().position(|id| id == cid)
	{
		cp.calls_details_list.set_selection(pos as u32, true);
	}
	cp.calls_details_list.show(true);
	cp.calls_btn_panel.layout();
}

pub(crate) fn cancel_scheduled_call_confirm(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	id: String,
	jid: String,
	title: String,
	chat_name: String,
) {
	let prompt = crate::i18n::tr_fmt("Cancel scheduled call \"{}\" with {}?", &[&title, &chat_name]);
	let confirm = MessageDialog::builder(&parts.frame, &prompt, crate::i18n::tr("Cancel Scheduled Call"))
		.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconWarning)
		.build();
	confirm.set_yes_no_labels(crate::i18n::tr("Cancel call"), crate::i18n::tr("Keep"));
	if confirm.show_modal() != wxdragon::id::ID_YES {
		return;
	}
	let payload = serde_json::json!({
		"action": "cancel_scheduled_call",
		"data": { "id": id, "jid": jid }
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	crate::platform::announce::announce(
		parts.conversations_parts.messages_announcer,
		crate::i18n::tr("Cancelling scheduled call..."),
	);
}

pub(crate) fn open_chat_from_calls(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: &str) {
	if jid.is_empty() {
		return;
	}
	let chats_pos = {
		let s = state.borrow();
		s.settings.tab_order().iter().position(|&t| t == 0).unwrap_or(0)
	};
	parts.nav_list.set_selection(chats_pos as u32, true);
	crate::ui_commands::chat_list::nav_selected(state, parts, 0);
	crate::ui::chat_ui::open_chat_for_jid(jid, state, parts);
}

pub(crate) fn calls_message_selected(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let target = {
		let s = state.borrow();
		s.calls_detail_target.clone().or_else(|| {
			s.selected_chat.as_ref().filter(|j| !j.starts_with(JOIN_ROW_PREFIX)).cloned()
		})
	};
	if let Some(jid) = target {
		open_chat_from_calls(state, parts, &jid);
	}
}

pub(crate) fn calls_toggle_favorite(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let Some((jid, next_fav)) = ({
		let s = state.borrow();
		s.calls_detail_target.as_ref().map(|jid| (jid.clone(), !s.favorite_jids.contains(jid)))
	}) else {
		return;
	};
	crate::ui_commands::chat_lists::set_favorite(state, parts, jid, next_fav);
}

pub(crate) fn calls_detail_activated(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let action = state.borrow().calls_detail_actions.get(idx).cloned();
	match action {
		Some(crate::CallDetailAction::JoinCall { call_id }) => join_group_call(state, parts, Some(call_id)),
		Some(crate::CallDetailAction::CallLog { jid, is_video, .. }) if !jid.is_empty() => {
			call_contact(state, parts, jid, is_video)
		}
		Some(crate::CallDetailAction::Participant { jid, name }) if !jid.is_empty() => {
			show_participant_detail_menu(state, parts, jid, name);
		}
		Some(crate::CallDetailAction::CallLink { url, is_video }) => {
			if let Some(whatsnap::WhatsAppLink::Call { token, .. }) = whatsnap::parse_whatsapp_link(&url) {
				let copied = crate::copy_text(&url);
				crate::platform::announce::announce(
					parts.conversations_parts.messages_announcer,
					crate::i18n::tr(if copied { "Call link copied." } else { "Couldn't copy link." }),
				);
				let confirm = MessageDialog::builder(
					&parts.frame,
					crate::i18n::tr("Join this call link now? (The link was copied to your clipboard.)"),
					crate::i18n::tr("Call Link"),
				)
				.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
				.build();
				confirm.set_yes_no_labels(crate::i18n::tr("Join call"), crate::i18n::tr("Close"));
				if confirm.show_modal() == wxdragon::id::ID_YES {
					crate::ui_commands::call_extras::join_call_link(state, parts, token, is_video);
				}
			}
		}
		Some(crate::CallDetailAction::CopyText { value, spoken }) => {
			if crate::copy_text(&value) {
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
			}
		}
		Some(crate::CallDetailAction::SaveContact { name, phone }) => {
			crate::ui_commands::contacts_groups::open_contact_form(
				parts,
				crate::i18n::tr("Add Contact"),
				crate::i18n::tr("Save"),
				&name,
				"",
				&phone,
				true,
			);
		}
		Some(crate::CallDetailAction::ScheduleWith { jid }) => {
			state.borrow_mut().calls_detail_target = Some(jid);
			crate::ui::dialogs::calls_dialogs::show_schedule_call_dialog(state, parts);
		}
		Some(crate::CallDetailAction::CancelScheduled { id, jid, title, chat_name }) => {
			cancel_scheduled_call_confirm(state, parts, id, jid, title, chat_name);
		}
		_ => {}
	}
}

pub(crate) fn show_details_context_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let (action, call_id) = {
		let s = state.borrow();
		(
			s.calls_detail_actions.get(idx).cloned(),
			s.calls_detail_ids.get(idx).filter(|id| !id.is_empty()).cloned(),
		)
	};
	let Some(action) = action else { return };
	if matches!(action, crate::CallDetailAction::None) && call_id.is_none() {
		return;
	}
	const D_ACTIVATE: i32 = 4540;
	const D_COPY: i32 = 4541;
	const D_DELETE: i32 = 4542;
	let primary_label = match &action {
		crate::CallDetailAction::CallLog { is_video: true, .. } => crate::i18n::tr("&Video call again"),
		crate::CallDetailAction::CallLog { is_video: false, .. } => crate::i18n::tr("&Voice call again"),
		crate::CallDetailAction::JoinCall { .. } => crate::i18n::tr("&Join ongoing call"),
		crate::CallDetailAction::Participant { .. } => crate::i18n::tr("&Participant actions..."),
		crate::CallDetailAction::CallLink { .. } => crate::i18n::tr("&Copy and join call link"),
		crate::CallDetailAction::CopyText { .. } => crate::i18n::tr("&Copy to clipboard"),
		crate::CallDetailAction::SaveContact { .. } => crate::i18n::tr("&Add to contacts..."),
		crate::CallDetailAction::ScheduleWith { .. } => crate::i18n::tr("S&chedule call..."),
		crate::CallDetailAction::CancelScheduled { .. } => crate::i18n::tr("C&ancel scheduled call..."),
		crate::CallDetailAction::None => "",
	};
	let mut builder = Menu::builder();
	if !primary_label.is_empty() {
		builder = builder.append_item(D_ACTIVATE, primary_label, crate::i18n::tr("Run this action"));
	}
	builder = builder.append_item(D_COPY, crate::i18n::tr("Cop&y row	Ctrl+C"), crate::i18n::tr("Copy to clipboard"));
	if call_id.is_some() {
		builder = builder.append_separator().append_item(
			D_DELETE,
			crate::i18n::tr("&Delete this call	Del"),
			crate::i18n::tr("Remove only this call entry from your call history"),
		);
	}
	let mut menu = builder.build();
	let st = state.clone();
	let pt = parts.clone();
	menu.on_selected(move |evt| match evt.get_id() {
		D_ACTIVATE => calls_detail_activated(&st, &pt, idx),
		D_COPY => calls_detail_copy(&st, &pt, idx),
		D_DELETE => calls_detail_delete(&st, &pt, idx),
		_ => {}
	});
	parts.conversations_parts.calls_details_list.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}

pub(crate) fn calls_detail_copy(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let action = state.borrow().calls_detail_actions.get(idx).cloned();
	match action {
		Some(crate::CallDetailAction::CallLink { url, .. }) => {
			if crate::copy_text(&url) {
				crate::platform::announce::announce(
					parts.conversations_parts.messages_announcer,
					crate::i18n::tr("Call link copied."),
				);
			}
		}
		Some(crate::CallDetailAction::CopyText { value, spoken }) => {
			if crate::copy_text(&value) {
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
			}
		}
		_ => {
			if let Some(row) = parts.conversations_parts.calls_details_list.get_string(idx as u32)
				&& !row.is_empty()
				&& crate::copy_text(&row)
			{
				crate::platform::announce::announce(
					parts.conversations_parts.messages_announcer,
					crate::i18n::tr("Copied."),
				);
			}
		}
	}
}

fn show_participant_detail_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, name: String) {
	const P_VOICE: i32 = 4530;
	const P_VIDEO: i32 = 4531;
	const P_CHAT: i32 = 4532;
	let mut menu = Menu::builder()
		.append_item(P_VOICE, &crate::i18n::tr_fmt("&Call {}", &[&name]), crate::i18n::tr("Place a voice call"))
		.append_item(
			P_VIDEO,
			&crate::i18n::tr_fmt("&Video call {}", &[&name]),
			crate::i18n::tr("Place a video call"),
		)
		.append_item(P_CHAT, &crate::i18n::tr_fmt("&Message {}", &[&name]), crate::i18n::tr("Open chat"))
		.build();
	let st = state.clone();
	let pt = parts.clone();
	menu.on_selected(move |evt| match evt.get_id() {
		P_VOICE => call_contact(&st, &pt, jid.clone(), false),
		P_VIDEO => call_contact(&st, &pt, jid.clone(), true),
		P_CHAT => open_chat_from_calls(&st, &pt, &jid),
		_ => {}
	});
	parts.conversations_parts.calls_details_list.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}

pub(crate) fn calls_detail_delete(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let (call_id, action) = {
		let s = state.borrow();
		(
			s.calls_detail_ids.get(idx).filter(|id| !id.is_empty()).cloned(),
			s.calls_detail_actions.get(idx).cloned(),
		)
	};
	if let Some(call_id) = call_id {
		delete_call_by_id(state, parts, &call_id);
	} else if let Some(crate::CallDetailAction::CancelScheduled { id, jid, title, chat_name }) = action {
		cancel_scheduled_call_confirm(state, parts, id, jid, title, chat_name);
	} else {
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("Only call history rows can be deleted here."),
		);
	}
}

/// Clears the whole call history after asking, with WA Web's wording.
pub(crate) fn clear_call_log(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let confirm = MessageDialog::builder(
		&parts.frame,
		crate::i18n::tr("Your call history will be permanently deleted."),
		crate::i18n::tr("Clear call log?"),
	)
	.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconWarning)
	.build();
	confirm.set_yes_no_labels(crate::i18n::tr("Clear"), crate::i18n::tr("Cancel"));
	if confirm.show_modal() != wxdragon::id::ID_YES {
		return;
	}
	let mut s = state.borrow_mut();
	let payload = serde_json::json!({ "action": "delete_call_logs", "data": { "all": true } });
	let _ = s.ws_tx.send(payload.to_string());
	s.call_logs.clear();
	crate::platform::tray::refresh_nav_unread_labels(&s, parts);
	if s.active_tab == 6 {
		crate::ui::message_display::apply_chat_filter(&mut s, parts);
	}
	crate::platform::announce::announce(
		parts.conversations_parts.messages_announcer,
		crate::i18n::tr("Call log cleared."),
	);
}

const MENU_JOIN_CALL: i32 = 4505;

fn show_join_row_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize, call_id: String) {
	let (joinable_group, fallback_jid) = {
		let s = state.borrow();
		let joinable_group = s.joinable_calls.iter().find(|c| c.call_id == call_id).map(|c| c.group_jid.clone());
		let fallback_jid = s.call_logs.iter().find(|e| e.id == call_id).map(|e| e.jid.clone());
		(joinable_group, fallback_jid)
	};
	let Some(group_jid) = joinable_group else {
		if let Some(jid) = fallback_jid {
			show_peer_call_menu(state, parts, idx, jid);
		}
		return;
	};
	let mut builder = Menu::builder().append_item(
		MENU_JOIN_CALL,
		crate::i18n::tr("&Join call"),
		crate::i18n::tr("Join this group call"),
	);
	if !group_jid.is_empty() {
		builder = builder.append_item(
			MENU_OPEN_CHAT,
			crate::i18n::tr("Open c&hat"),
			crate::i18n::tr("Open the group this call is in"),
		);
	}
	if call_id_at(&state.borrow(), idx).is_some() {
		builder = builder.append_separator().append_item(
			MENU_DELETE_CALL,
			crate::i18n::tr("&Delete call	Del"),
			crate::i18n::tr("Delete this call from your call log"),
		);
	}
	let mut menu = builder.build();
	let state_menu = state.clone();
	let parts_menu = parts.clone();
	menu.on_selected(move |evt| match evt.get_id() {
		MENU_JOIN_CALL => join_group_call(&state_menu, &parts_menu, Some(call_id.clone())),
		MENU_OPEN_CHAT => open_chat_from_calls(&state_menu, &parts_menu, &group_jid),
		MENU_DELETE_CALL => delete_call_at(&state_menu, &parts_menu, idx),
		_ => {}
	});
	parts.conversations_parts.conversations_list.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}

pub(crate) fn show_calls_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let jid = {
		let s = state.borrow();
		let Some(jid) = s.filtered_chats.get(idx).filter(|j| !j.is_empty()).cloned() else { return };
		jid
	};
	parts.conversations_parts.conversations_list.set_selection(idx as u32, true);
	if let Some(sched_id) = jid.strip_prefix(SCHED_ROW_PREFIX) {
		show_sched_row_menu(state, parts, sched_id.to_string());
		return;
	}
	if let Some(call_id) = jid.strip_prefix(JOIN_ROW_PREFIX) {
		show_join_row_menu(state, parts, idx, call_id.to_string());
		return;
	}
	show_peer_call_menu(state, parts, idx, jid);
}

fn show_sched_row_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, sched_id: String) {
	let item = {
		let s = state.borrow();
		s.scheduled_calls.iter().find(|it| it.id == sched_id).cloned()
	};
	let Some(it) = item else { return };
	let title = if it.title.is_empty() {
		crate::i18n::tr("Scheduled call").to_string()
	} else {
		it.title.clone()
	};
	let peer_name = if it.chat_name.is_empty() {
		resolve_peer_name_and_subtitle(&state.borrow(), &it.jid).0
	} else {
		it.chat_name.clone()
	};
	const S_VOICE: i32 = 4560;
	const S_VIDEO: i32 = 4561;
	const S_CHAT: i32 = 4562;
	const S_COPY: i32 = 4563;
	const S_CANCEL: i32 = 4564;
	const S_NEW: i32 = 4565;

	let mut builder = Menu::builder();
	if !it.jid.is_empty() {
		builder = builder
			.append_item(S_VOICE, &crate::i18n::tr_fmt("&Call {} now", &[&peer_name]), crate::i18n::tr("Place a voice call"))
			.append_item(
				S_VIDEO,
				&crate::i18n::tr_fmt("&Video call {} now", &[&peer_name]),
				crate::i18n::tr("Place a video call"),
			)
			.append_item(
				S_CHAT,
				&crate::i18n::tr_fmt("Open c&hat with {}", &[&peer_name]),
				crate::i18n::tr("Open the conversation"),
			)
			.append_separator();
	}
	builder = builder
		.append_item(S_COPY, crate::i18n::tr("Cop&y details"), crate::i18n::tr("Copy scheduled call info"))
		.append_item(
			S_CANCEL,
			crate::i18n::tr("C&ancel scheduled call...	Del"),
			crate::i18n::tr("Cancel this scheduled call invite"),
		)
		.append_separator()
		.append_item(S_NEW, crate::i18n::tr("S&chedule another call..."), crate::i18n::tr("Schedule a new call"));
	let mut menu = builder.build();
	let summary = if it.when.is_empty() {
		format!("{title} — {peer_name}")
	} else {
		format!("{title} — {} — {peer_name}", it.when)
	};
	let st = state.clone();
	let pt = parts.clone();
	menu.on_selected(move |evt| match evt.get_id() {
		S_VOICE => call_contact(&st, &pt, it.jid.clone(), false),
		S_VIDEO => call_contact(&st, &pt, it.jid.clone(), true),
		S_CHAT => open_chat_from_calls(&st, &pt, &it.jid),
		S_COPY => {
			if crate::copy_text(&summary) {
				crate::platform::announce::announce(
					pt.conversations_parts.messages_announcer,
					crate::i18n::tr("Scheduled call details copied."),
				);
			}
		}
		S_CANCEL => cancel_scheduled_call_confirm(
			&st,
			&pt,
			it.id.clone(),
			it.jid.clone(),
			title.clone(),
			peer_name.clone(),
		),
		S_NEW => crate::ui::dialogs::calls_dialogs::show_schedule_call_dialog(&st, &pt),
		_ => {}
	});
	parts.conversations_parts.conversations_list.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}

fn show_peer_call_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize, jid: String) {
	let (saved_contact, is_call, has_calls, is_fav, select_on, phone) = {
		let s = state.borrow();
		let saved_contact = s.call_contacts.iter().any(|c| c.jid == jid && !c.name.is_empty() && c.name != c.phone);
		let (_, phone) = resolve_peer_name_and_subtitle(&s, &jid);
		(
			saved_contact,
			call_id_at(&s, idx).is_some(),
			!s.call_logs.is_empty(),
			s.favorite_jids.contains(&jid),
			s.calls_select_mode,
			phone,
		)
	};

	let mut builder = Menu::builder()
		.append_item(MENU_CALL, crate::i18n::tr("&Call"), crate::i18n::tr("Place a voice call"))
		.append_item(MENU_VIDEO_CALL, crate::i18n::tr("&Video call"), crate::i18n::tr("Place a video call"))
		.append_item(
			MENU_OPEN_CHAT,
			crate::i18n::tr("Open c&hat"),
			crate::i18n::tr("Open the conversation with this contact"),
		)
		.append_item(
			MENU_TOGGLE_FAVORITE,
			crate::i18n::tr(if is_fav { "Remove from fa&vorites" } else { "Add to fa&vorites" }),
			crate::i18n::tr("Pin or unpin this contact in Favorites"),
		)
		.append_item(
			MENU_SCHEDULE_CALL_WITH,
			crate::i18n::tr("S&chedule call..."),
			crate::i18n::tr("Schedule a call with this contact or group"),
		);
	if !phone.is_empty() {
		builder = builder.append_item(
			MENU_COPY_NUMBER,
			crate::i18n::tr("Copy phone &number"),
			crate::i18n::tr("Copy this contact's phone number to the clipboard"),
		);
		if !saved_contact && !jid.ends_with("@g.us") {
			builder = builder.append_item(
				MENU_SAVE_CONTACT,
				crate::i18n::tr("Add to c&ontacts..."),
				crate::i18n::tr("Save this phone number as a contact"),
			);
		}
	}
	if saved_contact && !jid.ends_with("@g.us") {
		builder = builder.append_item(
			MENU_DELETE_CONTACT,
			crate::i18n::tr("Delete &contact..."),
			crate::i18n::tr("Delete this contact from your contacts and your phone's"),
		);
	}
	if is_call || has_calls {
		builder = builder.append_separator();
	}
	if is_call {
		builder = builder
			.append_item(
				MENU_SELECT_CALLS,
				crate::i18n::tr(if select_on { "Cancel &selection" } else { "&Select calls" }),
				crate::i18n::tr("Select multiple call history rows"),
			)
			.append_item(
				MENU_DELETE_CALL,
				crate::i18n::tr("&Delete call	Del"),
				crate::i18n::tr("Delete this call from your call log"),
			);
	}
	if has_calls {
		builder = builder.append_item(
			MENU_CLEAR_CALL_LOG,
			crate::i18n::tr("C&lear call log..."),
			crate::i18n::tr("Permanently delete your whole call history"),
		);
	}
	let mut menu = builder.build();

	let state_menu = state.clone();
	let parts_menu = parts.clone();
	menu.on_selected(move |evt| match evt.get_id() {
		MENU_CALL => place_call(&state_menu, &parts_menu),
		MENU_VIDEO_CALL => place_video_call(&state_menu, &parts_menu),
		MENU_OPEN_CHAT => open_chat_from_calls(&state_menu, &parts_menu, &jid),
		MENU_TOGGLE_FAVORITE => {
			crate::ui_commands::chat_lists::set_favorite(&state_menu, &parts_menu, jid.clone(), !is_fav);
		}
		MENU_SCHEDULE_CALL_WITH => {
			state_menu.borrow_mut().calls_detail_target = Some(jid.clone());
			crate::ui::dialogs::calls_dialogs::show_schedule_call_dialog(&state_menu, &parts_menu);
		}
		MENU_COPY_NUMBER => {
			if crate::copy_text(&phone) {
				let spoken = crate::i18n::tr_fmt("Phone number {} copied.", &[&phone]);
				crate::platform::announce::announce(parts_menu.conversations_parts.messages_announcer, &spoken);
			}
		}
		MENU_SAVE_CONTACT => {
			crate::ui_commands::contacts_groups::open_contact_form(
				&parts_menu,
				crate::i18n::tr("Add Contact"),
				crate::i18n::tr("Save"),
				"",
				"",
				&phone,
				true,
			);
		}
		MENU_SELECT_CALLS => toggle_select_mode(&state_menu, &parts_menu),
		MENU_DELETE_CALL => delete_call_at(&state_menu, &parts_menu, idx),
		MENU_CLEAR_CALL_LOG => clear_call_log(&state_menu, &parts_menu),
		MENU_DELETE_CONTACT => {
			let name = {
				let s = state_menu.borrow();
				s.call_contacts.iter().find(|c| c.jid == jid).map(|c| c.name.clone()).unwrap_or_else(|| jid.clone())
			};
			let msg = crate::i18n::tr_fmt(
				"Delete {} from your contacts? They'll be removed from your phone's contacts too.",
				&[&name],
			);
			let confirm = MessageDialog::builder(&parts_menu.frame, &msg, crate::i18n::tr("Delete Contact"))
				.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
				.build();
			confirm.set_yes_no_labels(crate::i18n::tr("Delete"), crate::i18n::tr("Cancel"));
			if confirm.show_modal() == wxdragon::id::ID_YES {
				let payload = serde_json::json!({ "action": "delete_contact", "data": { "jid": jid } });
				let _ = state_menu.borrow().ws_tx.send(payload.to_string());
				crate::platform::announce::announce(
					parts_menu.conversations_parts.messages_announcer,
					crate::i18n::tr("Deleting contact..."),
				);
			}
		}
		_ => {}
	});
	parts.conversations_parts.conversations_list.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}

#[cfg(test)]
mod tests {
	use super::*;

	fn entry(text: &str, duration: i64) -> crate::CallLogEntry {
		crate::CallLogEntry {
			id: "1".into(),
			jid: "123@s.whatsapp.net".into(),
			peer_name: "Aryan".into(),
			from_me: true,
			is_video: false,
			is_group: false,
			text: text.into(),
			timestamp: 1_700_000_000,
			result: String::new(),
			duration,
			call_link: String::new(),
			participants: Vec::new(),
		}
	}

	#[test]
	fn duration_parser_reads_numeric_and_text_formats() {
		assert_eq!(parse_call_duration_secs(&entry("Incoming voice call", 95)), 95);
		assert_eq!(parse_call_duration_secs(&entry("Incoming voice call, 4 minutes 32 seconds", 0)), 272);
		assert_eq!(parse_call_duration_secs(&entry("Video call, 1 hour 5 minutes", 0)), 3900);
		assert_eq!(parse_call_duration_secs(&entry("Voice call, 1:02", 0)), 62);
		assert_eq!(parse_call_duration_secs(&entry("Missed voice call", 0)), 0);
	}

	#[test]
	fn talk_time_and_stats_format_cleanly() {
		assert_eq!(format_talk_time(0), "");
		assert_eq!(format_talk_time(45), "45s");
		assert_eq!(format_talk_time(272), "4m 32s");
		assert_eq!(format_talk_time(3900), "1h 5m");

		let e1 = entry("Incoming voice call, 2 minutes 10 seconds", 0);
		let mut e2 = entry("Missed voice call", 0);
		e2.from_me = false;
		let logs = [&e1, &e2];
		let stats = peer_call_stats_summary(&logs);
		assert!(stats.contains("2 calls"));
		assert!(stats.contains("1 missed"));
		assert!(stats.contains("2m 10s"));
	}

	#[test]
	fn csv_escape_quotes_commas_and_quotes() {
		assert_eq!(csv_escape("Aryan"), "Aryan");
		assert_eq!(csv_escape("Aryan, Work"), "\"Aryan, Work\"");
		assert_eq!(csv_escape("He said \"hi\""), "\"He said \"\"hi\"\"\"");
	}

	#[test]
	fn dial_normalization_uses_own_country_for_local_numbers() {
		assert_eq!(whatsnap::phone::normalize_for_dial("919999999999", "9876543210"), "919876543210");
		assert_eq!(whatsnap::phone::normalize_for_dial("447911123456", "07700900123"), "447700900123");
		assert_eq!(whatsnap::phone::normalize_for_dial("919999999999", "+44 7911 123456"), "447911123456");
	}
}
