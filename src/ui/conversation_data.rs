use wxdragon::prelude::*;

use crate::ui::{dialog_look, theme};

#[allow(dead_code)]
#[derive(Clone)]
pub struct ConversationDataDialogParts {
	pub dialog: Dialog,
	pub back_btn: Button,
	pub notebook: Notebook,

	pub info_panel: Panel,
	pub info_field: TextCtrl,
	pub voice_call_btn: Button,
	pub video_call_btn: Button,
	pub contact_btn: Button,
	pub delete_contact_btn: Button,
	pub chat_privacy_btn: Button,
	pub photo: StaticBitmap,

	pub media_panel: Panel,
	pub media_label: StaticText,
	pub media_list: ListBox,

	pub documents_panel: Panel,
	pub documents_label: StaticText,
	pub documents_list: ListBox,

	pub links_panel: Panel,
	pub links_label: StaticText,
	pub links_list: ListBox,

	pub common_groups_panel: Panel,
	pub common_groups_label: StaticText,
	pub common_groups_list: ListBox,

	pub overview: crate::ui::chat_overview::ChatOverviewParts,
	pub details_dialog: Dialog,
}

pub fn build_conversation_data_dialog(parent: &impl WxWidget) -> ConversationDataDialogParts {
	let dialog = Dialog::builder(parent, crate::i18n::tr("Contact Info"))
		.with_size(620, 560)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	theme::style_content(&dialog);
	let main_sizer = BoxSizer::builder(Orientation::Vertical).build();

	let back_btn = Button::builder(&dialog).with_id(ID_CANCEL).with_label(crate::i18n::tr("< Back")).build();
	dialog_look::pill_button(&back_btn, false, theme::Palette::CONTENT_BG());
	main_sizer.add(&back_btn, 0, SizerFlag::All, 6);

	let notebook = Notebook::builder(&dialog).build();
	if theme::use_custom_colours() {
		notebook.set_background_color(theme::Palette::CONTENT_BG());
	}

	let overview = crate::ui::chat_overview::build(&notebook, false);
	let c = overview.contact.expect("contact overview has contact actions");
	let photo = c.photo;
	let voice_call_btn = c.voice_call_btn;
	let video_call_btn = c.video_call_btn;
	let contact_btn = c.contact_btn;
	let delete_contact_btn = c.delete_contact_btn;
	let info_panel = overview.panel;
	let info_field = overview.summary;
	let chat_privacy_btn = overview.privacy_btn;

	let details_dialog = Dialog::builder(&dialog, crate::i18n::tr("Contact Details")).with_size(1, 1).build();

	let media_panel = Panel::builder(&notebook).build();
	theme::style_content(&media_panel);
	let media_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let media_label = StaticText::builder(&media_panel).with_label(crate::i18n::tr("Media")).build();
	theme::style_heading(&media_label);
	media_sizer.add(&media_label, 0, SizerFlag::All, 6);
	let media_list = ListBox::builder(&media_panel)
		.with_style(ListBoxStyle::from_bits_retain(crate::ui::chat_rows::OWNER_DRAW))
		.build();
	crate::ui::type_ahead::attach(media_list);
	media_list.set_font(&theme::Fonts::body());
	media_sizer.add(&media_list, 1, SizerFlag::Expand | SizerFlag::All, 6);
	media_panel.set_sizer(media_sizer, true);

	let documents_panel = Panel::builder(&notebook).build();
	theme::style_content(&documents_panel);
	let documents_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let documents_label = StaticText::builder(&documents_panel).with_label(crate::i18n::tr("Documents")).build();
	theme::style_heading(&documents_label);
	documents_sizer.add(&documents_label, 0, SizerFlag::All, 6);
	let documents_list = ListBox::builder(&documents_panel).build();
	crate::ui::type_ahead::attach(documents_list);
	documents_list.set_font(&theme::Fonts::body());
	documents_sizer.add(&documents_list, 1, SizerFlag::Expand | SizerFlag::All, 6);
	documents_panel.set_sizer(documents_sizer, true);

	let links_panel = Panel::builder(&notebook).build();
	theme::style_content(&links_panel);
	let links_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let links_label = StaticText::builder(&links_panel).with_label(crate::i18n::tr("Links")).build();
	theme::style_heading(&links_label);
	links_sizer.add(&links_label, 0, SizerFlag::All, 6);
	let links_list = ListBox::builder(&links_panel).build();
	crate::ui::type_ahead::attach(links_list);
	links_list.set_font(&theme::Fonts::body());
	links_sizer.add(&links_list, 1, SizerFlag::Expand | SizerFlag::All, 6);
	links_panel.set_sizer(links_sizer, true);

	let common_groups_panel = Panel::builder(&notebook).build();
	theme::style_content(&common_groups_panel);
	let common_groups_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let common_groups_label =
		StaticText::builder(&common_groups_panel).with_label(crate::i18n::tr("Groups in common")).build();
	theme::style_heading(&common_groups_label);
	common_groups_sizer.add(&common_groups_label, 0, SizerFlag::All, 6);
	let common_groups_list = ListBox::builder(&common_groups_panel).build();
	crate::ui::type_ahead::attach(common_groups_list);
	common_groups_list.set_font(&theme::Fonts::body());
	common_groups_sizer.add(&common_groups_list, 1, SizerFlag::Expand | SizerFlag::All, 6);
	common_groups_panel.set_sizer(common_groups_sizer, true);

	notebook.add_page(&media_panel, crate::i18n::tr("Media"), false, None);
	notebook.add_page(&documents_panel, crate::i18n::tr("Documents"), false, None);
	notebook.add_page(&links_panel, crate::i18n::tr("Links"), false, None);
	notebook.add_page(&common_groups_panel, crate::i18n::tr("Groups in Common"), false, None);

	main_sizer.add(&notebook, 1, SizerFlag::Expand | SizerFlag::All, 6);

	dialog.set_sizer(main_sizer, true);
	dialog.center();

	crate::ui::keys::escape_cancels_anywhere(dialog);
	crate::ui::keys::escape_cancels_anywhere(details_dialog);

	ConversationDataDialogParts {
		details_dialog,
		overview,
		dialog,
		back_btn,
		notebook,
		info_panel,
		info_field,
		voice_call_btn,
		video_call_btn,
		contact_btn,
		delete_contact_btn,
		chat_privacy_btn,
		photo,
		media_panel,
		media_label,
		media_list,
		documents_panel,
		documents_label,
		documents_list,
		links_panel,
		links_label,
		links_list,
		common_groups_panel,
		common_groups_label,
		common_groups_list,
	}
}

pub fn show_photo(photo: &StaticBitmap, panel: &Panel, path: &str) {
	let size = (photo.get_char_height() * 8).clamp(96, 320) as u32;
	let bitmap = (!path.is_empty()).then(|| crate::ui::owner_draw::round_picture(path, size)).flatten();
	match bitmap {
		Some(bitmap) => {
			photo.set_bitmap(&bitmap);
			photo.show(true);
		}
		None => photo.show(false),
	}
	panel.layout();
}
