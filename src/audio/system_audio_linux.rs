//! Sharing the computer's sound into a call. `SystemMix` (the ducking
//! mixer for the shared sound) is pure and identical to Windows. Capture
//! itself is Windows process loopback; on Linux there is no capture, so
//! `start` reports the failure the same way a failed first Windows
//! session does, and the UI turns sharing back off with its usual
//! announcement (see `ui_commands::calls::system_audio_failed`).

use std::{
	collections::VecDeque,
	sync::{
		Arc, Mutex,
		atomic::{AtomicBool, Ordering},
	},
};

use crate::{UiCommand, ui::wake::UiCommandSender};

/// Frames (left and right at 16 kHz) that must be waiting before the shared
/// sound is mixed in, and the most kept waiting.
const MIX_PRIME: usize = 960;
const MIX_MAX: usize = 4000;
const MIX_GAIN: f32 = 0.7;
/// While you talk the shared sound is turned down to this share of its level,
/// like WhatsApp's ducking mixer for screen sharing sound
/// (wa_audio_ducking_mixer.cc in the WA Web voip wasm), so you're heard over it.
const DUCKED: f32 = 0.4;
/// Voice louder than this (about -32 dBFS) counts as talking.
const DUCK_THRESHOLD: f32 = 0.025;
/// The voice level follower at 16 kHz: rises in about 5 ms, falls in 100 ms.
const LEVEL_ATTACK: f32 = 1.0 / 80.0;
const LEVEL_RELEASE: f32 = 1.0 / 1600.0;
/// The shared sound goes down in about 30 ms and back up over half a second.
const DUCK_DOWN: f32 = 1.0 / 480.0;
const DUCK_UP: f32 = 1.0 / 8000.0;

pub(crate) struct SystemMix {
	queue: VecDeque<[f32; 2]>,
	primed: bool,
	/// How loud the voice is, followed sample by sample.
	level: f32,
	/// The ducking gain now: 1 untouched, DUCKED while talking.
	duck: f32,
}

impl Default for SystemMix {
	fn default() -> Self {
		Self { queue: VecDeque::new(), primed: false, level: 0.0, duck: 1.0 }
	}
}

impl SystemMix {
	/// Adds interleaved left/right samples at 16 kHz.
	pub(crate) fn push(&mut self, samples: &[f32]) {
		self.queue.extend(samples.chunks_exact(2).map(|pair| [pair[0], pair[1]]));
		if self.queue.len() > MIX_MAX {
			let excess = self.queue.len() - MIX_PRIME;
			self.queue.drain(..excess);
		}
	}

	/// Whether shared sound is flowing (also while it's silent: Windows hands
	/// over silence while nothing plays).
	pub(crate) fn sharing(&self) -> bool {
		self.primed
	}

	/// The shared sound to add to this voice sample, left and right, already
	/// at its mixing level. `duck` turns it down while the voice talks.
	pub(crate) fn next(&mut self, voice: f32, duck: bool) -> [f32; 2] {
		let loud = voice.abs();
		self.level += (loud - self.level) * if loud > self.level { LEVEL_ATTACK } else { LEVEL_RELEASE };
		let target = if duck && self.level > DUCK_THRESHOLD { DUCKED } else { 1.0 };
		self.duck += (target - self.duck) * if target < self.duck { DUCK_DOWN } else { DUCK_UP };
		if !self.primed {
			if self.queue.len() < MIX_PRIME {
				return [0.0; 2];
			}
			self.primed = true;
		}
		match self.queue.pop_front() {
			Some([left, right]) => {
				let gain = MIX_GAIN * self.duck;
				[left * gain, right * gain]
			}
			None => {
				self.primed = false;
				[0.0; 2]
			}
		}
	}

	pub(crate) fn clear(&mut self) {
		self.queue.clear();
		self.primed = false;
	}
}

pub(crate) struct SystemAudioCapture {
	stop: Arc<AtomicBool>,
}

impl Drop for SystemAudioCapture {
	fn drop(&mut self) {
		self.stop.store(true, Ordering::Relaxed);
	}
}

pub(crate) fn start(_mix: Arc<Mutex<SystemMix>>, ui_tx: UiCommandSender) -> SystemAudioCapture {
	let _ = ui_tx
		.send(UiCommand::SystemAudioFailed("Sharing your computer's sound isn't available on Linux yet".to_string()));
	SystemAudioCapture { stop: Arc::new(AtomicBool::new(false)) }
}

#[cfg(test)]
mod tests {
	use super::*;

	fn stereo(left: f32, right: f32, frames: usize) -> Vec<f32> {
		std::iter::repeat_n([left, right], frames).flatten().collect()
	}

	#[test]
	fn mixing_waits_for_a_primed_queue_then_adds_the_sound() {
		let mut mix = SystemMix::default();
		mix.push(&stereo(0.5, 0.25, MIX_PRIME - 1));
		assert_eq!(mix.next(0.0, true), [0.0; 2], "mixed before the queue was primed");
		mix.push(&stereo(0.5, 0.25, 1));
		let [left, right] = mix.next(0.0, true);
		assert!((left - 0.5 * MIX_GAIN).abs() < 1e-6);
		assert!((right - 0.25 * MIX_GAIN).abs() < 1e-6);
		assert!(mix.sharing());
	}

	#[test]
	fn running_dry_waits_to_prime_again() {
		let mut mix = SystemMix::default();
		mix.push(&stereo(0.5, 0.5, MIX_PRIME));
		for _ in 0..MIX_PRIME {
			mix.next(0.0, true);
		}
		assert_eq!(mix.next(0.2, true), [0.0; 2]);
		assert!(!mix.sharing());
		mix.push(&stereo(0.5, 0.5, 10));
		assert_eq!(mix.next(0.2, true), [0.0; 2], "mixed a few late samples before priming again");
	}

	#[test]
	fn a_queue_running_ahead_drops_its_oldest_sound() {
		let mut mix = SystemMix::default();
		mix.push(&stereo(0.1, 0.1, MIX_MAX));
		mix.push(&stereo(0.9, 0.8, 1));
		assert_eq!(mix.queue.len(), MIX_PRIME);
		assert_eq!(mix.queue.back(), Some(&[0.9, 0.8]));
	}

	#[test]
	fn talking_ducks_the_shared_sound_and_it_comes_back_after() {
		let mut mix = SystemMix::default();
		mix.push(&stereo(0.5, 0.5, MIX_MAX));
		let full = mix.next(0.0, true)[0];
		// 100 ms of a 200 Hz voice at about -12 dBFS.
		let mut ducked = full;
		for i in 0..1600 {
			mix.push(&stereo(0.5, 0.5, 1));
			let voice = 0.25 * (2.0 * std::f32::consts::PI * 200.0 * i as f32 / 16000.0).sin();
			ducked = mix.next(voice, true)[0];
		}
		assert!(ducked < full * (DUCKED + 0.05), "not ducked while talking: {ducked} against {full}");
		// A second of quiet brings it back.
		let mut after = ducked;
		for _ in 0..16000 {
			mix.push(&stereo(0.5, 0.5, 1));
			after = mix.next(0.0, true)[0];
		}
		assert!(after > full * 0.8, "still ducked a second after talking: {after} against {full}");
	}

	#[test]
	fn without_ducking_talking_leaves_the_sound_alone() {
		let mut mix = SystemMix::default();
		mix.push(&stereo(0.5, 0.5, MIX_MAX));
		let full = mix.next(0.0, false)[0];
		let mut level = full;
		for _ in 0..1600 {
			mix.push(&stereo(0.5, 0.5, 1));
			level = mix.next(0.3, false)[0];
		}
		assert_eq!(level, full);
	}
}
