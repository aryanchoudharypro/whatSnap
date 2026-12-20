//! Linux stub: Windows Graphics Capture is a Windows API; there is no
//! Linux counterpart in this port and screen sharing is off on Linux
//! (see LINUX_PORT_PLAN.md). Only the Windows `screen_capture.rs`
//! constructs these types, and it is itself stubbed on Linux, so the
//! handle payloads of the Windows enum (`HWND`/`HMONITOR`) are plain
//! `isize` here - no external caller ever builds a `WgcTarget`.

pub(crate) enum WgcTarget {
	Window(isize),
	Monitor(isize),
}

pub(crate) struct WgcCapture {
	/// The newest picture, BGRA top-down, `width` x `height`; always
	/// empty on Linux.
	pub(crate) pixels: Vec<u8>,
	pub(crate) width: usize,
	pub(crate) height: usize,
}

impl WgcCapture {
	pub(crate) fn new(_target: WgcTarget) -> crate::error::Result<Self> {
		Err(crate::error::err!("Windows Graphics Capture isn't available on Linux"))
	}

	/// Ok(false) on Windows means nothing new; on Linux there is never a
	/// frame, but construction already failed, so this is unreachable in
	/// practice and reports the same gap.
	pub(crate) fn update(&mut self) -> crate::error::Result<bool> {
		Err(crate::error::err!("Windows Graphics Capture isn't available on Linux"))
	}
}
