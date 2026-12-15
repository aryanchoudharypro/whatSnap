//! App lock, like WA Web's (Settings > Privacy > App lock, and Lock app in
//! the Chats menu). The lock lives in the backend: it encrypts the login key
//! with the password and keeps each account shut until the password is given,
//! so nothing here or in settings.json can open it. Forgetting the password,
//! or getting it wrong too often, logs out, as on WA Web.

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
	time::{Duration, Instant},
};

use wxdragon::prelude::*;

use crate::{
	AppState, UiCommand,
	ui::{theme, window::WindowParts},
};

const ID_UNLOCK: i32 = 7101;
const ID_FORGOT: i32 = 7102;
const ID_LOCK_EXIT: i32 = 7103;

/// WA Web's password rule (WAWebPasscodeSetup): 6 to 128 printable ASCII
/// characters.
const MIN_PASSWORD: usize = 6;
const MAX_PASSWORD: usize = 128;

/// WA Web's auto-lock choices, in seconds.
const DURATIONS: [(u32, &str); 4] =
	[(60, "After 1 minute"), (15 * 60, "After 15 minutes"), (60 * 60, "After 1 hour"), (8 * 60 * 60, "After 8 hours")];

#[derive(Clone, Copy, Default)]
struct Status {
	enabled: bool,
	locked: bool,
	duration: u32,
	tries_left: u32,
}

#[derive(Clone, Copy)]
struct LockScreen {
	dialog: Dialog,
	status: StaticText,
	field: TextCtrl,
	unlock_btn: Button,
}

thread_local! {
	static STATUS: Cell<Status> = Cell::new(Status::default());
	static LOCK_SCREEN: Cell<Option<LockScreen>> = const { Cell::new(None) };
	/// When the window stopped being the active one, for auto-lock.
	static INACTIVE_SINCE: Cell<Option<Instant>> = const { Cell::new(None) };
	static AUTO_LOCK_TIMER: RefCell<Option<Timer<Frame>>> = const { RefCell::new(None) };
	/// The settings action waiting for its answer from the backend.
	static PENDING: Cell<Option<&'static str>> = const { Cell::new(None) };
}

fn send(state: &Rc<RefCell<AppState>>, action: &str, data: serde_json::Value) {
	let payload = serde_json::json!({ "action": action, "data": data });
	let _ = state.borrow().ws_tx.send(payload.to_string());
}

fn read_status(data: &serde_json::Value) -> Status {
	let num = |key: &str| data.get(key).and_then(|v| v.as_u64()).unwrap_or(0) as u32;
	let flag = |key: &str| data.get(key).and_then(|v| v.as_bool()).unwrap_or(false);
	Status { enabled: flag("enabled"), locked: flag("locked"), duration: num("duration"), tries_left: num("triesLeft") }
}

pub(crate) fn is_locked() -> bool {
	LOCK_SCREEN.get().is_some()
}

/// Asks the backend where the lock stands, at start and after a change.
pub(crate) fn request_status(state: &Rc<RefCell<AppState>>) {
	send(state, "app_lock_status", serde_json::json!({}));
}

/// The backend's events: app_lock_status, app_locked and app_lock_result.
pub(crate) fn on_event(t: &str, data: &serde_json::Value, state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let status = read_status(data);
	STATUS.set(status);
	match t {
		"app_locked" => show_lock_screen(state, parts),
		"app_lock_result" => {
			let action = data.get("action").and_then(|v| v.as_str()).unwrap_or("");
			let ok = data.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
			let logged_out = data.get("loggedOut").and_then(|v| v.as_bool()).unwrap_or(false);
			let empty = data.get("empty").and_then(|v| v.as_bool()).unwrap_or(false);
			match action {
				"app_lock_unlock" | "app_lock_forgot" => unlock_result(ok, logged_out, empty, status),
				_ => settings_result(parts, action, ok),
			}
		}
		_ => {}
	}
}

/// Lock App: locks now, when the lock is on.
pub(crate) fn lock_app(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	if !STATUS.get().enabled {
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("App lock is off. Turn it on with App Lock in the Account menu."),
		);
		return;
	}
	send(state, "app_lock_lock", serde_json::json!({}));
}

/// Runs the lock screen until the app is unlocked, logged out or closed.
fn show_lock_screen(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	if LOCK_SCREEN.get().is_some() {
		return;
	}
	// The window stays, empty, as the lock screen's owner: Windows won't
	// activate a dialog whose owner is hidden.
	parts.main_panel.show(false);
	let _ = state.borrow().ui_tx.send(UiCommand::WindowHidden);
	if !parts.frame.is_shown() {
		parts.frame.show(true);
	}

	let title = crate::i18n::tr("whatSnap Locked");
	let dialog =
		Dialog::builder(&parts.frame, title).with_size(440, 260).with_style(DialogStyle::DefaultDialogStyle).build();
	theme::style_content(&dialog);
	let panel = Panel::builder(&dialog).build();
	theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();
	// Status first, so nothing sits between the password's label and its field.
	let status = StaticText::builder(&panel)
		.with_label(crate::i18n::tr("App lock is on. Enter your password to use whatSnap."))
		.build();
	theme::style_muted_label(&status);
	sizer.add(&status, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
	let label = StaticText::builder(&panel).with_label(crate::i18n::tr("Password")).build();
	theme::style_muted_label(&label);
	sizer.add(&label, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
	let field = TextCtrl::builder(&panel).with_style(TextCtrlStyle::Password).build();
	field.set_font(&theme::Fonts::body());
	sizer.add(&field, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
	let buttons = BoxSizer::builder(Orientation::Horizontal).build();
	let unlock_btn = Button::builder(&panel).with_id(ID_UNLOCK).with_label(crate::i18n::tr("Unlock")).build();
	let forgot_btn = Button::builder(&panel).with_id(ID_FORGOT).with_label(crate::i18n::tr("Forgot password?")).build();
	let exit_btn = Button::builder(&panel).with_id(ID_LOCK_EXIT).with_label(crate::i18n::tr("Exit")).build();
	unlock_btn.set_default();
	buttons.add(&unlock_btn, 0, SizerFlag::Right, 8);
	buttons.add(&forgot_btn, 0, SizerFlag::Right, 8);
	buttons.add(&exit_btn, 0, SizerFlag::empty(), 0);
	sizer.add_sizer(&buttons, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
	sizer.add_spacer(12);
	panel.set_sizer(sizer, true);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dialog.set_sizer(outer, true);
	dialog.center();

	let screen = LockScreen { dialog, status, field, unlock_btn };
	LOCK_SCREEN.set(Some(screen));
	let exit_requested = Rc::new(Cell::new(false));

	let state_unlock = state.clone();
	unlock_btn.on_click(move |_| {
		let password = field.get_value();
		unlock_btn.enable(false);
		send(&state_unlock, "app_lock_unlock", serde_json::json!({ "password": password }));
	});
	let state_forgot = state.clone();
	forgot_btn.on_click(move |_| {
		let ask = MessageDialog::builder(
			&dialog,
			crate::i18n::tr(
				"Log out and link again from your phone. Your chats on this computer are deleted, and app lock is turned off.",
			),
			crate::i18n::tr("Log out?"),
		)
		.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconWarning | MessageDialogStyle::NoDefault)
		.build();
		ask.set_yes_no_labels(crate::i18n::tr("Log out"), crate::i18n::tr("Cancel"));
		if ask.show_modal() == ID_YES {
			send(&state_forgot, "app_lock_forgot", serde_json::json!({}));
		}
	});
	let exit_flag = exit_requested.clone();
	exit_btn.on_click(move |_| {
		exit_flag.set(true);
		dialog.end_modal(ID_CANCEL);
	});

	field.set_focus();
	let unlocked = loop {
		if dialog.show_modal() == ID_OK {
			break true;
		}
		// Escape and the close box leave the app locked: the screen comes back.
		if exit_requested.get() {
			break false;
		}
	};
	LOCK_SCREEN.set(None);
	dialog.destroy();
	if !unlocked {
		let _ = state.borrow().ui_tx.send(UiCommand::ExitApp);
		return;
	}
	parts.main_panel.show(true);
	parts.main_panel.layout();
	INACTIVE_SINCE.set(None);
	// The accounts were shut while locked: the window is filled in again
	// from a fresh greeting.
	let _ = state.borrow().ws_tx.send(serde_json::json!({ "action": "hello" }).to_string());
	if state.borrow().main_ui_shown {
		crate::platform::tray::restore_main_window(&parts.frame);
		let _ = state.borrow().ui_tx.send(UiCommand::SetPresence(true));
		parts.conversations_parts.conversations_list.set_focus();
	}
}

fn say(screen: &LockScreen, message: &str) {
	screen.status.set_label(message);
	crate::platform::announce::announce(screen.status, message);
}

fn unlock_result(ok: bool, logged_out: bool, empty: bool, status: Status) {
	let Some(screen) = LOCK_SCREEN.get() else { return };
	screen.unlock_btn.enable(true);
	if ok || logged_out {
		if logged_out && !ok {
			MessageDialog::builder(
				&screen.dialog,
				crate::i18n::tr("Incorrect password entered too many times. You have been logged out."),
				crate::i18n::tr("whatSnap Locked"),
			)
			.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
			.build()
			.show_modal();
		}
		screen.dialog.end_modal(ID_OK);
		return;
	}
	// WAWebScreenLockErrorMessages.
	let last_try = status.tries_left == 1;
	let message = match (empty, last_try) {
		(true, true) => crate::i18n::tr("Empty password. You will be logged out if your next attempt fails."),
		(true, false) => crate::i18n::tr("Empty password. Try again."),
		(false, true) => crate::i18n::tr("Incorrect password. You will be logged out if your next attempt fails."),
		(false, false) => crate::i18n::tr("Incorrect password. Try again."),
	};
	screen.field.set_value("");
	screen.field.set_focus();
	say(&screen, message);
}

/// Account, App Lock: turn the lock on (set a password and the auto-lock
/// time), change the auto-lock time, or turn it off (with the password).
pub(crate) fn open_settings(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let frame = parts.frame;
	let status = STATUS.get();
	if !status.enabled {
		let intro = MessageDialog::builder(
			&frame,
			crate::i18n::tr(
				"When enabled, you'll need to enter your password to unlock whatSnap. Notifications will not appear when your app is locked. If you forget the password, you have to log out and link again.",
			),
			crate::i18n::tr("App lock"),
		)
		.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconInformation)
		.build();
		intro.set_yes_no_labels(crate::i18n::tr("Enable app lock"), crate::i18n::tr("Cancel"));
		if intro.show_modal() != ID_YES {
			return;
		}
		let Some(password) = ask_new_password(&frame) else { return };
		let Some(duration) = ask_duration(&frame, 15 * 60) else { return };
		PENDING.set(Some("app_lock_enable"));
		send(state, "app_lock_enable", serde_json::json!({ "password": password, "duration": duration }));
		return;
	}
	let choices = [crate::i18n::tr("Change when it locks"), crate::i18n::tr("Turn off app lock")];
	let current = DURATIONS.iter().find(|(s, _)| *s == status.duration).map_or("", |(_, l)| crate::i18n::tr(l));
	let message = crate::i18n::tr_fmt("App lock is on. It locks {} without use.", &[&current.to_lowercase()]);
	let dialog = SingleChoiceDialog::builder(&frame, &message, crate::i18n::tr("App lock"), &choices).build();
	if dialog.show_modal() != ID_OK {
		return;
	}
	match dialog.get_selection() {
		0 => {
			let Some(duration) = ask_duration(&frame, status.duration) else { return };
			send(state, "app_lock_duration", serde_json::json!({ "duration": duration }));
		}
		1 => {
			let ask = TextEntryDialog::builder(
				&frame,
				crate::i18n::tr("To turn off App lock, enter your existing password."),
				crate::i18n::tr("App lock"),
			)
			.password()
			.build();
			if ask.show_modal() != ID_OK {
				return;
			}
			let Some(password) = ask.get_value() else { return };
			PENDING.set(Some("app_lock_disable"));
			send(state, "app_lock_disable", serde_json::json!({ "password": password }));
		}
		_ => {}
	}
}

fn notice(parent: &impl WxWidget, text: &str) {
	MessageDialog::builder(parent, text, crate::i18n::tr("App lock"))
		.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
		.build()
		.show_modal();
}

fn password_problem(password: &str) -> Option<String> {
	let len = password.chars().count();
	if !(MIN_PASSWORD..=MAX_PASSWORD).contains(&len) {
		return Some(crate::i18n::tr_fmt(
			"Password must be {}-{} characters.",
			&[&MIN_PASSWORD.to_string(), &MAX_PASSWORD.to_string()],
		));
	}
	if !password.chars().all(|c| (' '..='~').contains(&c)) {
		return Some(crate::i18n::tr("Password can only contain letters, numbers and common punctuation.").to_string());
	}
	None
}

fn ask_new_password(parent: &impl WxWidget) -> Option<String> {
	let ask = |message: &str| -> Option<String> {
		let dlg = TextEntryDialog::builder(parent, message, crate::i18n::tr("Set password")).password().build();
		let answer = (dlg.show_modal() == ID_OK).then(|| dlg.get_value()).flatten();
		dlg.destroy();
		answer
	};
	let rule = crate::i18n::tr_fmt(
		"Password must be {}-{} characters and can only contain letters, numbers and common punctuation.",
		&[&MIN_PASSWORD.to_string(), &MAX_PASSWORD.to_string()],
	);
	loop {
		let first = ask(&format!("{}\n\n{}", rule, crate::i18n::tr("Password")))?;
		if let Some(problem) = password_problem(&first) {
			notice(parent, &problem);
			continue;
		}
		let second = ask(crate::i18n::tr("Re-enter password"))?;
		if first != second {
			notice(parent, crate::i18n::tr("Passwords must match."));
			continue;
		}
		return Some(first);
	}
}

fn ask_duration(parent: &impl WxWidget, current: u32) -> Option<u32> {
	let labels: Vec<&str> = DURATIONS.iter().map(|(_, l)| crate::i18n::tr(l)).collect();
	let dialog =
		SingleChoiceDialog::builder(parent, crate::i18n::tr("Auto-lock:"), crate::i18n::tr("App lock"), &labels)
			.build();
	if let Some(i) = DURATIONS.iter().position(|(s, _)| *s == current) {
		dialog.set_selection(i as i32);
	}
	if dialog.show_modal() != ID_OK {
		return None;
	}
	usize::try_from(dialog.get_selection()).ok().and_then(|i| DURATIONS.get(i)).map(|(s, _)| *s)
}

fn settings_result(parts: &Rc<WindowParts>, action: &str, ok: bool) {
	if PENDING.get() != Some(action) {
		return;
	}
	PENDING.set(None);
	let text = match (action, ok) {
		("app_lock_enable", true) => {
			crate::i18n::tr("App lock is on. You can lock whatSnap with Lock App in the Account menu.")
		}
		("app_lock_enable", false) => crate::i18n::tr("App lock couldn't be turned on."),
		("app_lock_disable", true) => crate::i18n::tr("App lock is off."),
		("app_lock_disable", false) => crate::i18n::tr("Incorrect password. App lock is still on."),
		_ => return,
	};
	notice(&parts.frame, text);
}

/// Starts the auto-lock check: the app locks after the chosen time without
/// use, counted from the last input while it is the active window, or from
/// when it stopped being the active window.
pub(crate) fn start_auto_lock(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let frame = parts.frame;
	frame.on_activate(move |event| {
		if let WindowEventData::Activate(ref a) = event {
			INACTIVE_SINCE.set(if a.is_active() { None } else { Some(Instant::now()) });
		}
		event.skip(true);
	});
	let timer = Timer::new(&frame);
	let state_tick = state.clone();
	timer.on_tick(move |_| {
		let status = STATUS.get();
		if !status.enabled || status.locked || is_locked() || status.duration == 0 {
			return;
		}
		let idle = INACTIVE_SINCE.get().map_or_else(system_idle, |since| since.elapsed());
		if idle >= Duration::from_secs(status.duration as u64) {
			send(&state_tick, "app_lock_lock", serde_json::json!({}));
			let mut s = status;
			s.locked = true;
			STATUS.set(s);
		}
	});
	timer.start(15_000, false);
	AUTO_LOCK_TIMER.with_borrow_mut(|t| *t = Some(timer));
}

fn system_idle() -> Duration {
	use windows::Win32::{
		System::SystemInformation::GetTickCount,
		UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
	};
	let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
	if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
		return Duration::ZERO;
	}
	let now = unsafe { GetTickCount() };
	Duration::from_millis(now.wrapping_sub(info.dwTime) as u64)
}
