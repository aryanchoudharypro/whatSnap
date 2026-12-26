//! Spell checking on Linux isn't wired up yet, so every entry point
//! quietly does nothing and the compose box works as it does without it.

use wxdragon::prelude::*;

pub fn languages() -> Vec<(String, String)> {
	Vec::new()
}

pub fn configure(_enabled: bool, _language: &str) {}

pub fn is_enabled() -> bool {
	false
}

pub fn text_changed(_field: &TextCtrl, _announce: Option<StaticText>) {}

pub fn install(_field: &TextCtrl) {}

pub fn next_error(_field: &TextCtrl) -> Option<&'static str> {
	None
}
