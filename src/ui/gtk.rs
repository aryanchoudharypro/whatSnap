//! What GTK can do for the native lists that wxWidgets has no call for.

use std::{
	ffi::{c_char, c_int, c_uint, c_void},
	ptr::null_mut,
};

use wxdragon::prelude::*;

type Object = *mut c_void;

#[repr(C)]
#[derive(Default)]
struct Rectangle {
	x: c_int,
	y: c_int,
	width: c_int,
	height: c_int,
}

/// `GtkTreeIter`, which is always the caller's to allocate.
#[repr(C)]
struct TreeIter {
	stamp: c_int,
	user_data: [Object; 3],
}

#[link(name = "gtk-3")]
#[link(name = "gobject-2.0")]
#[link(name = "glib-2.0")]
#[link(name = "atk-1.0")]
unsafe extern "C" {
	fn gtk_bin_get_child(bin: Object) -> Object;
	fn gtk_scrolled_window_get_vscrollbar(window: Object) -> Object;
	fn gtk_tree_view_get_selection(tree: Object) -> Object;
	fn gtk_tree_view_get_cursor(tree: Object, path: *mut Object, column: *mut Object);
	fn gtk_tree_view_set_cursor(tree: Object, path: Object, column: Object, start_editing: c_int);
	fn gtk_tree_view_get_visible_range(tree: Object, start: *mut Object, end: *mut Object) -> c_int;
	fn gtk_tree_view_get_path_at_pos(
		tree: Object,
		x: c_int,
		y: c_int,
		path: *mut Object,
		column: *mut Object,
		cell_x: *mut c_int,
		cell_y: *mut c_int,
	) -> c_int;
	fn gtk_tree_view_get_cell_area(tree: Object, path: Object, column: Object, rect: *mut Rectangle);
	fn gtk_tree_view_get_column(tree: Object, n: c_int) -> Object;
	fn gtk_tree_view_column_queue_resize(column: Object);
	fn gtk_tree_selection_get_selected(selection: Object, model: *mut Object, iter: *mut TreeIter) -> c_int;
	fn gtk_tree_model_get_path(model: Object, iter: *mut TreeIter) -> Object;
	fn gtk_tree_path_new_from_indices(first: c_int, ...) -> Object;
	fn gtk_tree_path_get_indices(path: Object) -> *const c_int;
	fn gtk_tree_path_compare(a: Object, b: Object) -> c_int;
	fn gtk_tree_path_free(path: Object);
	fn gtk_cell_layout_get_cells(layout: Object) -> *mut List;
	fn gtk_widget_get_type() -> usize;
	fn gtk_widget_get_parent(widget: Object) -> Object;
	fn gtk_widget_get_accessible(widget: Object) -> Object;
	fn gtk_container_get_children(container: Object) -> *mut List;
	fn gtk_label_get_text(label: Object) -> *const c_char;
	fn atk_object_get_name(object: Object) -> *const c_char;
	fn atk_object_set_name(object: Object, name: *const c_char);
	fn g_type_from_name(name: *const c_char) -> usize;
	fn g_type_class_ref(kind: usize) -> Object;
	fn g_type_check_instance_is_a(instance: Object, kind: usize) -> c_int;
	fn g_value_get_object(value: Object) -> Object;
	fn g_signal_lookup(name: *const c_char, kind: usize) -> c_uint;
	fn g_signal_add_emission_hook(
		signal: c_uint,
		detail: u32,
		hook: unsafe extern "C" fn(Object, c_uint, Object, Object) -> c_int,
		data: Object,
		destroy: Option<unsafe extern "C" fn(Object)>,
	) -> std::ffi::c_ulong;
	fn g_list_free(list: *mut List);
	fn g_object_set(object: Object, first: *const c_char, ...);
	fn g_signal_connect_data(
		instance: Object,
		signal: *const c_char,
		handler: *const c_void,
		data: Object,
		destroy: Option<unsafe extern "C" fn(Object, Object)>,
		flags: c_uint,
	) -> std::ffi::c_ulong;
}

#[repr(C)]
struct List {
	data: Object,
	next: *mut List,
	prev: *mut List,
}

/// A tree path, freed when dropped.
struct Path(Object);

impl Path {
	fn row(index: u32) -> Self {
		Self(unsafe { gtk_tree_path_new_from_indices(index as c_int, -1 as c_int) })
	}

	fn index(&self) -> Option<u32> {
		if self.0.is_null() {
			return None;
		}
		let indices = unsafe { gtk_tree_path_get_indices(self.0) };
		(!indices.is_null()).then(|| unsafe { *indices } as u32)
	}
}

impl Drop for Path {
	fn drop(&mut self) {
		if !self.0.is_null() {
			unsafe { gtk_tree_path_free(self.0) };
		}
	}
}

/// The list itself, inside the scrolled window wx makes around it.
fn tree(list: &impl WxWidget) -> Object {
	let handle = list.get_handle().cast::<c_void>();
	if handle.is_null() { null_mut() } else { unsafe { gtk_bin_get_child(handle) } }
}

/// Keeps the keyboard cursor, which arrow keys start from and the screen
/// reader follows, on the selected row. wxWidgets moves only the selection
/// when the app picks a row, so the next arrow key would set off from
/// wherever the cursor was left.
pub(crate) fn cursor_follows_selection(list: &impl WxWidget) {
	unsafe extern "C" fn changed(selection: Object, tree: Object) {
		unsafe {
			let mut model = null_mut();
			let mut iter = TreeIter { stamp: 0, user_data: [null_mut(); 3] };
			if gtk_tree_selection_get_selected(selection, &mut model, &mut iter) == 0 {
				return;
			}
			let selected = Path(gtk_tree_model_get_path(model, &mut iter));
			let mut at = null_mut();
			gtk_tree_view_get_cursor(tree, &mut at, null_mut());
			let at = Path(at);
			if selected.0.is_null() || (!at.0.is_null() && gtk_tree_path_compare(at.0, selected.0) == 0) {
				return;
			}
			gtk_tree_view_set_cursor(tree, selected.0, null_mut(), 0);
		}
	}
	let tree = tree(list);
	if tree.is_null() {
		return;
	}
	unsafe {
		let selection = gtk_tree_view_get_selection(tree);
		g_signal_connect_data(selection, c"changed".as_ptr(), changed as *const c_void, tree, None, 0);
	}
}

/// Moves the cursor as the user would, so the list's selection handlers run.
pub(crate) fn move_cursor(list: &impl WxWidget, index: u32) {
	let tree = tree(list);
	if !tree.is_null() {
		unsafe { gtk_tree_view_set_cursor(tree, Path::row(index).0, null_mut(), 0) };
	}
}

/// The first and last rows in view.
pub(crate) fn visible_rows(list: &impl WxWidget) -> Option<(u32, u32)> {
	let tree = tree(list);
	let (mut first, mut last) = (null_mut(), null_mut());
	if tree.is_null() || unsafe { gtk_tree_view_get_visible_range(tree, &mut first, &mut last) } == 0 {
		return None;
	}
	let (first, last) = (Path(first), Path(last));
	Some((first.index()?, last.index()?))
}

/// Runs `callback` after the user drags or clicks the list's scroll bar.
pub(crate) fn on_scroll_bar(list: &impl WxWidget, callback: impl Fn() + 'static) {
	unsafe extern "C" fn moved(_bar: Object, _scroll: c_int, _value: f64, callback: Object) -> c_int {
		unsafe { (*callback.cast::<Box<dyn Fn()>>())() };
		0
	}
	let handle = list.get_handle().cast::<c_void>();
	if handle.is_null() {
		return;
	}
	let callback: Box<Box<dyn Fn()>> = Box::new(Box::new(callback));
	unsafe {
		let bar = gtk_scrolled_window_get_vscrollbar(handle);
		// The message list lives as long as the app, so this is never freed.
		g_signal_connect_data(
			bar,
			c"change-value".as_ptr(),
			moved as *const c_void,
			Box::into_raw(callback).cast(),
			None,
			0,
		);
	}
}

/// Wraps the rows' text at `width` pixels, which wx's list never does.
pub(crate) fn wrap_rows(list: &impl WxWidget, width: i32) {
	const PANGO_WRAP_WORD_CHAR: c_int = 2;
	let tree = tree(list);
	if tree.is_null() || width <= 0 {
		return;
	}
	unsafe {
		// The check boxes of a list that has them are its first column.
		let second = gtk_tree_view_get_column(tree, 1);
		let column = if second.is_null() { gtk_tree_view_get_column(tree, 0) } else { second };
		let cells = gtk_cell_layout_get_cells(column);
		if !cells.is_null() {
			g_object_set(
				(*cells).data,
				c"wrap-mode".as_ptr(),
				PANGO_WRAP_WORD_CHAR,
				c"wrap-width".as_ptr(),
				width,
				null_mut::<c_void>(),
			);
			g_list_free(cells);
			gtk_tree_view_column_queue_resize(column);
		}
	}
}

/// The row under a point in the list's client area.
pub(crate) fn row_at(list: &impl WxWidget, pos: Point) -> Option<u32> {
	let tree = tree(list);
	let mut path = null_mut();
	if tree.is_null()
		|| unsafe {
			gtk_tree_view_get_path_at_pos(tree, pos.x, pos.y, &mut path, null_mut(), null_mut(), null_mut())
		} == 0
	{
		return None;
	}
	Path(path).index()
}

/// Just under a row, for a menu opened from the keyboard.
pub(crate) fn below_row(list: &impl WxWidget, index: u32) -> Option<Point> {
	let tree = tree(list);
	if tree.is_null() {
		return None;
	}
	let mut rect = Rectangle::default();
	unsafe { gtk_tree_view_get_cell_area(tree, Path::row(index).0, gtk_tree_view_get_column(tree, 0), &mut rect) };
	let bottom = rect.y + rect.height;
	(rect.height > 0 && bottom > 0).then(|| Point::new(rect.x + 24, bottom))
}

/// What a screen reader calls the list.
pub(crate) fn set_accessible_name(list: &impl WxWidget, name: &str) {
	let tree = tree(list);
	if let (false, Ok(name)) = (tree.is_null(), std::ffi::CString::new(name)) {
		unsafe { atk_object_set_name(gtk_widget_get_accessible(tree), name.as_ptr()) };
	}
}

/// Names every field, list and slider after the text made just before it, as
/// Windows does for its screen readers; GTK only does that for labels tied to
/// their control, which wxWidgets has no call for. Runs whenever a control is
/// first shown, so it covers every window.
pub(crate) fn name_controls_by_their_labels() {
	/// Controls that don't already speak for themselves.
	const NAMED: [&std::ffi::CStr; 7] =
		[c"GtkEntry", c"GtkTextView", c"GtkTreeView", c"GtkComboBox", c"GtkRange", c"GtkSpinButton", c"GtkIconView"];

	unsafe fn is_a(widget: Object, class: &std::ffi::CStr) -> bool {
		// A class nothing has used yet has no type, and so no widgets.
		let kind = unsafe { g_type_from_name(class.as_ptr()) };
		kind != 0 && unsafe { g_type_check_instance_is_a(widget, kind) } != 0
	}

	unsafe extern "C" fn shown(_hint: Object, _count: c_uint, values: Object, _data: Object) -> c_int {
		const KEEP: c_int = 1;
		unsafe {
			let widget = g_value_get_object(values);
			if widget.is_null() || !NAMED.iter().any(|class| is_a(widget, class)) {
				return KEEP;
			}
			let accessible = gtk_widget_get_accessible(widget);
			let name = atk_object_get_name(accessible);
			if !name.is_null() && *name != 0 {
				return KEEP;
			}
			// The control as its wx parent has it: a list or text field sits
			// in a scrolled window of its own.
			let mut child = widget;
			let mut parent = gtk_widget_get_parent(child);
			while !parent.is_null() && !is_a(parent, c"GtkFixed") {
				child = parent;
				parent = gtk_widget_get_parent(child);
			}
			if parent.is_null() {
				return KEEP;
			}
			let siblings = gtk_container_get_children(parent);
			let (mut at, mut before) = (siblings, null_mut());
			while !at.is_null() && (*at).data != child {
				before = (*at).data;
				at = (*at).next;
			}
			g_list_free(siblings);
			if !at.is_null() && !before.is_null() && is_a(before, c"GtkLabel") {
				atk_object_set_name(accessible, gtk_label_get_text(before));
			}
		}
		KEEP
	}

	unsafe {
		let kind = gtk_widget_get_type();
		g_type_class_ref(kind);
		g_signal_add_emission_hook(g_signal_lookup(c"map".as_ptr(), kind), 0, shown, null_mut(), None);
	}
}
