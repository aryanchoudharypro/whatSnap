//! Typing several letters quickly in a list goes to the first row that starts
//! with them, as in File Explorer, instead of Windows' own first letter only.
//! The same letter again goes on to the next row that starts with it.

use std::{cell::RefCell, rc::Rc, time::Instant};

use windows::Win32::{
	Foundation::{HWND, LPARAM, WPARAM},
	UI::WindowsAndMessaging::{GetDlgCtrlID, GetParent, LB_SETCURSEL, SendMessageW, WM_COMMAND},
};
use wxdragon::prelude::*;

/// Letters typed further apart than this start a new search.
const RESET_MS: u128 = 1000;
/// LBN_SELCHANGE, the list's own "the selection moved" notice.
const LBN_SELCHANGE: usize = 1;

/// A list whose rows can be searched by their text.
pub(crate) trait Rows: WxWidget + WindowEvents + Copy + 'static {
	fn row_count(&self) -> u32;
	fn row_text(&self, index: u32) -> Option<String>;
	fn current(&self) -> Option<u32>;
	/// Space checks a row here, so it never joins a search.
	const SPACE_CHECKS: bool = false;
}

impl Rows for ListBox {
	fn row_count(&self) -> u32 {
		self.get_count()
	}
	fn row_text(&self, index: u32) -> Option<String> {
		self.get_string(index)
	}
	fn current(&self) -> Option<u32> {
		self.get_selection()
	}
}

impl Rows for CheckListBox {
	fn row_count(&self) -> u32 {
		self.get_count()
	}
	fn row_text(&self, index: u32) -> Option<String> {
		self.get_string(index as usize)
	}
	fn current(&self) -> Option<u32> {
		self.get_selection()
	}
	const SPACE_CHECKS: bool = true;
}

#[derive(Default)]
struct Search {
	text: String,
	at: Option<Instant>,
}

/// Lets `list` be searched by typing.
pub(crate) fn attach<L: Rows>(list: L) {
	let search = Rc::new(RefCell::new(Search::default()));
	list.on_char(move |event| {
		let WindowEventData::Keyboard(ref key) = event else { return };
		let typed = (!key.control_down() && !key.alt_down())
			.then(|| key.get_unicode_key())
			.flatten()
			.and_then(|c| char::from_u32(c as u32))
			.filter(|c| !c.is_control());
		let Some(ch) = typed else {
			event.skip(true);
			return;
		};
		let mut search = search.borrow_mut();
		let now = Instant::now();
		if search.at.is_none_or(|t| now.duration_since(t).as_millis() > RESET_MS) {
			search.text.clear();
		}
		// Space starts no search, and checks a row in a list of checkboxes.
		if ch == ' ' && (search.text.is_empty() || L::SPACE_CHECKS) {
			event.skip(true);
			return;
		}
		search.at = Some(now);
		let ch: String = ch.to_lowercase().collect();
		let repeat = search.text == ch;
		if !repeat {
			search.text.push_str(&ch);
		}
		let rows: Vec<String> = (0..list.row_count()).map(|i| list.row_text(i).unwrap_or_default()).collect();
		let current = list.current().map(|c| c as usize);
		if let Some(index) = find(&rows, current, &search.text, repeat) {
			select(list, index as u32);
		}
		event.skip(false);
	});
}

/// The row to go to for `prefix`: from the current row on, wrapping around.
/// A first letter, or the same letter again, starts after the current row so
/// it moves on; more letters may stay on it.
fn find(rows: &[String], current: Option<usize>, prefix: &str, repeat: bool) -> Option<usize> {
	let count = rows.len();
	if count == 0 || prefix.is_empty() {
		return None;
	}
	let start = match current {
		Some(c) if repeat || prefix.chars().count() == 1 => c + 1,
		Some(c) => c,
		None => 0,
	};
	let letters = prefix.chars().count();
	(0..count).map(|offset| (start + offset) % count).find(|&i| {
		let text: String = rows[i].trim_start().chars().take(letters).collect();
		text.to_lowercase() == prefix
	})
}

/// Moves the selection the way Windows does for a typed letter, telling the
/// app the same way, so every list's selection handler runs.
fn select<L: Rows>(list: L, index: u32) {
	let hwnd = HWND(list.get_handle().cast());
	unsafe {
		SendMessageW(hwnd, LB_SETCURSEL, Some(WPARAM(index as usize)), None);
		if let Ok(parent) = GetParent(hwnd) {
			let id = GetDlgCtrlID(hwnd) as u16 as usize;
			SendMessageW(parent, WM_COMMAND, Some(WPARAM((LBN_SELCHANGE << 16) | id)), Some(LPARAM(hwnd.0 as isize)));
		}
	}
}

#[cfg(test)]
mod tests {
	use super::find;

	fn rows() -> Vec<String> {
		["Ali", "Amna", "Asad", "Bilal", "Ali Khan"].iter().map(|s| s.to_string()).collect()
	}

	#[test]
	fn several_letters_go_to_the_row_they_start() {
		assert_eq!(find(&rows(), Some(0), "as", false), Some(2));
		assert_eq!(find(&rows(), Some(0), "bi", false), Some(3));
		assert_eq!(find(&rows(), None, "ali k", false), Some(4));
	}

	#[test]
	fn one_letter_moves_on_and_wraps_around() {
		assert_eq!(find(&rows(), Some(0), "a", false), Some(1));
		assert_eq!(find(&rows(), Some(2), "a", true), Some(4));
		assert_eq!(find(&rows(), Some(4), "a", true), Some(0));
	}

	#[test]
	fn more_letters_can_stay_on_the_current_row() {
		assert_eq!(find(&rows(), Some(1), "am", false), Some(1));
		assert_eq!(find(&rows(), Some(1), "zz", false), None);
	}
}
