//! Linux stub: video calls are off on Linux (see LINUX_PORT_PLAN.md), so
//! no receiver thread runs and no picture ever arrives. `start_peer_video`
//! still hands out a session id and dropping the handle still posts
//! `PeerVideoEvent::Ended`, exactly as the Windows receiver does, so the
//! call window's show/hide logic in ui_commands/calls.rs is unchanged.
//!
//! The Windows file's `Decoder`, `Nv12Picture` and `to_rgba` are used
//! only inside that file, so they are not reproduced here.

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU64, Ordering},
};

use crate::ui::wake::UiCommandSender;

/// One decoded picture, upright, as RGBA.
pub(crate) struct PeerPicture {
	pub(crate) width: u32,
	pub(crate) height: u32,
	pub(crate) rgba: Vec<u8>,
}

/// What the call window hears about the peer's video.
#[derive(Clone, Copy)]
pub enum PeerVideoEvent {
	/// A new picture is waiting in `take_picture`.
	Picture,
	/// No picture for a while: hide the video.
	Stopped,
	/// The call's video receiver is gone: hide the video for good.
	Ended(u64),
}

/// The newest picture of receiver `session`, if the window hasn't taken
/// it. Always `None` on Linux: no picture ever arrives.
pub(crate) fn take_picture(_session: u64) -> Option<PeerPicture> {
	None
}

pub(crate) fn log_line(msg: &str) {
	crate::calls::video_send::log_line(&format!("[receive] {msg}"));
}

/// The receiving side of a call's video, from `call_connected` until the
/// call ends. Dropping it hides the video, as on Windows.
pub(crate) struct PeerVideo {
	pub(crate) session: u64,
	stop: Arc<AtomicBool>,
	ui_tx: UiCommandSender,
}

impl Drop for PeerVideo {
	fn drop(&mut self) {
		self.stop.store(true, Ordering::SeqCst);
		let _ = self.ui_tx.send(crate::UiCommand::PeerVideo(PeerVideoEvent::Ended(self.session)));
	}
}

pub(crate) fn start_peer_video(_port: u16, ui_tx: UiCommandSender) -> PeerVideo {
	static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
	let session = NEXT_SESSION.fetch_add(1, Ordering::SeqCst);
	log_line("peer video not started on Linux (video calls are off)");
	PeerVideo { session, stop: Arc::new(AtomicBool::new(false)), ui_tx }
}
