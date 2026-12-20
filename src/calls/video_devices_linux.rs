//! Linux stub: video calls are off on Linux (see LINUX_PORT_PLAN.md), so
//! there are no cameras to enumerate. Settings and the call window still
//! list camera names through here and simply get an empty list.
//!
//! The Windows file's Media Foundation helpers
//! (`read_allocated_string`, `enum_video_capture_activates`) are used only
//! by the Windows `video_send.rs`, which is itself stubbed on Linux, so
//! they are not reproduced here.

pub struct CameraDevice {
	pub name: String,
	pub symbolic_link: String,
}

pub fn list_cameras() -> Vec<CameraDevice> {
	Vec::new()
}

pub fn camera_names() -> Vec<String> {
	Vec::new()
}

pub fn resolve_camera_symbolic_link(_name: Option<&str>) -> Option<String> {
	None
}
