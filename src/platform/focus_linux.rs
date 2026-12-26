//! Getting keyboard focus back to whatSnap after another window took it.
//! GTK and the window manager handle most of this; presenting the window
//! is the part shared code still has to ask for.

use crate::platform::native::HWND;

/// Shows a modal dialog, then gives the keyboard back to its owner.
pub fn show_modal_and_refocus(owner: HWND, take_focus: bool, show: impl FnOnce() -> i32) -> i32 {
	if take_focus {
		bring_to_front(owner);
	}
	let result = show();
	bring_to_front(owner);
	result
}

/// The window that owns `hwnd`; GTK dialogs know their parent already, so
/// the window itself is the best answer shared code can use.
pub fn owner_of(hwnd: HWND) -> HWND {
	hwnd
}

/// Presents `hwnd`'s top-level window so it gets the keyboard again.
pub fn bring_to_front(hwnd: HWND) {
	if hwnd.is_invalid() {
		return;
	}
	unsafe extern "C" {
		fn gtk_widget_get_toplevel(widget: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
		fn gtk_window_present(window: *mut std::ffi::c_void);
	}
	unsafe {
		gtk_window_present(gtk_widget_get_toplevel(hwnd.0));
	}
}

/// No foreground tracking on Linux: notification clicks come back through
/// the single-instance hand-off instead.
pub fn track_foreground() {}

pub fn restore_previous_after_toast() {}
