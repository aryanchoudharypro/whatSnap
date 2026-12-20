#[cfg_attr(not(target_os = "windows"), path = "engine_linux.rs")]
pub mod engine;
#[cfg(target_os = "windows")]
pub mod foundation;
pub mod gif;
#[cfg_attr(not(target_os = "windows"), path = "gif_video_linux.rs")]
pub mod gif_video;
#[cfg(not(target_os = "windows"))]
pub mod gstreamer;
#[cfg_attr(not(target_os = "windows"), path = "image_decode_linux.rs")]
pub mod image_decode;
pub mod png;
#[cfg_attr(not(target_os = "windows"), path = "video_thumbnail_linux.rs")]
pub mod video_thumbnail;
