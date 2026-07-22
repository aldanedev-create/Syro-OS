//! Native locale configuration for Syro OS.
//!
//! Resolution is entirely controlled by Syro configuration sources. Host
//! environment variables and host locale discovery are intentionally ignored.

#![forbid(unsafe_code)]

mod locale;
mod provider;
mod system;

pub use locale::{FirstDayOfWeek, LocaleError, LocaleId, LocaleSettings, MeasurementSystem, TextDirection};
pub use provider::{LocaleProvider, LocaleSource, StaticLocaleSource};
pub use system::{user_locale_path, FileLocaleSource, SYSTEM_LOCALE_PATH};
