//! Audio device names and lookup on Linux, through cpal (via rodio's
//! re-export). There is no WASAPI-style friendly-name table to merge in:
//! the name cpal reports (PipeWire/PulseAudio/ALSA description) is the
//! name settings show and the name a saved preference is matched against,
//! the same role the WASAPI friendly name plays on Windows.

use rodio::cpal::{
	self,
	traits::{DeviceTrait, HostTrait},
};

pub const DEFAULT_LABEL: &str = "System Default";

pub fn input_device_names() -> Vec<String> {
	device_names(true)
}

pub fn output_device_names() -> Vec<String> {
	device_names(false)
}

fn device_name(device: &cpal::Device) -> Option<String> {
	device.description().ok().map(|description| description.name().to_string())
}

fn device_names(input: bool) -> Vec<String> {
	// cpal panics if a device goes away mid-listing, as a headset's call
	// endpoint does just after a call. Settings must still open.
	std::panic::catch_unwind(|| list_device_names(input)).unwrap_or_default()
}

fn list_device_names(input: bool) -> Vec<String> {
	let host = cpal::default_host();
	let devices = if input {
		host.input_devices().map(|d| d.collect::<Vec<_>>())
	} else {
		host.output_devices().map(|d| d.collect::<Vec<_>>())
	};
	devices.unwrap_or_default().iter().filter_map(device_name).collect()
}

pub fn resolve_output_device(name: Option<&str>) -> Option<cpal::Device> {
	let host = cpal::default_host();
	if let Some(name) = name
		&& let Ok(devices) = host.output_devices()
		&& let Some(device) = devices.into_iter().find(|d| device_name(d).as_deref() == Some(name))
	{
		return Some(device);
	}
	host.default_output_device()
}

pub fn resolve_output_device_name(name: Option<&str>) -> Option<String> {
	resolve_output_device(name).and_then(|d| device_name(&d))
}

/// The input-side twin of [`resolve_output_device`], for the voice
/// recorder. Windows has no equivalent here: its recorder resolves the
/// device through WASAPI inside `open_communications_stream` instead.
pub(crate) fn resolve_input_device(name: Option<&str>) -> Option<cpal::Device> {
	let host = cpal::default_host();
	if let Some(name) = name
		&& let Ok(devices) = host.input_devices()
		&& let Some(device) = devices.into_iter().find(|d| device_name(d).as_deref() == Some(name))
	{
		return Some(device);
	}
	host.default_input_device()
}
