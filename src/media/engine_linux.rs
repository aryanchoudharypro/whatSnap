//! Video playback on Linux goes through GStreamer (see `super::gstreamer`);
//! until that lands, opening a video reports the gap instead of crashing,
//! and the rest of the player UI works as it does for a failed file.

pub(crate) struct Changes {
	pub(crate) loaded: bool,
	pub(crate) ended: bool,
	pub(crate) error: Option<&'static str>,
}

pub(crate) struct MediaEngine;

impl MediaEngine {
	pub(crate) fn open(_hwnd: *mut std::ffi::c_void, _path: &str) -> crate::error::Result<Self> {
		Err(crate::error::Error::msg(crate::i18n::tr("Video playback isn't available on Linux yet.")))
	}

	pub(crate) fn take_reports(&self) -> Changes {
		Changes { loaded: false, ended: false, error: None }
	}

	pub(crate) fn play(&self) {}

	pub(crate) fn pause(&self) {}

	pub(crate) fn is_paused(&self) -> bool {
		true
	}

	pub(crate) fn is_ended(&self) -> bool {
		true
	}

	pub(crate) fn position(&self) -> f64 {
		0.0
	}

	pub(crate) fn duration(&self) -> f64 {
		0.0
	}

	pub(crate) fn seek(&self, _seconds: f64) {}

	pub(crate) fn set_volume(&self, _volume: f64) {}

	pub(crate) fn is_muted(&self) -> bool {
		false
	}

	pub(crate) fn set_muted(&self, _muted: bool) {}

	pub(crate) fn set_rate(&self, _rate: f64) {}

	pub(crate) fn fit_to_window(&self) {}
}
