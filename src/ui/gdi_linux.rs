//! The pixel helpers from `gdi` that don't need a Windows device context.
//! The drawing itself is left to GTK on Linux.

/// An RGBA picture, as in `gdi` on Windows. There it wraps an HBITMAP for
/// GDI drawing; the Linux drawing paths (owner-drawn rows are no-ops, the
/// GTK lists draw themselves) never draw one, so this only has to hold
/// the picture avatars build: a wx bitmap made from the same pixels.
pub(crate) struct Bitmap {
	#[allow(dead_code)]
	inner: wxdragon::bitmap::Bitmap,
	pub width: i32,
	pub height: i32,
}

impl Bitmap {
	pub(crate) fn from_rgba(width: i32, height: i32, rgba: &[u8]) -> Option<Self> {
		if width <= 0 || height <= 0 || rgba.len() < (width * height * 4) as usize {
			return None;
		}
		let inner = wxdragon::bitmap::Bitmap::from_rgba(rgba, width as u32, height as u32)?;
		Some(Self { inner, width, height })
	}
}

pub(crate) fn round_rect(w: i32, h: i32, radius: f32, colour: (u8, u8, u8)) -> Option<Bitmap> {
	Bitmap::from_rgba(w, h, &round_rect_rgba(w, h, radius, colour, 255))
}

pub(crate) fn round_rect_coverage(x: i32, y: i32, w: i32, h: i32, radius: f32) -> f32 {
	let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
	let cx = px.clamp(radius, w as f32 - radius);
	let cy = py.clamp(radius, h as f32 - radius);
	let dist = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
	(radius + 0.5 - dist).clamp(0.0, 1.0)
}

pub(crate) fn round_rect_rgba(w: i32, h: i32, radius: f32, (r, g, b): (u8, u8, u8), alpha: u8) -> Vec<u8> {
	let mut rgba = vec![0u8; (w.max(0) * h.max(0) * 4) as usize];
	for y in 0..h {
		for x in 0..w {
			let i = ((y * w + x) * 4) as usize;
			rgba[i] = r;
			rgba[i + 1] = g;
			rgba[i + 2] = b;
			rgba[i + 3] = (round_rect_coverage(x, y, w, h, radius) * alpha as f32) as u8;
		}
	}
	rgba
}

/// WhatsApp's status ring: a `thickness`-wide circle of side `d`, cut into
/// one arc per update with a small gap between arcs, starting at the top
/// and going clockwise. The first `seen` arcs take `seen_colour`, the rest
/// `new_colour`. Anti-aliased across the ring's edges and gaps.
pub(crate) fn segmented_ring_rgba(
	d: i32,
	thickness: f32,
	segments: usize,
	seen: usize,
	seen_colour: (u8, u8, u8),
	new_colour: (u8, u8, u8),
) -> Vec<u8> {
	let segments = segments.max(1);
	let mut rgba = vec![0u8; (d.max(0) * d.max(0) * 4) as usize];
	let centre = d as f32 / 2.0;
	let outer = centre;
	let inner = outer - thickness;
	let radius = (outer + inner) / 2.0;
	let step = std::f32::consts::TAU / segments as f32;
	// About 4 pixels of gap along the ring, none for a single update.
	let gap = if segments > 1 { (4.0 / radius).min(step / 3.0) } else { 0.0 };
	for y in 0..d {
		for x in 0..d {
			let (dx, dy) = (x as f32 + 0.5 - centre, y as f32 + 0.5 - centre);
			let dist = (dx * dx + dy * dy).sqrt();
			let radial = (outer - dist + 0.5).clamp(0.0, 1.0).min((dist - inner + 0.5).clamp(0.0, 1.0));
			if radial <= 0.0 {
				continue;
			}
			// Angle from the top, clockwise, in 0..TAU.
			let angle = dx.atan2(-dy).rem_euclid(std::f32::consts::TAU);
			let index = ((angle / step) as usize).min(segments - 1);
			let into = angle - index as f32 * step;
			let edge = into.min(step - into);
			let along = if gap > 0.0 { ((edge - gap / 2.0) * radius + 0.5).clamp(0.0, 1.0) } else { 1.0 };
			let cover = radial * along;
			if cover <= 0.0 {
				continue;
			}
			let (r, g, b) = if index < seen { seen_colour } else { new_colour };
			let i = ((y * d + x) * 4) as usize;
			rgba[i] = r;
			rgba[i + 1] = g;
			rgba[i + 2] = b;
			rgba[i + 3] = (cover * 255.0) as u8;
		}
	}
	rgba
}

/// A picture cut to a circle `size` across, as RGBA pixels (made into a
/// bitmap on the UI thread; this part runs off it).
pub(crate) fn circle_crop_rgba(width: u32, height: u32, rgba: &[u8], size: i32) -> Option<Vec<u8>> {
	if width == 0 || height == 0 || size <= 0 {
		return None;
	}
	let side = width.min(height) as f32;
	let (x0, y0) = ((width as f32 - side) / 2.0, (height as f32 - side) / 2.0);
	let step = side / size as f32;
	let mut out = vec![0u8; (size * size * 4) as usize];
	for oy in 0..size {
		for ox in 0..size {
			let sx0 = (x0 + ox as f32 * step) as u32;
			let sy0 = (y0 + oy as f32 * step) as u32;
			let sx1 = ((x0 + (ox + 1) as f32 * step) as u32).clamp(sx0 + 1, width);
			let sy1 = ((y0 + (oy + 1) as f32 * step) as u32).clamp(sy0 + 1, height);
			let mut sum = [0u32; 3];
			let mut n = 0u32;
			for sy in sy0..sy1 {
				for sx in sx0..sx1 {
					let i = ((sy * width + sx) * 4) as usize;
					sum[0] += rgba[i] as u32;
					sum[1] += rgba[i + 1] as u32;
					sum[2] += rgba[i + 2] as u32;
					n += 1;
				}
			}
			let i = ((oy * size + ox) * 4) as usize;
			let n = n.max(1);
			out[i] = (sum[0] / n) as u8;
			out[i + 1] = (sum[1] / n) as u8;
			out[i + 2] = (sum[2] / n) as u8;
			out[i + 3] = (round_rect_coverage(ox, oy, size, size, size as f32 / 2.0) * 255.0) as u8;
		}
	}
	Some(out)
}

/// Font face checks drive the Windows emoji fallback; GTK picks its own.
pub(crate) fn face_installed(_face: &str) -> bool {
	false
}
