//! Deterministic catalog fallback ordering.

use std::collections::BTreeSet;

use syro_locale::LocaleId;

/// Builds locale → language → configured fallback → English, without duplicates.
pub fn fallback_chain(active: &LocaleId, configured_fallback: &LocaleId) -> Vec<LocaleId> {
    let english = LocaleId::parse("en").expect("built-in locale is valid");
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for locale in [active.clone(), active.language_only(), configured_fallback.clone(), configured_fallback.language_only(), english] {
        if seen.insert(locale.clone()) { result.push(locale); }
    }
    result
}
