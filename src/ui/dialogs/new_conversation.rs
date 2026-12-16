use wxdragon::prelude::*;

use crate::ui::{
	dialog_look::{self, Field},
	theme,
};

#[allow(dead_code)]
pub struct NewConversationDialogParts {
	pub dialog: Dialog,
	pub search_label: StaticText,
	pub search_field: TextCtrl,
	pub announcer: StaticText,
	pub new_group_btn: Button,
	pub new_community_btn: Button,
	pub new_contact_btn: Button,
	pub message_meta_ai_btn: Button,
	pub results_list: ListBox,
	pub close_btn: Button,
}

pub fn build_new_conversation_dialog(parent: &impl WxWidget) -> NewConversationDialogParts {
	let dialog = Dialog::builder(parent, crate::i18n::tr("New Chat"))
		.with_size(460, 560)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	theme::style_content(&dialog);

	let panel = Panel::builder(&dialog).build();
	theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();

	let search_label = StaticText::builder(&panel).with_label(crate::i18n::tr("Search name or number")).build();
	theme::style_muted_label(&search_label);
	sizer.add(&search_label, 0, SizerFlag::Left | SizerFlag::Top, 10);

	let search_field =
		TextCtrl::builder(&panel).with_style(dialog_look::field_style(TextCtrlStyle::ProcessEnter)).build();
	dialog_look::add_field(&sizer, &search_field, Field::Search, 0);

	let announcer = StaticText::builder(&panel).with_label("").build();
	live_region::set_live_region(&announcer);
	theme::style_muted_label(&announcer);
	sizer.add(&announcer, 0, SizerFlag::Left | SizerFlag::Top, 4);

	let action_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let bg = theme::Palette::CONTENT_BG();

	let new_group_btn = Button::builder(&panel).with_label(crate::i18n::tr("New Group")).build();
	dialog_look::pill_button(&new_group_btn, false, bg);
	action_sizer.add(&new_group_btn, 0, SizerFlag::Right, 6);

	let new_community_btn = Button::builder(&panel).with_label(crate::i18n::tr("New Community")).build();
	dialog_look::pill_button(&new_community_btn, false, bg);
	action_sizer.add(&new_community_btn, 0, SizerFlag::Right, 6);

	let new_contact_btn = Button::builder(&panel).with_label(crate::i18n::tr("New Contact")).build();
	dialog_look::pill_button(&new_contact_btn, false, bg);
	action_sizer.add(&new_contact_btn, 0, SizerFlag::Right, 6);

	let message_meta_ai_btn = Button::builder(&panel).with_label(crate::i18n::tr("Meta AI")).build();
	dialog_look::pill_button(&message_meta_ai_btn, false, bg);
	action_sizer.add(&message_meta_ai_btn, 0, SizerFlag::Right, 6);

	action_sizer.add_stretch_spacer(1);
	sizer.add_sizer(&action_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 8);

	let results_list =
		ListBox::builder(&panel).with_style(ListBoxStyle::from_bits_retain(crate::ui::chat_rows::OWNER_DRAW)).build();
	crate::ui::type_ahead::attach(results_list);
	results_list.set_font(&theme::Fonts::body());
	sizer.add(&results_list, 1, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);

	let btn_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	btn_sizer.add_stretch_spacer(1);

	let close_btn = Button::builder(&panel).with_id(ID_CANCEL).with_label(crate::i18n::tr("Close")).build();
	dialog_look::pill_button(&close_btn, false, bg);
	btn_sizer.add(&close_btn, 0, SizerFlag::empty(), 0);

	sizer.add_sizer(&btn_sizer, 0, SizerFlag::Expand | SizerFlag::All, 12);

	panel.set_sizer(sizer, true);
	dialog_look::paint_fields(&panel, &[(search_field, Field::Search)]);

	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dialog.set_sizer(outer, true);

	dialog.center();

	let dlg_esc1 = dialog;
	search_field.on_key_down(crate::ui::keys::escape_cancels(dlg_esc1));

	NewConversationDialogParts {
		dialog,
		search_label,
		search_field,
		announcer,
		new_group_btn,
		new_community_btn,
		new_contact_btn,
		message_meta_ai_btn,
		results_list,
		close_btn,
	}
}
