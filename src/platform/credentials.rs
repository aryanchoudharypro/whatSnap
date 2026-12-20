//! Secrets that mustn't sit in settings.json, kept in Windows Credential
//! Manager for the current user instead: today only the API key of the voice
//! message transcription service. A settings backup (Settings > General) then
//! never contains it, and Windows protects it with the user's logon.

/// The Credential Manager entry for the transcription service's API key.
pub const TRANSCRIPTION_API_KEY: &str = "whatSnap/transcription-api-key";

#[cfg(target_os = "windows")]
mod imp {
	use windows::{
		Win32::Security::Credentials::{
			CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW, CredWriteW,
		},
		core::{HSTRING, PWSTR},
	};

	pub fn read(target: &str) -> Option<String> {
		let target = HSTRING::from(target);
		let mut credential: *mut CREDENTIALW = std::ptr::null_mut();
		unsafe { CredReadW(&target, CRED_TYPE_GENERIC, None, &mut credential) }.ok()?;
		// SAFETY: CredReadW succeeded, so `credential` points at a credential
		// Windows allocated, whose blob is CredentialBlobSize bytes long. It
		// is freed once copied.
		let secret = unsafe {
			let c = &*credential;
			let blob = if c.CredentialBlob.is_null() {
				&[][..]
			} else {
				std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize)
			};
			let secret = String::from_utf8_lossy(blob).into_owned();
			CredFree(credential as *const _);
			secret
		};
		(!secret.is_empty()).then_some(secret)
	}

	pub fn write(target: &str, secret: &str) -> windows::core::Result<()> {
		let mut target: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
		let mut user: Vec<u16> = "whatSnap".encode_utf16().chain(std::iter::once(0)).collect();
		let mut blob = secret.as_bytes().to_vec();
		let credential = CREDENTIALW {
			Type: CRED_TYPE_GENERIC,
			TargetName: PWSTR(target.as_mut_ptr()),
			UserName: PWSTR(user.as_mut_ptr()),
			CredentialBlobSize: blob.len() as u32,
			CredentialBlob: blob.as_mut_ptr(),
			Persist: CRED_PERSIST_LOCAL_MACHINE,
			..Default::default()
		};
		// SAFETY: every pointer in `credential` points into a buffer that
		// lives until the call returns; CredWriteW copies what it keeps.
		unsafe { CredWriteW(&credential, 0) }
	}

	pub fn delete(target: &str) {
		let target = HSTRING::from(target);
		// Nothing stored is already the result asked for.
		let _ = unsafe { CredDeleteW(&target, CRED_TYPE_GENERIC, None) };
	}
}

#[cfg(not(target_os = "windows"))]
mod imp {
	use std::{io::Write, os::unix::fs::OpenOptionsExt, path::PathBuf};

	/// A file only this user can read, beside the database key the backend
	/// keeps the same way.
	fn file(target: &str) -> PathBuf {
		crate::platform::paths::app_data_dir().join(target.replace('/', "-"))
	}

	pub fn read(target: &str) -> Option<String> {
		std::fs::read_to_string(file(target)).ok().filter(|secret| !secret.is_empty())
	}

	pub fn write(target: &str, secret: &str) -> std::io::Result<()> {
		let _ = std::fs::remove_file(file(target));
		std::fs::OpenOptions::new()
			.write(true)
			.create_new(true)
			.mode(0o600)
			.open(file(target))?
			.write_all(secret.as_bytes())
	}

	pub fn delete(target: &str) {
		let _ = std::fs::remove_file(file(target));
	}
}

/// The secret stored under `target`, if there is one.
pub fn read_secret(target: &str) -> Option<String> {
	imp::read(target)
}

/// Stores `secret` under `target`, or removes the entry when it's empty.
/// Returns whether that worked, after logging why it didn't.
pub fn store_secret(target: &str, secret: &str) -> bool {
	let secret = secret.trim();
	if secret.is_empty() {
		imp::delete(target);
		return true;
	}
	match imp::write(target, secret) {
		Ok(()) => true,
		Err(e) => {
			eprintln!("[LOG UI] Couldn't store {target} in Credential Manager: {e:?}");
			false
		}
	}
}
