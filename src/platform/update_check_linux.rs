//! Keep RPM updates in DNF. Portable archives are downloaded by the user, never executed here.
use std::{
	os::unix::fs::MetadataExt,
	process::Command,
	sync::atomic::{AtomicBool, Ordering},
};

use wxdragon::prelude::*;

use crate::{UiCommand, i18n, ui::wake::UiCommandSender};

const PACKAGE: &str = "serrebi-whatsnap";
const DNF: &str = "/usr/bin/dnf5";
const REQUIRE_REPO: &str = "--setopt=serrebios.skip_if_unavailable=False";
static BUSY: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
	Current,
	Rpm,
	Portable(String),
	Unmanaged,
	Failed,
	Installed,
	InstallFailed,
}

fn system(program: &str) -> Command {
	let mut command = Command::new(program);
	// The portable launcher prepends bundled libraries that are incompatible with system tools.
	command.env_remove("LD_LIBRARY_PATH");
	command
}

fn dnf_result(code: Option<i32>) -> Outcome {
	match code {
		Some(100) => Outcome::Rpm,
		Some(0) => Outcome::Current,
		_ => Outcome::Failed,
	}
}

fn version(tag: &str) -> Option<[u32; 3]> {
	let mut parts = tag.strip_prefix("linux-v")?.split('.');
	let numbers = [parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?];
	parts.next().is_none().then_some(numbers)
}

fn portable(current: &str, release: &serde_json::Value) -> Outcome {
	let Some(tag) = release["tag_name"].as_str() else { return Outcome::Failed };
	let (Some(old), Some(new)) = (version(current), version(tag)) else { return Outcome::Failed };
	let asset = format!("whatSnap-linux-{}.tar.gz", std::env::consts::ARCH);
	if !release["assets"].as_array().is_some_and(|files| files.iter().any(|file| file["name"] == asset)) {
		return Outcome::Failed;
	}
	if new > old { Outcome::Portable(tag.to_owned()) } else { Outcome::Current }
}

fn check() -> Outcome {
	let Ok(exe) = std::env::current_exe() else { return Outcome::Failed };
	if exe.starts_with("/opt/whatsnap") {
		let owner = system("/usr/bin/rpm").args(["-qf", "--qf", "%{NAME}"]).arg(exe).output();
		if !owner.is_ok_and(|o| o.status.success() && o.stdout == PACKAGE.as_bytes()) {
			return Outcome::Failed;
		}
		// Each user has a separate metadata keyring. Without -y a first check silently skips the signed repo.
		let status =
			system(DNF).args(["-y", "--refresh", "--repo=serrebios", REQUIRE_REPO, "check-upgrade", PACKAGE]).output();
		return dnf_result(status.ok().and_then(|o| o.status.code()));
	}
	let (Some(repo), Some(current)) = (option_env!("WHATSNAP_LINUX_REPO"), option_env!("WHATSNAP_LINUX_TAG")) else {
		return Outcome::Unmanaged;
	};
	let url = format!("https://api.github.com/repos/{repo}/releases/latest");
	let response = system("/usr/bin/curl").args(["-q", "-fsS", "--max-time", "20", &url]).output();
	match response.ok().filter(|o| o.status.success()).and_then(|o| serde_json::from_slice(&o.stdout).ok()) {
		Some(release) => portable(current, &release),
		None => Outcome::Failed,
	}
}

pub fn run(_: &Frame, tx: &UiCommandSender, automatic: bool) {
	if BUSY.swap(true, Ordering::SeqCst) {
		return;
	}
	let tx = tx.clone();
	crate::util::spawn_named("Linux update check", move || {
		let result = check();
		BUSY.store(false, Ordering::SeqCst);
		if !automatic || matches!(result, Outcome::Rpm | Outcome::Portable(_)) {
			let _ = tx.send(UiCommand::LinuxUpdate(result));
		}
	});
}

/// `(device, inode)` of a path, following symlinks. `/proc/self/exe` keeps
/// answering for a deleted file, so after DNF replaces the executable the
/// running copy and the file on disk stop naming the same inode.
fn identity(path: &std::path::Path) -> Option<(u64, u64)> {
	std::fs::metadata(path).ok().map(|m| (m.dev(), m.ino()))
}

fn replaced(running: Option<(u64, u64)>, on_disk: Option<(u64, u64)>) -> bool {
	matches!((running, on_disk), (Some(a), Some(b)) if a != b)
}

fn binary_replaced() -> bool {
	let Ok(exe) = std::env::current_exe() else { return false };
	replaced(identity(std::path::Path::new("/proc/self/exe")), identity(&exe))
}

/// Asks the UI to restart onto the new binary every so often until it does.
/// The UI side defers while a call, a recording, or unsent text is in
/// flight, so a DNF upgrade never cuts those off.
pub fn watch_running_binary(tx: UiCommandSender) {
	crate::util::spawn_named("replaced binary watch", move || loop {
		std::thread::sleep(std::time::Duration::from_secs(20));
		if binary_replaced() {
			let _ = tx.send(UiCommand::BinaryReplaced);
		}
	});
}

pub fn notify_if_available(tx: &UiCommandSender) {
	let tx = tx.clone();
	crate::util::spawn_named("Linux tray update check", move || {
		if matches!(check(), Outcome::Rpm | Outcome::Portable(_)) {
			let _ = tx.send(UiCommand::UpdateAvailableInTray(String::new()));
		}
	});
}

pub fn show(frame: &Frame, tx: &UiCommandSender, result: Outcome) {
	let message = match &result {
		Outcome::Current => i18n::tr("No whatSnap update is available.").to_owned(),
		Outcome::Rpm => {
			i18n::tr("A whatSnap update is available. Install it with DNF now? You may be asked to authenticate.")
				.to_owned()
		}
		Outcome::Portable(tag) => {
			i18n::tr_fmt("whatSnap {} is available. Open the Linux release page to download the archive?", &[tag])
		}
		Outcome::Unmanaged => i18n::tr("Update this build from the source you installed it from.").to_owned(),
		Outcome::Failed => {
			i18n::tr("Could not check for Linux updates. Check your connection or package manager and try again.")
				.to_owned()
		}
		Outcome::Installed => {
			i18n::tr("DNF finished. whatSnap will restart automatically to use the updated files.").to_owned()
		}
		Outcome::InstallFailed => {
			i18n::tr("The update was canceled or failed. You can retry in your system package manager.").to_owned()
		}
	};
	let style = if matches!(result, Outcome::Rpm | Outcome::Portable(_)) {
		MessageDialogStyle::YesNo | MessageDialogStyle::NoDefault | MessageDialogStyle::IconQuestion
	} else {
		MessageDialogStyle::OK | MessageDialogStyle::IconInformation
	};
	if MessageDialog::builder(frame, &message, i18n::tr("whatSnap updates")).with_style(style).build().show_modal()
		!= wxdragon::id::ID_YES
	{
		return;
	}
	match result {
		Outcome::Rpm if !BUSY.swap(true, Ordering::SeqCst) => {
			let tx = tx.clone();
			crate::util::spawn_named("DNF update", move || {
				let status =
					system("/usr/bin/pkexec").args([DNF, "--refresh", "-y", REQUIRE_REPO, "upgrade", PACKAGE]).status();
				let result =
					if status.is_ok_and(|s| s.success()) { Outcome::Installed } else { Outcome::InstallFailed };
				BUSY.store(false, Ordering::SeqCst);
				let _ = tx.send(UiCommand::LinuxUpdate(result));
			});
		}
		Outcome::Portable(tag) => {
			if let Some(repo) = option_env!("WHATSNAP_LINUX_REPO") {
				crate::platform::shell_open::open_url(&format!("https://github.com/{repo}/releases/tag/{tag}"));
			}
		}
		_ => {}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn dnf_only_offers_an_upgrade_on_exit_100() {
		assert_eq!(dnf_result(Some(100)), Outcome::Rpm);
		assert_eq!(dnf_result(Some(0)), Outcome::Current);
		assert_eq!(dnf_result(Some(1)), Outcome::Failed);
		assert_eq!(dnf_result(None), Outcome::Failed);
	}

	#[test]
	fn replaced_only_when_both_inodes_known_and_different() {
		assert!(replaced(Some((1, 10)), Some((1, 11))));
		assert!(!replaced(Some((1, 10)), Some((1, 10))));
		assert!(replaced(Some((1, 10)), Some((2, 10))));
		assert!(!replaced(None, Some((1, 10))));
		assert!(!replaced(Some((1, 10)), None));
		assert!(!replaced(None, None));
	}

	#[test]
	fn portable_requires_a_newer_linux_tag_and_matching_asset() {
		let mut release = serde_json::json!({"tag_name":"linux-v0.2.10","assets":[{"name":"whatSnap_setup.exe"}]});
		assert_eq!(portable("linux-v0.2.9", &release), Outcome::Failed);
		release["assets"][0]["name"] = format!("whatSnap-linux-{}.tar.gz", std::env::consts::ARCH).into();
		assert_eq!(portable("linux-v0.2.9", &release), Outcome::Portable("linux-v0.2.10".into()));
		assert_eq!(portable("linux-v0.2.10", &release), Outcome::Current);
		assert_eq!(portable("linux-v0.3.0", &release), Outcome::Current);
		release["tag_name"] = "latest".into();
		assert_eq!(portable("linux-v0.2.9", &release), Outcome::Failed);
	}
}
