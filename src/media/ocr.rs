//! Reads the text in a photo with the OCR built into Windows, on the computer:
//! nothing is sent anywhere and nothing extra is installed.

use windows::{
	Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
	Media::Ocr::OcrEngine,
	Security::Cryptography::CryptographicBuffer,
	Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
};

/// Why a photo's text couldn't be read, worded for the person.
#[derive(Clone, Debug, PartialEq)]
pub enum OcrError {
	/// Windows has no OCR for any language the user has installed.
	NoLanguage,
	/// The photo couldn't be opened or read.
	Failed(String),
}

/// The text in the photo at `path`, one line of the photo per line, empty when
/// there is none. Blocks: call it off the UI thread.
pub(crate) fn read_text(path: &str) -> Result<String, OcrError> {
	// The thread may not have COM yet; WIC and WinRT both need it.
	let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
	let result = recognize(path);
	if com {
		unsafe { CoUninitialize() };
	}
	result
}

fn recognize(path: &str) -> Result<String, OcrError> {
	let failed = |e: windows::core::Error| OcrError::Failed(e.message());
	let engine = OcrEngine::TryCreateFromUserProfileLanguages().map_err(|_| OcrError::NoLanguage)?;
	let max = OcrEngine::MaxImageDimension().map_err(failed)?;
	let (width, height, mut pixels) =
		crate::media::image_decode::decode_rgba(path, max).map_err(|e| OcrError::Failed(e.to_string()))?;
	// RGBA to the BGRA the OCR takes.
	for px in pixels.as_chunks_mut::<4>().0 {
		px.swap(0, 2);
	}
	let buffer = CryptographicBuffer::CreateFromByteArray(&pixels).map_err(failed)?;
	let bitmap = SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Bgra8, width as i32, height as i32)
		.map_err(failed)?;
	let result = engine.RecognizeAsync(&bitmap).map_err(failed)?.join().map_err(failed)?;
	let lines = result.Lines().map_err(failed)?;
	let text: Vec<String> =
		lines.into_iter().filter_map(|line| line.Text().ok()).map(|t| t.to_string_lossy()).collect();
	Ok(text.join("\n").trim().to_string())
}

#[cfg(test)]
mod tests {
	/// Reads a real photo: set WHATSNAP_OCR_SAMPLE to an image with text in it.
	#[test]
	#[ignore]
	fn reads_the_text_in_a_sample_photo() {
		let path = std::env::var("WHATSNAP_OCR_SAMPLE").expect("WHATSNAP_OCR_SAMPLE");
		let text = super::read_text(&path).expect("read");
		println!("{text}");
		assert!(!text.is_empty());
	}
}
