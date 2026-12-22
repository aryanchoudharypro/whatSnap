use std::borrow::Cow;

/// The country name in the app language, from its po file.
pub fn translate_country_name(name: &str) -> &str {
	super::active_index().and_then(|index| super::po::translate(index, name)).unwrap_or(name)
}

pub fn translate_country_entry(entry: &str) -> Cow<'_, str> {
	if let Some((name, suffix)) = entry.rsplit_once(" (+") {
		let translated = translate_country_name(name);
		if translated != name {
			return Cow::Owned(format!("{translated} (+{suffix}"));
		}
	} else {
		let translated = translate_country_name(entry);
		if translated != entry {
			return Cow::Borrowed(translated);
		}
	}
	Cow::Borrowed(entry)
}
