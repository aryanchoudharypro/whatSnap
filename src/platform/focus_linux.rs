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

/// Whether the user is in whatSnap: any window of ours has the keyboard, a
/// dialog or the call window as much as the main one.
pub fn in_front() -> bool {
	use std::ffi::{c_int, c_void};
	#[repr(C)]
	struct GList {
		data: *mut c_void,
		next: *mut GList,
		prev: *mut GList,
	}
	unsafe extern "C" {
		fn gtk_window_list_toplevels() -> *mut GList;
		fn gtk_window_is_active(window: *mut c_void) -> c_int;
		fn g_list_free(list: *mut GList);
	}
	unsafe {
		let list = gtk_window_list_toplevels();
		let mut node = list;
		let mut active = false;
		while !node.is_null() && !active {
			active = gtk_window_is_active((*node).data) != 0;
			node = (*node).next;
		}
		g_list_free(list);
		active
	}
}

/// No foreground tracking on Linux: notification clicks come back through
/// the single-instance hand-off instead.
pub fn track_foreground() {}

pub fn restore_previous_after_toast() {}
