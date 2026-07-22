//! Localization service state and operations.

use std::path::{Path, PathBuf};

use syro_i18n::{TranslationContext, I18nError};
use syro_locale::{LocaleError, LocaleSettings};

use crate::catalog::load_catalog;
use crate::ipc::{InProcessLocaleBus, LocaleChangeEvent, LocaleSubscriber};

/// Errors returned by the localization service.
#[derive(Debug)]
pub enum LocalizationServiceError {
    /// Locale parsing or persistence failed.
    Locale(LocaleError),
    /// Catalog loading failed.
    Catalog(I18nError),
}

impl std::fmt::Display for LocalizationServiceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Locale(error) => write!(formatter, "{error}"),
            Self::Catalog(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for LocalizationServiceError {}

impl From<LocaleError> for LocalizationServiceError {
    fn from(value: LocaleError) -> Self {
        Self::Locale(value)
    }
}

impl From<I18nError> for LocalizationServiceError {
    fn from(value: I18nError) -> Self {
        Self::Catalog(value)
    }
}

/// Syro localization service.
pub struct LocalizationService {
    context: TranslationContext,
    locale_path: PathBuf,
    bus: InProcessLocaleBus,
}

impl LocalizationService {
    /// Create the service using Syro's default system locale path.
    pub fn from_default_paths() -> Self {
        Self::new(PathBuf::from("/etc/syro/locale.toml"), LocaleSettings::english())
    }

    /// Create the service with an explicit locale path and fallback settings.
    pub fn new(locale_path: PathBuf, fallback: LocaleSettings) -> Self {
        Self {
            context: TranslationContext::with_locale(fallback),
            locale_path,
            bus: InProcessLocaleBus::default(),
        }
    }

    /// Print startup status for host debugging and early service integration.
    pub fn describe_startup(&self) {
        println!(
            "syro-localization-service prepared; locale={}, subscribers={}",
            self.context.locale().locale,
            self.bus.subscriber_count()
        );
    }

    /// Add a subscriber for locale-change events.
    pub fn subscribe(&mut self, subscriber: Box<dyn LocaleSubscriber>) {
        self.bus.subscribe(subscriber);
    }

    /// Load a catalog from disk and register it in the translation context.
    pub fn load_catalog_file(&mut self, path: &Path) -> Result<(), LocalizationServiceError> {
        let catalog = load_catalog(path)?;
        self.context.add_catalog(catalog);
        Ok(())
    }

    /// Change and persist the active locale.
    pub fn change_locale(&mut self, settings: LocaleSettings) -> Result<(), LocalizationServiceError> {
        let serialized = settings.to_toml();
        let validated = LocaleSettings::from_toml(&serialized)?;
        validated.save(&self.locale_path)?;
        self.context.set_locale(validated.clone());
        self.bus.publish(&LocaleChangeEvent { settings: validated });
        Ok(())
    }

    /// Borrow the active translation context.
    pub fn context(&self) -> &TranslationContext {
        &self.context
    }
}
