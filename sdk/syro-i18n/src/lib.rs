//! Syro-owned localization API with gettext catalog support.
//!
//! This is the only API applications should use for user-visible Syro strings.
//! It intentionally never treats translated content as a file path, IPC method,
//! configuration key, package identifier, or security-policy identifier.

#![forbid(unsafe_code)]

mod catalog;
mod error;
mod fallback;
mod format;
mod translator;

pub use catalog::Catalog;
pub use error::I18nError;
pub use fallback::fallback_chain;
pub use format::{format_named, validate_placeholders};
pub use translator::TranslationContext;

/// Translates a Syro-owned user-visible key with optional named values.
#[macro_export]
macro_rules! tr {
    ($context:expr, $key:expr) => {
        $context.translate($key)
    };
    ($context:expr, $key:expr, $($name:ident = $value:expr),+ $(,)?) => {{
        let values = [$(($name, ::std::string::ToString::to_string(&$value))),+];
        $context
            .translate_named($key, &values)
            .unwrap_or_else(|_| $context.translate($key))
    }};
}
