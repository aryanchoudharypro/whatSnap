//! The apps a call shares when it shares the computer's sound without NVDA.
//! A process loopback leaves out one process tree only, and a call must leave
//! out two (whatSnap, whose call sound would go back to the others, and NVDA),
//! so like WinZapp each app playing sound is taken on its own instead.

use std::collections::{HashMap, HashSet};

use windows::{
	Win32::{
		Foundation::CloseHandle,
		Media::Audio::{
			DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator,
			eRender,
		},
		System::{
			Com::{CLSCTX_ALL, CoCreateInstance},
			Diagnostics::ToolHelp::{
				CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
			},
		},
	},
	core::Interface,
};

/// The processes with sound to share now, each with its parents after it,
/// parents first, so an app is never taken twice through a parent and a child.
/// The caller's thread must have COM.
/// Also gives every process running now, to let go of the apps that quit.
pub(crate) fn playing_apps(own: u32, nvda: u32) -> (Vec<Vec<u32>>, HashSet<u32>) {
	let parents = process_parents();
	(apps_to_share(&session_pids(), &parents, own, nvda), parents.into_keys().collect())
}

fn apps_to_share(sessions: &[u32], parents: &HashMap<u32, u32>, own: u32, nvda: u32) -> Vec<Vec<u32>> {
	let chain = |pid: u32| {
		let mut chain = vec![pid];
		while let Some(&parent) = parents.get(chain.last().unwrap()) {
			// A process id is reused, so a parent can show up again: stop there.
			if parent == 0 || chain.contains(&parent) || chain.len() > 64 {
				break;
			}
			chain.push(parent);
		}
		chain
	};
	// Taking a process takes everything it started, so a process that
	// whatSnap or NVDA runs under (Explorer, say) would bring them in too.
	let ancestors: HashSet<u32> = chain(own).into_iter().chain(chain(nvda)).collect();
	let mut apps: Vec<Vec<u32>> = sessions
		.iter()
		.filter(|&&pid| pid != 0 && !ancestors.contains(&pid))
		.map(|&pid| chain(pid))
		.filter(|chain| !chain.contains(&nvda) && !chain.contains(&own))
		.collect();
	apps.sort_by_key(Vec::len);
	apps.dedup();
	apps
}

/// Every process with an audio session on an output device.
fn session_pids() -> Vec<u32> {
	let mut pids = Vec::new();
	unsafe {
		let Ok(enumerator) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else {
			return pids;
		};
		let Ok(devices) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return pids };
		for i in 0..devices.GetCount().unwrap_or(0) {
			let Ok(manager) = devices.Item(i).and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None))
			else {
				continue;
			};
			let Ok(sessions) = manager.GetSessionEnumerator() else { continue };
			for j in 0..sessions.GetCount().unwrap_or(0) {
				let pid = sessions
					.GetSession(j)
					.and_then(|session| session.cast::<IAudioSessionControl2>())
					.and_then(|session| session.GetProcessId());
				if let Ok(pid) = pid
					&& !pids.contains(&pid)
				{
					pids.push(pid);
				}
			}
		}
	}
	pids
}

fn process_parents() -> HashMap<u32, u32> {
	let mut parents = HashMap::new();
	unsafe {
		let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return parents };
		let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
		let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
		while more {
			parents.insert(entry.th32ProcessID, entry.th32ParentProcessID);
			more = Process32NextW(snapshot, &mut entry).is_ok();
		}
		let _ = CloseHandle(snapshot);
	}
	parents
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn whatsnap_and_everything_nvda_started_are_left_out() {
		// 4 explorer; 10 whatSnap; 20 NVDA with its synth 21; 30 a browser with its audio process 31.
		let parents = HashMap::from([(10, 4), (20, 4), (21, 20), (30, 4), (31, 30)]);
		let apps = apps_to_share(&[0, 10, 21, 31, 20], &parents, 10, 20);
		assert_eq!(apps, vec![vec![31, 30, 4]]);
	}

	#[test]
	fn a_process_whatsnap_or_nvda_runs_under_is_left_out() {
		// Explorer (4) plays a sound, and whatSnap (10) and NVDA (20) run under it.
		let parents = HashMap::from([(10, 4), (20, 4), (30, 4)]);
		assert_eq!(apps_to_share(&[4, 30], &parents, 10, 20), vec![vec![30, 4]]);
		// A process whatSnap started is left out like whatSnap.
		let parents = HashMap::from([(10, 4), (11, 10)]);
		assert!(apps_to_share(&[11], &parents, 10, 20).is_empty());
	}

	#[test]
	fn parents_come_before_their_children() {
		let parents = HashMap::from([(30, 4), (31, 30)]);
		let apps = apps_to_share(&[31, 30], &parents, 10, 20);
		assert_eq!(apps, vec![vec![30, 4], vec![31, 30, 4]]);
	}

	#[test]
	fn a_reused_parent_id_does_not_loop() {
		let parents = HashMap::from([(5, 6), (6, 5)]);
		assert_eq!(apps_to_share(&[5], &parents, 10, 20), vec![vec![5, 6]]);
	}
}
