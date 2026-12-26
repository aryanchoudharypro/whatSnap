//! Decoding sound files on Linux. Windows uses Media Foundation; here
//! rodio's Decoder (symphonia backends, enabled for non-Windows targets
//! in Cargo.toml) covers the same formats the tone/ringtone browser
//! offers (wav, mp3, ogg, m4a/aac in mp4, flac). WMA has no symphonia
//! decoder and fails to open, as an undecodable file does on Windows.
//! Ogg Opus keeps the dedicated libopus path, exactly as on Windows.

use std::{fs::File, time::Duration};

use rodio::{Decoder, Source};

use crate::audio::opus_file::{self, OpusFileSource};

pub(crate) fn open(path: &str, start: Duration) -> Option<Box<dyn Source + Send>> {
	if is_ogg_opus(path) {
		return Some(Box::new(OpusFileSource::open_at(path, start)?));
	}
	let mut decoder = Decoder::try_from(File::open(path).ok()?).ok()?;
	if !start.is_zero() {
		// A file that can't seek still plays from the start rather than
		// not at all; seekable formats (the norm) land on `start`.
		let _ = decoder.try_seek(start);
	}
	Some(Box::new(decoder))
}

pub(crate) fn duration(path: &str) -> Option<Duration> {
	if is_ogg_opus(path) {
		return opus_file::duration(path);
	}
	Decoder::try_from(File::open(path).ok()?).ok()?.total_duration()
}

fn is_ogg_opus(path: &str) -> bool {
	use std::io::Read;
	let mut head = [0u8; 36];
	std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok()
		&& &head[0..4] == b"OggS"
		&& &head[28..36] == b"OpusHead"
}
