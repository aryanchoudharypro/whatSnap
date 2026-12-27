use std::{
	sync::Mutex,
	time::{Duration, Instant},
};

#[cfg(target_os = "windows")]
use windows::Win32::UI::Shell::SHQueryUserNotificationState;

/// `WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED`: the state the shell updates
/// when the active Do Not Disturb / Focus Assist profile changes. Its DWORD is
/// 0 when unrestricted, non-zero for a restrictive profile. Undocumented, but
/// stable across Windows 10 1803 through 11, and unlike the legacy API it
/// actually tracks the modern Do Not Disturb switch.
#[cfg(target_os = "windows")]
const WNF_QUIET_HOURS_ACTIVE_PROFILE: u64 = 0x0D83_063E_A3BF_1C75;

/// Windows' Do Not Disturb state doesn't change on a sub-second scale, and the
/// probes run on the UI thread for every background message, so a burst of
/// messages reuses one reading.
const CACHE_TTL: Duration = Duration::from_secs(1);

static CACHE: Mutex<Option<(Instant, bool)>> = Mutex::new(None);

#[cfg(target_os = "windows")]
#[link(name = "ntdll")]
unsafe extern "system" {
	fn NtQueryWnfStateData(
		state_name: *const u64,
		type_id: *const core::ffi::c_void,
		explicit_scope: *const core::ffi::c_void,
		change_stamp: *mut u32,
		buffer: *mut core::ffi::c_void,
		buffer_size: *mut u32,
	) -> i32;
}

#[cfg(target_os = "windows")]
fn query_focus_assist() -> Option<bool> {
	let mut change_stamp = 0u32;
	let mut value = 0u32;
	let mut size = size_of::<u32>() as u32;
	let status = unsafe {
		NtQueryWnfStateData(
			&WNF_QUIET_HOURS_ACTIVE_PROFILE,
			std::ptr::null(),
			std::ptr::null(),
			&mut change_stamp,
			(&mut value as *mut u32).cast(),
			&mut size,
		)
	};
	(status == 0 && size as usize >= size_of::<u32>()).then_some(value != 0)
}

#[cfg(target_os = "windows")]
fn query_notification_state() -> Option<i32> {
	unsafe { SHQueryUserNotificationState() }.ok().map(|state| state.0)
}

pub fn should_silence(settings: &crate::settings::Settings) -> bool {
	settings.follow_windows_do_not_disturb && windows_is_quieting()
}

fn windows_is_quieting() -> bool {
	let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
	if let Some((at, answer)) = *cache
		&& at.elapsed() < CACHE_TTL
	{
		return answer;
	}
	#[cfg(target_os = "windows")]
	let answer = whatsnap::windows_is_quieting(query_focus_assist(), query_notification_state());
	#[cfg(not(target_os = "windows"))]
	let answer = desktop_is_quieting();
	*cache = Some((Instant::now(), answer));
	answer
}

#[cfg(not(target_os = "windows"))]
#[link(name = "gio-2.0")]
unsafe extern "C" {
	fn g_settings_schema_source_get_default() -> *mut core::ffi::c_void;
	fn g_settings_schema_source_lookup(
		source: *mut core::ffi::c_void,
		schema_id: *const core::ffi::c_char,
		recursive: i32,
	) -> *mut core::ffi::c_void;
	fn g_settings_schema_has_key(schema: *mut core::ffi::c_void, name: *const core::ffi::c_char) -> i32;
	fn g_settings_schema_unref(schema: *mut core::ffi::c_void);
	fn g_settings_new(schema_id: *const core::ffi::c_char) -> *mut core::ffi::c_void;
	fn g_settings_get_boolean(settings: *mut core::ffi::c_void, key: *const core::ffi::c_char) -> i32;
	fn g_object_unref(object: *mut core::ffi::c_void);
}

/// Where each desktop keeps its Do Not Disturb switch, and which value means
/// it's on. Desktops other than these are never taken to be quiet.
#[cfg(not(target_os = "windows"))]
const SWITCHES: [(&core::ffi::CStr, &core::ffi::CStr, bool); 3] = [
	(c"org.mate.NotificationDaemon", c"do-not-disturb", true),
	(c"org.gnome.desktop.notifications", c"show-banners", false),
	(c"org.cinnamon.desktop.notifications", c"display-notifications", false),
];

#[cfg(not(target_os = "windows"))]
fn desktop_is_quieting() -> bool {
	SWITCHES.iter().any(|&(schema_id, key, quiet)| unsafe {
		let source = g_settings_schema_source_get_default();
		if source.is_null() {
			return false;
		}
		// Asking GSettings for a schema that isn't installed ends the
		// process, so it's looked up first.
		let schema = g_settings_schema_source_lookup(source, schema_id.as_ptr(), 1);
		if schema.is_null() {
			return false;
		}
		let known = g_settings_schema_has_key(schema, key.as_ptr()) != 0;
		g_settings_schema_unref(schema);
		if !known {
			return false;
		}
		let settings = g_settings_new(schema_id.as_ptr());
		let value = g_settings_get_boolean(settings, key.as_ptr()) != 0;
		g_object_unref(settings);
		value == quiet
	})
}
