//! The computer's sound recorded into a voice message along with the
//! microphone, like WinZapp's "record microphone and computer audio". Two
//! process loopbacks: everything but NVDA, and NVDA alone, so each has its
//! own volume. Without NVDA running, one loopback takes everything but
//! whatSnap. Nothing here runs unless such a recording is going on.

use std::sync::{
	Arc, Mutex,
	atomic::{AtomicBool, AtomicU32, Ordering},
};

use windows::{
	Win32::{
		Foundation::CloseHandle,
		System::{
			ProcessStatus::EnumProcesses,
			Threading::{
				GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
				QueryFullProcessImageNameW,
			},
		},
	},
	core::PWSTR,
};

use crate::audio::system_audio::{Loopback, SystemAudioCapture, SystemMix, start_raw};

/// The three volumes, in percent: the microphone, the computer, NVDA.
#[derive(Clone, Copy)]
pub enum Gain {
	Mic = 0,
	Computer = 1,
	Nvda = 2,
}

/// While true, whatSnap plays none of its own sounds: the computer loopback
/// would record them into the message.
pub(crate) static RECORDING_COMPUTER_SOUND: AtomicBool = AtomicBool::new(false);

pub(crate) struct ComputerSound {
	gains: [AtomicU32; 3],
	computer: Arc<Mutex<SystemMix>>,
	nvda: Option<Arc<Mutex<SystemMix>>>,
	_captures: Vec<SystemAudioCapture>,
}

impl ComputerSound {
	/// Opens the loopbacks; `on_fail` hears why one couldn't open.
	pub(crate) fn start(gains: [u8; 3], on_fail: impl Fn(String) + Clone + Send + 'static) -> Self {
		let nvda_pid = find_nvda();
		let computer: Arc<Mutex<SystemMix>> = Arc::default();
		let everything_else = Loopback::AllBut(nvda_pid.unwrap_or_else(|| unsafe { GetCurrentProcessId() }));
		let mut captures = vec![start_raw(everything_else, Arc::clone(&computer), on_fail.clone())];
		let nvda = nvda_pid.map(|pid| {
			let nvda: Arc<Mutex<SystemMix>> = Arc::default();
			captures.push(start_raw(Loopback::Only(pid), Arc::clone(&nvda), on_fail));
			nvda
		});
		RECORDING_COMPUTER_SOUND.store(true, Ordering::Relaxed);
		Self { gains: gains.map(|g| AtomicU32::new(g.into())), computer, nvda, _captures: captures }
	}

	pub(crate) fn has_nvda(&self) -> bool {
		self.nvda.is_some()
	}

	pub(crate) fn set_gain(&self, which: Gain, percent: u8) {
		self.gains[which as usize].store(percent.into(), Ordering::Relaxed);
	}

	/// Drops what queued up while nothing was recorded (a pause, the preview).
	pub(crate) fn clear(&self) {
		self.computer.lock().unwrap().clear();
		if let Some(nvda) = &self.nvda {
			nvda.lock().unwrap().clear();
		}
	}

	/// Turns the microphone's `frames` into the recorded mix.
	pub(crate) fn mix(&self, frames: &mut [[f32; 2]]) {
		let gain = |which: Gain| self.gains[which as usize].load(Ordering::Relaxed) as f32 / 100.0;
		let mut computer = self.computer.lock().unwrap();
		let mut nvda = self.nvda.as_ref().map(|n| n.lock().unwrap());
		let mut sources: Vec<(&mut SystemMix, f32)> = vec![(&mut computer, gain(Gain::Computer))];
		if let Some(nvda) = nvda.as_deref_mut() {
			sources.push((nvda, gain(Gain::Nvda)));
		}
		mix_into(frames, gain(Gain::Mic), &mut sources);
	}
}

impl Drop for ComputerSound {
	fn drop(&mut self) {
		RECORDING_COMPUTER_SOUND.store(false, Ordering::Relaxed);
	}
}

fn mix_into(frames: &mut [[f32; 2]], mic: f32, sources: &mut [(&mut SystemMix, f32)]) {
	for frame in frames {
		frame[0] *= mic;
		frame[1] *= mic;
		for (source, gain) in sources.iter_mut() {
			let [left, right] = source.pop();
			frame[0] += left * *gain;
			frame[1] += right * *gain;
		}
	}
}

/// The process id of a running NVDA.
fn find_nvda() -> Option<u32> {
	let mut pids = vec![0u32; 4096];
	let mut bytes = 0u32;
	unsafe { EnumProcesses(pids.as_mut_ptr(), (pids.len() * 4) as u32, &mut bytes) }.ok()?;
	pids.truncate(bytes as usize / 4);
	pids.into_iter().find(|&pid| {
		let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
			return false;
		};
		let mut path = [0u16; 1024];
		let mut len = path.len() as u32;
		let named =
			unsafe { QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len) }
				.is_ok();
		let _ = unsafe { CloseHandle(handle) };
		named && is_nvda(&String::from_utf16_lossy(&path[..len as usize]))
	})
}

fn is_nvda(path: &str) -> bool {
	path.rsplit(['\\', '/']).next().is_some_and(|name| name.eq_ignore_ascii_case("nvda.exe"))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn primed(left: f32, right: f32) -> SystemMix {
		let mut mix = SystemMix::default();
		mix.push(&std::iter::repeat_n([left, right], 4000).flatten().collect::<Vec<_>>());
		mix
	}

	#[test]
	fn mix_adds_sources_with_their_gains() {
		let mut computer = primed(0.4, 0.2);
		let mut nvda = primed(0.1, 0.1);
		let mut frames = [[0.5, 0.5]; 3];
		mix_into(&mut frames, 0.5, &mut [(&mut computer, 0.5), (&mut nvda, 0.0)]);
		for [left, right] in frames {
			assert!((left - (0.25 + 0.2)).abs() < 1e-6, "{left}");
			assert!((right - (0.25 + 0.1)).abs() < 1e-6, "{right}");
		}
	}

	#[test]
	fn missing_source_frames_are_silence() {
		let mut empty = SystemMix::default();
		let mut frames = [[0.3, -0.3]; 2];
		mix_into(&mut frames, 1.0, &mut [(&mut empty, 1.0)]);
		assert_eq!(frames, [[0.3, -0.3]; 2]);
	}

	#[test]
	fn nvda_is_found_by_its_file_name() {
		assert!(is_nvda(r"C:\Program Files (x86)\NVDA\nvda.exe"));
		assert!(is_nvda("NVDA.EXE"));
		assert!(!is_nvda(r"C:\NVDA\nvda_slave.exe"));
	}
}
