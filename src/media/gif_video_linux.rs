//! GIF conversion on Linux, through ffmpeg when it's installed.

const MAX_EDGE: u32 = 640;

/// Converts a GIF to an MP4 with ffmpeg. Returns the first frame as a PNG.
pub(crate) fn gif_to_mp4(gif_path: &str, mp4_path: &str) -> crate::error::Result<Vec<u8>> {
	let status = std::process::Command::new("ffmpeg")
		.args(["-y", "-i", gif_path, "-movflags", "+faststart", "-pix_fmt", "yuv420p", mp4_path])
		.stdin(std::process::Stdio::null())
		.stdout(std::process::Stdio::null())
		.stderr(std::process::Stdio::null())
		.status()
		.map_err(|e| crate::error::Error::msg(format!("ffmpeg isn't available to convert this GIF: {e}")))?;
	if !status.success() {
		crate::error::bail!("ffmpeg couldn't convert this GIF");
	}
	crate::media::video_thumbnail::first_frame_png(gif_path)
		.ok_or_else(|| crate::error::err!("GIF has no frames"))
}

/// Scales RGBA pixels to `(dw, dh)` with a plain bilinear blend.
pub(super) fn resize(rgba: Vec<u8>, (sw, sh): (u32, u32), (dw, dh): (u32, u32)) -> Vec<u8> {
	if (sw, sh) == (dw, dh) || sw == 0 || sh == 0 || dw == 0 || dh == 0 {
		return rgba;
	}
	let img = image::RgbaImage::from_raw(sw, sh, rgba).unwrap_or_default();
	image::imageops::resize(&img, dw, dh, image::imageops::FilterType::Triangle).into_raw()
}

pub(crate) fn encoded_size(width: u32, height: u32) -> (u32, u32) {
	let (mut w, mut h) = (width.max(2), height.max(2));
	if w > MAX_EDGE || h > MAX_EDGE {
		if w >= h {
			h = (h * MAX_EDGE / w).max(2);
			w = MAX_EDGE;
		} else {
			w = (w * MAX_EDGE / h).max(2);
			h = MAX_EDGE;
		}
	}
	(w & !1, h & !1)
}
