//! The tray icon as a StatusNotifierItem. Panels show wx's icon, a GtkStatusIcon,
//! to screen readers as an icon with no name and no action, so the keyboard
//! can't use it. It stays as the way out where no panel takes a StatusNotifierItem.

use std::{cell::RefCell, ops::Deref};

use ksni::blocking::TrayMethods;
use wxdragon::prelude::*;

use crate::{UiCommand, i18n, ui::wake::UiCommandSender};

struct Item {
	/// The app's name, then its unread messages.
	title: String,
	tx: UiCommandSender,
}

fn title(tooltip: &str) -> String {
	if tooltip == whatsnap::TRAY_APP_NAME {
		return tooltip.to_owned();
	}
	format!("{}, {tooltip}", whatsnap::TRAY_APP_NAME)
}

fn icon() -> ksni::Icon {
	let data = crate::ui::theme::APP_ICON_32.chunks_exact(4).flat_map(|p| [p[3], p[0], p[1], p[2]]).collect();
	ksni::Icon { width: 32, height: 32, data }
}

impl ksni::Tray for Item {
	fn id(&self) -> String {
		whatsnap::TRAY_APP_NAME.into()
	}

	fn title(&self) -> String {
		self.title.clone()
	}

	fn icon_pixmap(&self) -> Vec<ksni::Icon> {
		vec![icon()]
	}

	fn tool_tip(&self) -> ksni::ToolTip {
		ksni::ToolTip { title: self.title.clone(), ..Default::default() }
	}

	fn activate(&mut self, _x: i32, _y: i32) {
		let _ = self.tx.send(UiCommand::ActivateWindow);
	}

	fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
		let item = |label: &str, command: fn() -> UiCommand| {
			ksni::menu::StandardItem {
				label: label.replace('&', ""),
				activate: Box::new(move |item: &mut Self| {
					let _ = item.tx.send(command());
				}),
				..Default::default()
			}
			.into()
		};
		vec![
			item(i18n::tr("&Open whatSnap"), || UiCommand::ActivateWindow),
			item(i18n::tr("E&xit"), || UiCommand::ExitApp),
		]
	}
}

/// Stands in for wx's `TaskBarIcon`, which it falls back to.
pub struct TrayIcon {
	wx: TaskBarIcon,
	tx: RefCell<Option<UiCommandSender>>,
	item: RefCell<Option<ksni::blocking::Handle<Item>>>,
}

impl Deref for TrayIcon {
	type Target = TaskBarIcon;

	fn deref(&self) -> &TaskBarIcon {
		&self.wx
	}
}

impl TrayIcon {
	pub fn new(wx: TaskBarIcon) -> Self {
		Self { wx, tx: RefCell::default(), item: RefCell::default() }
	}

	/// Where the icon's click and menu go. Until then only wx's icon can show.
	pub fn connect(&self, tx: UiCommandSender) {
		*self.tx.borrow_mut() = Some(tx);
	}

	pub fn set_icon(&self, bitmap: &Bitmap, tooltip: &str) -> bool {
		let title = title(tooltip);
		let mut item = self.item.borrow_mut();
		if let Some(handle) = item.as_ref()
			&& handle.update(|item| item.title.clone_from(&title)).is_some()
		{
			return true;
		}
		// Tried again on every change: at sign-in the panel can start after whatSnap.
		*item = self.tx.borrow().clone().and_then(|tx| Item { title, tx }.spawn().ok());
		if item.is_some() {
			self.wx.remove_icon();
			return true;
		}
		self.wx.set_icon(bitmap, tooltip)
	}

	pub fn remove_icon(&self) -> bool {
		let item = self.item.take();
		if let Some(item) = &item {
			item.shutdown().wait();
		}
		self.wx.remove_icon() || item.is_some()
	}

	pub fn is_icon_installed(&self) -> bool {
		self.item.borrow().as_ref().is_some_and(|item| !item.is_closed()) || self.wx.is_icon_installed()
	}
}

#[cfg(test)]
mod tests {
	#[test]
	fn the_icon_is_named_once_and_whole() {
		assert_eq!(super::title(whatsnap::TRAY_APP_NAME), "whatSnap");
		assert_eq!(super::title("1 unread message"), "whatSnap, 1 unread message");
		let icon = super::icon();
		assert_eq!(icon.data.len() as i32, icon.width * icon.height * 4);
	}
}
