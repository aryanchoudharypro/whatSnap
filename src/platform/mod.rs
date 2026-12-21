pub mod accounts;
pub mod announce;
pub mod app_link;
pub mod autostart;
pub mod clipboard;
pub mod crash_log;
pub mod credentials;
pub mod do_not_disturb;
#[cfg(target_os = "windows")]
pub mod end_session;
#[cfg(target_os = "windows")]
pub mod focus;
#[cfg(target_os = "windows")]
pub mod link_handler;
pub mod memory;
pub mod paths;
pub mod quit;
pub mod shell_open;
pub mod single_instance;
pub mod toast;
#[cfg(target_os = "windows")]
pub mod toast_activator;
pub mod tray;
#[cfg_attr(target_os = "linux", path = "update_check_linux.rs")]
pub mod update_check;
#[cfg(target_os = "windows")]
pub mod windows_hello;

pub fn display_version() -> &'static str {
	#[cfg(target_os = "linux")]
	if let Some(version) = option_env!("WHATSNAP_LINUX_TAG").and_then(|tag| tag.strip_prefix("linux-v")) {
		return version;
	}
	env!("CARGO_PKG_VERSION")
}
