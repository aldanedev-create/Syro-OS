//! Safe named-placeholder validation and interpolation.

use std::collections::{BTreeMap, BTreeSet};

use crate::I18nError;

/// Checks that a translation preserves exactly the named placeholders in its source.
pub fn validate_placeholders(source: &str, translation: &str) -> Result<(), I18nError> {
    let source_names = placeholders(source)?;
    let translation_names = placeholders(translation)?;
    for name in &source_names {
        if !translation_names.contains(name) {
            return Err(I18nError::MissingPlaceholder(name.clone()));
        }
    }
    for name in &translation_names {
        if !source_names.contains(name) {
            return Err(I18nError::UnknownPlaceholder(name.clone()));
        }
    }
    Ok(())
}

/// Formats a translation only after checking its declared named parameters.
pub fn format_named(template: &str, values: &[(&str, String)]) -> Result<String, I18nError> {
    let expected = placeholders(template)?;
    let provided = values.iter().map(|(name, _)| (*name).to_owned()).collect::<BTreeSet<_>>();
    for name in &expected {
        if !provided.contains(name) {
            return Err(I18nError::MissingPlaceholder(name.clone()));
        }
    }
    for name in &provided {
        if !expected.contains(name) {
            return Err(I18nError::UnknownPlaceholder(name.clone()));
        }
    }
    let values = values.iter().map(|(name, value)| ((*name).to_owned(), value.as_str())).collect::<BTreeMap<_, _>>();
    let mut formatted = String::with_capacity(template.len());
    let mut cursor = 0;
    while let Some(relative_start) = template[cursor..].find('{') {
        let start = cursor + relative_start;
        formatted.push_str(&template[cursor..start]);
        let end = template[start..].find('}').map(|offset| start + offset).ok_or_else(|| I18nError::MalformedPlaceholder(template[start..].to_owned()))?;
        let name = &template[start + 1..end];
        formatted.push_str(values.get(name).expect("validated placeholder value"));
        cursor = end + 1;
    }
    formatted.push_str(&template[cursor..]);
    Ok(formatted)
}

/// Lists named placeholders while rejecting positional, nested, and malformed forms.
pub fn placeholders(text: &str) -> Result<BTreeSet<String>, I18nError> {
    let mut names = BTreeSet::new();
    let mut cursor = 0;
    while let Some(relative_start) = text[cursor..].find('{') {
        let start = cursor + relative_start;
        if text[..start].ends_with('}') {
            return Err(I18nError::MalformedPlaceholder(text.to_owned()));
        }
        let end = text[start..].find('}').map(|offset| start + offset).ok_or_else(|| I18nError::MalformedPlaceholder(text[start..].to_owned()))?;
        let name = &text[start + 1..end];
        if name.is_empty() || !name.chars().all(|character| character.is_ascii_alphanumeric() || character == '_') {
            return Err(I18nError::MalformedPlaceholder(name.to_owned()));
        }
        names.insert(name.to_owned());
        cursor = end + 1;
    }
    if text[cursor..].contains('}') {
        return Err(I18nError::MalformedPlaceholder(text[cursor..].to_owned()));
    }
    Ok(names)
}
