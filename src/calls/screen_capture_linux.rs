//! Linux stub: screen sharing is off on Linux (see LINUX_PORT_PLAN.md),
//! so there is nothing to offer in the share picker and nothing to
//! capture. The pure pixel helpers are copied verbatim from the Windows
//! file - they have no platform dependencies and the Windows
//! `video_send.rs` uses them, so any future Linux sender gets the same
//! conversions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareTarget {
	Monitor { left: i32, top: i32, width: i32, height: i32 },
	Window(isize),
}

#[derive(Debug, Clone)]
pub struct ShareChoice {
	pub target: ShareTarget,
	pub label: String,
	pub window_title: Option<String>,
}

/// Nothing can be shared on Linux yet, so the picker gets an empty list.
pub fn share_choices() -> Vec<ShareChoice> {
	Vec::new()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placement {
	pub(crate) x: i32,
	pub(crate) y: i32,
	pub(crate) width: i32,
	pub(crate) height: i32,
}

pub(crate) fn fit(screen_w: i32, screen_h: i32, frame_w: i32, frame_h: i32) -> Placement {
	if screen_w <= 0 || screen_h <= 0 {
		return Placement { x: 0, y: 0, width: frame_w, height: frame_h };
	}
	let (width, height) = if screen_w as i64 * frame_h as i64 >= screen_h as i64 * frame_w as i64 {
		(frame_w, (screen_h as i64 * frame_w as i64 / screen_w as i64) as i32)
	} else {
		((screen_w as i64 * frame_h as i64 / screen_h as i64) as i32, frame_h)
	};
	let width = (width & !1).clamp(2, frame_w);
	let height = (height & !1).clamp(2, frame_h);
	Placement { x: ((frame_w - width) / 2) & !1, y: ((frame_h - height) / 2) & !1, width, height }
}

pub(crate) fn bgra_to_nv12(bgra: &[u8], width: usize, height: usize, out: &mut [u8]) {
	debug_assert!(width % 2 == 0 && height % 2 == 0);
	debug_assert!(bgra.len() >= width * height * 4 && out.len() >= width * height * 3 / 2);
	let (luma, chroma) = out.split_at_mut(width * height);
	for (row, line) in bgra.chunks_exact(width * 4).take(height).enumerate() {
		let luma_row = &mut luma[row * width..(row + 1) * width];
		for (pixel, y) in line.as_chunks::<4>().0.iter().zip(luma_row.iter_mut()) {
			let (b, g, r) = (pixel[0] as i32, pixel[1] as i32, pixel[2] as i32);
			*y = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8;
		}
	}
	for block_row in 0..height / 2 {
		let top = &bgra[block_row * 2 * width * 4..];
		let bottom = &bgra[(block_row * 2 + 1) * width * 4..];
		let chroma_row = &mut chroma[block_row * width..(block_row + 1) * width];
		for block in 0..width / 2 {
			let at = block * 8;
			let (mut b, mut g, mut r) = (0i32, 0i32, 0i32);
			for pixel in [&top[at..at + 4], &top[at + 4..at + 8], &bottom[at..at + 4], &bottom[at + 4..at + 8]] {
				b += pixel[0] as i32;
				g += pixel[1] as i32;
				r += pixel[2] as i32;
			}
			let (b, g, r) = ((b + 2) >> 2, (g + 2) >> 2, (r + 2) >> 2);
			chroma_row[block * 2] = (((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128) as u8;
			chroma_row[block * 2 + 1] = (((112 * r - 94 * g - 18 * b + 128) >> 8) + 128) as u8;
		}
	}
}

/// Whether an NV12 frame is black from edge to edge.
pub(crate) fn is_black(nv12: &[u8], width: usize, height: usize) -> bool {
	nv12[..width * height].iter().step_by(7).all(|&luma| luma <= 20)
}

pub(crate) struct ScreenCapture {
	target: ShareTarget,
}

impl ScreenCapture {
	pub(crate) fn new(target: ShareTarget, _width: u32, _height: u32) -> crate::error::Result<Self> {
		let _ = target;
		Err(crate::error::err!("{}", crate::i18n::tr("Screen sharing isn't available on Linux yet.")))
	}

	pub(crate) fn target_gone(&self) -> bool {
		true
	}

	pub(crate) fn grab_nv12(&mut self, _out: &mut [u8]) -> crate::error::Result<()> {
		Err(crate::error::err!("{}", crate::i18n::tr("Screen sharing isn't available on Linux yet.")))
	}
}
