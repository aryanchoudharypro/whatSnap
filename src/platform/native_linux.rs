//! The few native calls shared code needs, behind one name on each system.

/// A window handle: on Linux the GtkWidget pointer wxWidgets hands back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HWND(pub *mut std::ffi::c_void);

impl HWND {
	pub fn is_invalid(&self) -> bool {
		self.0.is_null()
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beep {
	Default,
	Warning,
	Error,
	Info,
}

pub fn beep(_kind: Beep) {
	wxdragon::utils::bell();
}
