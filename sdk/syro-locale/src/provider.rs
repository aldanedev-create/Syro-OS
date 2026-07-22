//! Ordered Syro locale source resolution.

use crate::{LocaleError, LocaleSettings};

/// A source of a complete locale preference set.
pub trait LocaleSource {
    /// Loads settings when the source is present, or `None` when it is absent.
    fn load(&self) -> Result<Option<LocaleSettings>, LocaleError>;
}

/// Ordered sources used to select the active Syro locale.
pub struct LocaleProvider<A, U, S, D>
where
    A: LocaleSource,
    U: LocaleSource,
    S: LocaleSource,
    D: LocaleSource,
{
    application: A,
    user: U,
    session: S,
    system: D,
}

impl<A, U, S, D> LocaleProvider<A, U, S, D>
where
    A: LocaleSource,
    U: LocaleSource,
    S: LocaleSource,
    D: LocaleSource,
{
    /// Creates a provider using Syro's application → user → session → system order.
    pub fn new(application: A, user: U, session: S, system: D) -> Self {
        Self { application, user, session, system }
    }

    /// Resolves one complete settings set, with embedded English as the final fallback.
    pub fn resolve(&self) -> Result<LocaleSettings, LocaleError> {
        for source in [&self.application as &dyn LocaleSource, &self.user, &self.session, &self.system] {
            if let Some(settings) = source.load()? {
                return Ok(settings);
            }
        }
        Ok(LocaleSettings::default())
    }
}

/// A static optional source, useful for per-application language overrides.
#[derive(Clone, Debug, Default)]
pub struct StaticLocaleSource(pub Option<LocaleSettings>);

impl LocaleSource for StaticLocaleSource {
    fn load(&self) -> Result<Option<LocaleSettings>, LocaleError> {
        Ok(self.0.clone())
    }
}
