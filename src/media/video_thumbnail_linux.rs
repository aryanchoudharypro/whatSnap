//! The first frame of a video on Linux, through ffmpeg when it's installed.

pub(crate) fn first_frame_png(path: &str) -> Option<Vec<u8>> {
	let out = std::process::Command::new("ffmpeg")
		.args(["-i", path, "-frames:v", "1", "-f", "image2pipe", "-vcodec", "png", "-"])
		.stdin(std::process::Stdio::null())
		.stderr(std::process::Stdio::null())
		.output()
		.ok()?;
	if !out.status.success() || out.stdout.is_empty() {
		return None;
	}
	// Re-encode through the shared thumbnail path so previews stay small.
	let img = image::load_from_memory(&out.stdout).ok()?;
	Some(thumbnail_png(img.width(), img.height(), img.to_rgba8().into_raw()))
}

// Only a preview travels in JSON. Even incompressible RGBA at this size
// stays comfortably below the backend's 1 MiB command limit after base64.
pub(super) fn thumbnail_png(width: u32, height: u32, rgba: Vec<u8>) -> Vec<u8> {
	let edge = width.max(height).max(1);
	let size = if edge > 256 {
		((width as u64 * 256 / edge as u64).max(1) as u32, (height as u64 * 256 / edge as u64).max(1) as u32)
	} else {
		(width, height)
	};
	let rgba = crate::media::gif_video::resize(rgba, (width, height), size);
	crate::media::png::encode_rgba(size.0, size.1, &rgba)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn large_noisy_preview_fits_in_ipc_command() {
		let mut seed = 42u32;
		let rgba: Vec<u8> = (0..1024 * 768 * 4)
			.map(|_| {
				seed ^= seed << 13;
				seed ^= seed >> 17;
				seed ^= seed << 5;
				seed as u8
			})
			.collect();
		let png = thumbnail_png(1024, 768, rgba);
		assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 256);
		assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 192);
		assert!(crate::util::base64(&png).len() < 400_000);
	}
}
