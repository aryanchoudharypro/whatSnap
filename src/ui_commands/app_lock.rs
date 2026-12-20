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
	ui::{
		dialog_look::{self, Field},
		theme,
		window::WindowParts,
	},
};

const ID_UNLOCK: i32 = 7101;
const ID_FORGOT: i32 = 7102;
const ID_LOCK_EXIT: i32 = 7103;

/// WA Web's password rule (WAWebPasscodeSetup): 6 to 128 printable ASCII
/// characters.
const MIN_PASSWORD: usize = 6;
const MAX_PASSWORD: usize = 128;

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

/// Lock App: locks now, or opens Settings at Enable app lock when the lock
/// is off.
pub(crate) fn lock_app(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	if !STATUS.get().enabled {
		// Nothing to lock with yet: open Settings at Enable app lock.
		state.borrow_mut().open_settings_at = Some((
			crate::ui::dialogs::settings_dialog::CATEGORY_PRIVACY,
			Some(crate::ui::dialogs::settings_dialog::FOCUS_APP_LOCK.to_string()),
		));
		unsafe {
			wxdragon::ffi::wxd_Window_PostMenuCommand(
				parts.frame.handle_ptr() as *mut wxdragon::ffi::wxd_Window_t,
				crate::ui::window::MENU_ID_SETTINGS,
			);
		}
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

/// Settings, Privacy, App Lock: ticking "Enable app lock" asks for a new
/// password and turns the lock on; clearing it asks for the current one and
/// turns it off. The auto-lock time applies at once while the lock is on.
pub(crate) fn bind_settings(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let settings = &parts.settings_dialog;
	let dialog = settings.dialog;
	let check = settings.app_lock_check;
	let parts_check = parts.clone();
	let state_check = state.clone();
	check.on_toggled(move |event| {
		let on = event.is_checked();
		let enabled = STATUS.get().enabled;
		if PENDING.get().is_some() || on == enabled {
			check.set_value(enabled);
			return;
		}
		let Some(password) = ask_password(&dialog, on) else {
			check.set_value(enabled);
			check.set_focus();
			return;
		};
		if on {
			let duration = parts_check.settings_dialog.app_lock_duration();
			PENDING.set(Some("app_lock_enable"));
			send(&state_check, "app_lock_enable", serde_json::json!({ "password": password, "duration": duration }));
		} else {
			PENDING.set(Some("app_lock_disable"));
			send(&state_check, "app_lock_disable", serde_json::json!({ "password": password }));
		}
		check.set_focus();
	});
	let parts_combo = parts.clone();
	let state_combo = state.clone();
	settings.app_lock_duration_combo.on_selection_changed(move |_| {
		if !STATUS.get().enabled {
			return;
		}
		let duration = parts_combo.settings_dialog.app_lock_duration();
		send(&state_combo, "app_lock_duration", serde_json::json!({ "duration": duration }));
	});
}

/// The password dialog behind the check box: a new password typed twice to
/// turn the lock on (`setup`), or the current one to turn it off. None when
/// cancelled.
fn ask_password(parent: &Dialog, setup: bool) -> Option<String> {
	let title = if setup { crate::i18n::tr("Turn On App Lock") } else { crate::i18n::tr("Turn Off App Lock") };
	let dialog = Dialog::builder(parent, title)
		.with_size(460, if setup { 330 } else { 240 })
		.with_style(DialogStyle::DefaultDialogStyle)
		.build();
	theme::style_content(&dialog);
	let panel = Panel::builder(&dialog).build();
	theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();
	// The note comes first, so nothing sits between a label and its field.
	let note = StaticText::builder(&panel)
		.with_label(if setup {
			crate::i18n::tr(
				"whatSnap will ask for this password when it opens. Notifications don't appear while it's locked. If you forget the password, you have to log out and link again.",
			)
		} else {
			crate::i18n::tr("To turn off App lock, enter your existing password.")
		})
		.build();
	theme::style_muted_label(&note);
	note.wrap(420);
	sizer.add(&note, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
	let add_field = |label: &str| {
		let text = StaticText::builder(&panel).with_label(label).build();
		theme::style_muted_label(&text);
		sizer.add(&text, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
		let field = TextCtrl::builder(&panel).with_style(dialog_look::field_style(TextCtrlStyle::Password)).build();
		field.set_name(label);
		dialog_look::add_field(&sizer, &field, Field::Line, 0);
		field
	};
	let password_field =
		add_field(if setup { crate::i18n::tr("Password") } else { crate::i18n::tr("Current password") });
	let confirm_field = setup.then(|| add_field(crate::i18n::tr("Confirm password")));
	let ok_btn = Button::builder(&panel).with_id(ID_OK).with_label(crate::i18n::tr("OK")).build();
	dialog_look::pill_button(&ok_btn, true, theme::Palette::CONTENT_BG());
	let cancel_btn = Button::builder(&panel).with_id(ID_CANCEL).with_label(crate::i18n::tr("Cancel")).build();
	dialog_look::pill_button(&cancel_btn, false, theme::Palette::CONTENT_BG());
	ok_btn.set_default();
	ok_btn.on_click(move |_| dialog.end_modal(ID_OK));
	cancel_btn.on_click(move |_| dialog.end_modal(ID_CANCEL));
	dialog_look::button_row(&sizer, &[&ok_btn, &cancel_btn]);
	let mut fields = vec![(password_field, Field::Line)];
	fields.extend(confirm_field.map(|f| (f, Field::Line)));
	dialog_look::paint_fields(&panel, &fields);
	panel.set_sizer(sizer, true);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dialog.set_sizer(outer, true);
	dialog.center();

	password_field.set_focus();
	let answer = loop {
		if dialog.show_modal() != ID_OK {
			break None;
		}
		let password = password_field.get_value();
		let Some(confirm_field) = confirm_field else {
			if password.is_empty() {
				notice(&dialog, crate::i18n::tr("To turn off App lock, enter your existing password."));
				password_field.set_focus();
				continue;
			}
			break Some(password);
		};
		if let Some(problem) = password_problem(&password) {
			notice(&dialog, &problem);
			password_field.set_focus();
			continue;
		}
		if password != confirm_field.get_value() {
			notice(&dialog, crate::i18n::tr("Passwords must match."));
			confirm_field.set_value("");
			confirm_field.set_focus();
			continue;
		}
		break Some(password);
	};
	dialog.destroy();
	answer
}

/// Fills the App Lock section of Settings, when it opens and after a change.
pub(crate) fn show_in_settings(settings: &crate::ui::dialogs::settings_dialog::SettingsDialogParts) {
	let status = STATUS.get();
	settings.show_app_lock(status.enabled, status.duration);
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

fn settings_result(parts: &Rc<WindowParts>, action: &str, ok: bool) {
	if PENDING.get() != Some(action) {
		return;
	}
	PENDING.set(None);
	let settings = &parts.settings_dialog;
	show_in_settings(settings);
	if !ok {
		let text = match action {
			"app_lock_enable" => crate::i18n::tr("App lock couldn't be turned on."),
			_ => crate::i18n::tr("Incorrect password. App lock is still on."),
		};
		notice(&settings.dialog, text);
	}
	settings.app_lock_check.set_focus();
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

#[cfg(target_os = "windows")]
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

/// No system idle clock on Linux; inactivity is counted from when the
/// window stopped being active instead (see INACTIVE_SINCE).
#[cfg(not(target_os = "windows"))]
fn system_idle() -> Duration {
	Duration::ZERO
}
