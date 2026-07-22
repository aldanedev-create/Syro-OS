//! Application-facing translation context.

use std::collections::BTreeMap;

use syro_locale::{LocaleId, LocaleSettings};

use crate::{fallback_chain, format_named, Catalog, I18nError};

/// Translation state for a Syro process.
#[derive(Clone, Debug)]
pub struct TranslationContext {
    settings: LocaleSettings,
    catalogs: BTreeMap<(LocaleId, String), Catalog>,
    embedded_english: Catalog,
}

impl TranslationContext {
    /// Creates a context with essential embedded English fallback strings.
    pub fn new(settings: LocaleSettings) -> Self {
        let english = LocaleId::parse("en").expect("built-in locale is valid");
        let mut embedded_english = Catalog::new("syro-core", english);
        for (key, value) in [
            ("settings.title", "Settings"),
            ("settings.language", "Language and Region"),
            ("settings.display_language", "Display language"),
            ("settings.region", "Region"),
            ("settings.translation_update_status", "Translation update status"),
            ("recovery.repair_boot", "Repair boot"),
            ("recovery.check_filesystem", "Check filesystem"),
            ("installer.continue", "Continue"),
        ] {
            embedded_english.insert(key, value).expect("embedded strings are valid");
        }
        Self { settings, catalogs: BTreeMap::new(), embedded_english }
    }

    /// Returns current locale settings.
    pub fn settings(&self) -> &LocaleSettings { &self.settings }

    /// Replaces current locale settings after the caller has persisted them.
    pub fn set_settings(&mut self, settings: LocaleSettings) { self.settings = settings; }

    /// Adds a validated external or embedded catalog.
    pub fn install_catalog(&mut self, catalog: Catalog) {
        self.catalogs.insert((catalog.locale.clone(), catalog.domain.clone()), catalog);
    }

    /// Gets a translated user-visible string or a safe English/key fallback.
    pub fn translate(&self, key: &str) -> String {
        for locale in fallback_chain(&self.settings.locale, &self.settings.fallback) {
            for ((catalog_locale, _), catalog) in &self.catalogs {
                if catalog_locale == &locale {
                    if let Some(value) = catalog.get(key) { return value.to_owned(); }
                }
            }
            if locale.language() == "en" {
                if let Some(value) = self.embedded_english.get(key) { return value.to_owned(); }
            }
        }
        key.to_owned()
    }

    /// Formats a translated user-visible string with validated named values.
    pub fn translate_named(&self, key: &str, values: &[(&str, String)]) -> Result<String, I18nError> {
        format_named(&self.translate(key), values)
    }
}
