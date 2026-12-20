//! The message list on Linux: GTK's own list, which Orca reads and follows by
//! itself, behind the same calls as the one drawn for Windows.

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use wxdragon::{event::KeyboardEvent, prelude::*};

use super::{gtk, type_ahead};

type Callback<F> = RefCell<Option<Rc<F>>>;

#[derive(Default)]
struct Shared {
	/// Each row's key, at the row's place; empty for none.
	keys: RefCell<Vec<String>>,
	page_step: Cell<usize>,
	on_selection_changed: Callback<dyn Fn(u32)>,
	on_typed: Callback<dyn Fn(char) -> bool>,
	on_context_menu: Callback<dyn Fn()>,
	on_scrolled: Callback<dyn Fn(u32, u32)>,
	on_cursor_placed: Callback<dyn Fn()>,
	on_toggled: Callback<dyn Fn(u32)>,
	cursor_placed_pending: Cell<bool>,
}

thread_local! {
	static LISTS: RefCell<Vec<Rc<Shared>>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone, Copy)]
pub struct MessageList {
	list: ListBox,
	/// The same list, when its rows have check boxes.
	checks: Option<CheckListBox>,
	slot: usize,
}

impl WxWidget for MessageList {
	fn handle_ptr(&self) -> *mut wxdragon::ffi::wxd_Window_t {
		self.list.handle_ptr()
	}
}

impl std::ops::Deref for MessageList {
	type Target = ListBox;

	fn deref(&self) -> &ListBox {
		&self.list
	}
}

impl MessageList {
	/// `label` is what a screen reader calls the list.
	pub fn new(parent: &impl WxWidget, label: &str) -> Self {
		let list = ListBox::builder(parent).build();
		type_ahead::attach(list);
		Self::wrap(list, None, label)
	}

	/// A list whose rows each have a check box.
	pub fn new_checkable(parent: &impl WxWidget, label: &str) -> Self {
		let checks = CheckListBox::builder(parent).build();
		type_ahead::attach(checks);
		// SAFETY: wxCheckListBox is a wxListBox.
		let list = unsafe {
			< ListBox as wxdragon::window::FromWindowWithClassName>::from_ptr(checks.handle_ptr())
		};
		Self::wrap(list, Some(checks), label)
	}

	fn wrap(list: ListBox, checks: Option<CheckListBox>, label: &str) -> Self {
		gtk::set_accessible_name(&list, label);
		let slot = LISTS.with(|l| {
			let mut l = l.borrow_mut();
			l.push(Rc::default());
			l.len() - 1
		});
		let this = Self { list, checks, slot };
		this.bind_events();
		this
	}

	fn shared(&self) -> Rc<Shared> {
		LISTS.with(|l| l.borrow()[self.slot].clone())
	}

	fn bind_events(&self) {
		let this = *self;
		self.list.on_selection_changed(move |event| {
			let callback = this.shared().on_selection_changed.borrow().clone();
			if let (Some(callback), Some(index)) = (callback, event.get_selection()) {
				callback(index as u32);
			}
		});
		if let Some(checks) = self.checks {
			checks.on_toggled(move |event| {
				let callback = this.shared().on_toggled.borrow().clone();
				if let (Some(callback), Some(index)) = (callback, event.get_selection()) {
					callback(index);
				}
			});
		}
		self.list.on_char(move |event| {
			let WindowEventData::Keyboard(ref key) = event else { return };
			let typed = (!key.control_down() && !key.alt_down())
				.then(|| key.get_unicode_key())
				.flatten()
				.and_then(|c| char::from_u32(c as u32))
				.filter(|c| !c.is_control() && *c != ' ');
			let callback = this.shared().on_typed.borrow().clone();
			let taken = typed.zip(callback).is_some_and(|(c, callback)| callback(c));
			event.skip(!taken);
		});
		self.list.on_key_down(move |event| {
			let moved = matches!(event, WindowEventData::Keyboard(ref key) if this.page_key(key));
			event.skip(!moved);
		});
		self.list.bind_internal(EventType::CONTEXT_MENU, move |_| {
			let callback = this.shared().on_context_menu.borrow().clone();
			if let Some(callback) = callback {
				callback();
			}
		});
		self.list.bind_internal(EventType::MOUSEWHEEL, move |event| {
			event.skip(true);
			this.user_scrolled();
		});
		gtk::on_scroll_bar(&self.list, move || this.user_scrolled());
		self.list.on_size(move |event| {
			gtk::wrap_rows(&this.list, this.list.get_client_size().width - 8);
			event.skip(true);
		});
	}

	/// Page Up and Page Down when the user chose how many rows they move.
	fn page_key(&self, key: &KeyboardEvent) -> bool {
		let step = self.shared().page_step.get() as u32;
		let count = self.get_count();
		if step == 0 || count == 0 || key.control_down() || key.alt_down() || key.shift_down() {
			return false;
		}
		let at = self.get_selection().unwrap_or(0);
		let to = match key.get_key_code() {
			Some(WXK_PAGEUP | WXK_NUMPAD_PAGEUP) => at.saturating_sub(step),
			Some(WXK_PAGEDOWN | WXK_NUMPAD_PAGEDOWN) => (at + step).min(count - 1),
			_ => return false,
		};
		gtk::move_cursor(&self.list, to);
		true
	}

	/// Tells the app which rows are in view, once GTK has moved the view.
	fn user_scrolled(&self) {
		let this = *self;
		wxdragon::call_after(Box::new(move || {
			let callback = this.shared().on_scrolled.borrow().clone();
			if let (Some(callback), Some((first, last))) = (callback, gtk::visible_rows(&this.list)) {
				callback(first, last);
			}
		}));
	}

	/// Selects (or, with `select` false, deselects) a row without running
	/// `on_selection_changed`, as `ListBox::set_selection` does.
	pub fn set_selection(&self, index: u32, select: bool) {
		if index >= self.get_count() || (!select && self.get_selection() != Some(index)) {
			return;
		}
		self.list.set_selection(index, select);
		let shared = self.shared();
		if shared.on_cursor_placed.borrow().is_none() || shared.cursor_placed_pending.replace(true) {
			return;
		}
		// Once the caller is done, since callers often hold app state that
		// the callback reads. call_after needs a Send closure, so the
		// shared state is looked up again inside it, not captured.
		let this = *self;
		wxdragon::call_after(Box::new(move || {
			let shared = this.shared();
			shared.cursor_placed_pending.set(false);
			let callback = shared.on_cursor_placed.borrow().clone();
			if let Some(callback) = callback {
				callback();
			}
		}));
	}

	pub fn set_string(&self, index: u32, text: &str) {
		if self.get_string(index).is_some_and(|old| old != text) {
			self.list.set_string(index, text);
		}
	}

	pub fn append(&self, text: &str) {
		self.append_keyed("", text);
	}

	pub fn append_keyed(&self, key: &str, text: &str) {
		self.insert_keyed_items(&[key], &[text], self.get_count());
	}

	/// Appends rows at the end, each without a key, as the Windows
	/// list's `append_items` does. It has to go through
	/// `insert_keyed_items`: without this method the call falls
	/// through to the raw list's own append, which knows nothing of
	/// the keys, and rows and keys fall out of step, which the next
	/// `set_keyed_items` rebuild panics on.
	pub fn append_items(&self, texts: &[&str]) {
		self.insert_keyed_items(&[], texts, self.get_count());
	}

	pub fn insert(&self, text: &str, pos: usize) {
		self.insert_keyed_items(&[], &[text], pos as u32);
	}

	pub fn insert_keyed_items(&self, keys: &[&str], texts: &[&str], pos: u32) {
		if texts.is_empty() {
			return;
		}
		let pos = pos.min(self.get_count());
		self.list.insert_items(texts, pos);
		let new = inserted_keys(keys, texts.len());
		self.shared().keys.borrow_mut().splice(pos as usize..pos as usize, new);
	}

	pub fn delete(&self, index: u32) {
		if index < self.get_count() {
			self.shared().keys.borrow_mut().remove(index as usize);
			self.list.delete(index);
		}
	}

	pub fn clear(&self) {
		self.shared().keys.borrow_mut().clear();
		self.list.clear();
	}

	pub fn set_items(&self, texts: &[&str]) {
		self.clear();
		self.insert_keyed_items(&[], texts, 0);
	}

	/// Replaces every row, each with the key at the same place in `keys` (a
	/// message id; empty for none). The rows that stay are left in place, so
	/// the cursor and the view stay where they are.
	pub fn set_keyed_items(&self, keys: &[&str], texts: &[&str]) {
		let (head, tail) = {
			let shared = self.shared();
			kept_rows(&shared.keys.borrow(), keys)
		};
		let selected = self.get_selection().and_then(|at| self.shared().keys.borrow().get(at as usize).cloned());
		for index in (head..self.get_count() as usize - tail).rev() {
			self.delete(index as u32);
		}
		self.insert_keyed_items(&keys[head..keys.len() - tail], &texts[head..texts.len() - tail], head as u32);
		for (index, text) in texts.iter().enumerate() {
			self.set_string(index as u32, text);
		}
		let Some(selected) = selected.filter(|key| !key.is_empty()) else { return };
		if let Some(at) = keys.iter().position(|key| *key == selected)
			&& self.get_selection() != Some(at as u32)
		{
			self.set_selection(at as u32, true);
		}
	}

	pub fn is_checked(&self, index: u32) -> bool {
		self.checks.is_some_and(|checks| checks.is_checked(index))
	}

	pub fn check(&self, index: u32, checked: bool) {
		if let Some(checks) = self.checks {
			checks.check(index, checked);
		}
	}

	pub fn on_toggled(&self, callback: impl Fn(u32) + 'static) {
		*self.shared().on_toggled.borrow_mut() = Some(Rc::new(callback));
	}

	/// How many rows Page Up and Page Down move; 0 is a screenful.
	pub fn set_page_step(&self, step: usize) {
		self.shared().page_step.set(step);
	}

	/// Offers each character typed on the list (no Ctrl or Alt, not a space)
	/// to `callback`, which returns whether it took it.
	pub fn on_typed(&self, callback: impl Fn(char) -> bool + 'static) {
		*self.shared().on_typed.borrow_mut() = Some(Rc::new(callback));
	}

	pub fn on_context_menu(&self, callback: impl Fn() + 'static) {
		*self.shared().on_context_menu.borrow_mut() = Some(Rc::new(callback));
	}

	/// Runs `callback` with the first and last rows in view whenever the user
	/// scrolls the view (wheel, scroll bar) without moving the cursor.
	pub fn on_scrolled(&self, callback: impl Fn(u32, u32) + 'static) {
		*self.shared().on_scrolled.borrow_mut() = Some(Rc::new(callback));
	}

	/// Runs `callback` with the new row whenever the user moves the cursor,
	/// not when the app calls `set_selection`.
	pub fn on_selection_changed(&self, callback: impl Fn(u32) + 'static) {
		*self.shared().on_selection_changed.borrow_mut() = Some(Rc::new(callback));
	}

	/// Runs `callback` soon after the app moves the cursor with
	/// `set_selection`, so what goes with the selected row can follow it.
	pub fn on_cursor_placed(&self, callback: impl Fn() + 'static) {
		*self.shared().on_cursor_placed.borrow_mut() = Some(Rc::new(callback));
	}

	// What follows is drawn on Windows only: the count of messages that aren't
	// loaded, the day pill, the jump button, and the bubbles with pictures and
	// play buttons. GTK's list shows the same text the screen reader reads.

	pub fn set_numbering(&self, _before: usize, _after: usize) {}

	pub fn set_date_source(&self, _source: impl Fn(usize) -> Option<String> + 'static) {}

	pub fn on_jump(&self, _callback: impl Fn() + 'static) {}

	pub fn note_arrival(&self) {}

	pub fn on_media_action(&self, _callback: impl Fn(crate::UiCommand) + 'static) {}

	pub fn set_look_source(&self, _source: impl Fn(usize, &str) -> Option<super::message_art::Look> + 'static) {}

	pub fn remeasure_all(&self) {}

	/// Moves the cursor to the last row as the user would, so the app follows
	/// it like any other move.
	pub fn select_last_by_user(&self) {
		if let Some(last) = self.get_count().checked_sub(1) {
			gtk::move_cursor(&self.list, last);
		}
	}
}

/// The keys for `count` rows inserted together, each taking the key
/// at its place in `keys`; empty for none.
fn inserted_keys(keys: &[&str], count: usize) -> Vec<String> {
	(0..count).map(|i| keys.get(i).copied().unwrap_or("").to_string()).collect()
}

/// How many rows at the start and at the end have the same keys before and
/// after. A row without a key is never the same.
fn kept_rows(old: &[String], new: &[&str]) -> (usize, usize) {
	let same = |(a, b): &(&String, &&str)| !a.is_empty() && a == *b;
	let head = old.iter().zip(new).take_while(same).count();
	let tail = old[head..].iter().rev().zip(new[head..].iter().rev()).take_while(same).count();
	(head, tail)
}

pub trait CursorList {
	fn count(&self) -> u32;
	fn selection(&self) -> Option<u32>;
	fn select_and_show(&self, index: u32);
	fn focus(&self);
	fn hwnd(&self) -> usize;
}

impl CursorList for ListBox {
	fn count(&self) -> u32 {
		self.get_count()
	}

	fn selection(&self) -> Option<u32> {
		self.get_selection()
	}

	fn select_and_show(&self, index: u32) {
		self.set_selection(index, true);
	}

	fn focus(&self) {
		self.set_focus();
	}

	fn hwnd(&self) -> usize {
		self.get_handle() as usize
	}
}

impl CursorList for MessageList {
	fn count(&self) -> u32 {
		self.get_count()
	}

	fn selection(&self) -> Option<u32> {
		self.get_selection()
	}

	fn select_and_show(&self, index: u32) {
		self.set_selection(index, true);
	}

	fn focus(&self) {
		self.set_focus();
	}

	fn hwnd(&self) -> usize {
		self.get_handle() as usize
	}
}

#[cfg(test)]
mod tests {
	use super::{inserted_keys, kept_rows};

	fn kept(old: &[&str], new: &[&str]) -> (usize, usize) {
		kept_rows(&old.iter().map(|k| k.to_string()).collect::<Vec<_>>(), new)
	}

	#[test]
	fn rows_that_stay_are_found_at_both_ends() {
		assert_eq!(kept(&["a", "b", "c"], &["x", "y", "a", "b", "c"]), (0, 3));
		assert_eq!(kept(&["a", "b", "c"], &["a", "b", "c", "d"]), (3, 0));
		assert_eq!(kept(&["a", "b", "c"], &["a", "c"]), (1, 1));
		assert_eq!(kept(&["a", "a"], &["a"]), (1, 0));
		assert_eq!(kept(&["", "a"], &["", "a"]), (0, 1));
		assert_eq!(kept(&[], &["a"]), (0, 0));
	}

	#[test]
	fn appended_rows_keep_their_keys_in_step() {
		// A page of newer messages is appended without keys (the
		// load-newer path in apply_newer_messages). The keys must grow
		// with the rows: the next set_keyed_items rebuild deletes rows
		// by indexes counted in rows, and keys left behind make its
		// Vec::remove panic on an index they do not have.
		let mut keys: Vec<String> = ["a", "b"].iter().map(|k| k.to_string()).collect();
		keys.extend(inserted_keys(&[], 2));
		assert_eq!(keys, ["a", "b", "", ""]);
		// The rebuild after the append keeps rows 0 and 1 and deletes
		// rows 2 and 3 before reinserting them; both indexes exist.
		assert_eq!(kept(&["a", "b", "", ""], &["a", "b", "c"]), (2, 0));
		assert!(keys.len() > 3);
	}
}
