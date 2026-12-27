//! The few native calls shared code needs, behind one name on each system.

pub use windows::Win32::Foundation::HWND;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beep {
	Default,
	Warning,
	Error,
	Info,
}

pub fn beep(kind: Beep) {
	use windows::Win32::{
		System::Diagnostics::Debug::MessageBeep,
		UI::WindowsAndMessaging::{MB_ICONASTERISK, MB_ICONHAND, MB_OK, MESSAGEBOX_STYLE},
	};
	let style = match kind {
		Beep::Default => MB_OK,
		Beep::Warning => MESSAGEBOX_STYLE(0x0000_0030),
		Beep::Error => MB_ICONHAND,
		Beep::Info => MB_ICONASTERISK,
	};
	unsafe {
		let _ = MessageBeep(style);
	}
}
