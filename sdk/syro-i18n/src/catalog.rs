//! Gettext `.po` and `.mo` catalog loading without host locale discovery.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use syro_locale::LocaleId;

use crate::I18nError;

/// A catalog scoped to one Syro application domain and locale.
#[derive(Clone, Debug)]
pub struct Catalog {
    /// Owning application or system domain, such as `syro-settings`.
    pub domain: String,
    /// Catalog locale.
    pub locale: LocaleId,
    entries: BTreeMap<String, Vec<String>>,
}

impl Catalog {
    /// Creates an empty catalog.
    pub fn new(domain: impl Into<String>, locale: LocaleId) -> Self {
        Self { domain: domain.into(), locale, entries: BTreeMap::new() }
    }

    /// Adds a singular translation after validating placeholder safety.
    pub fn insert(&mut self, key: impl Into<String>, translation: impl Into<String>) -> Result<(), I18nError> {
        let key = key.into();
        let translation = translation.into();
        crate::format::validate_placeholders(&key, &translation)?;
        self.entries.insert(key, vec![translation]);
        Ok(())
    }

    /// Finds a singular translation.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).and_then(|forms| forms.first()).map(String::as_str)
    }

    /// Finds a plural translation, using English-style singular/plural choice until
    /// a locale-specific plural rule is supplied by the selected backend.
    pub fn get_plural(&self, key: &str, count: u64) -> Option<&str> {
        let forms = self.entries.get(key)?;
        let index = usize::from(count != 1 && forms.len() > 1);
        forms.get(index).map(String::as_str).or_else(|| forms.first().map(String::as_str))
    }

    /// Reads a source `.po` catalog from disk.
    pub fn from_po_file(domain: impl Into<String>, locale: LocaleId, path: impl AsRef<Path>) -> Result<Self, I18nError> {
        Self::from_po(domain, locale, &fs::read_to_string(path)?)
    }

    /// Parses a constrained gettext `.po` catalog and validates every message.
    pub fn from_po(domain: impl Into<String>, locale: LocaleId, source: &str) -> Result<Self, I18nError> {
        let mut catalog = Self::new(domain, locale);
        let mut current = PoEntry::default();

        for (index, raw_line) in source.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() {
                current.commit(&mut catalog)?;
                continue;
            }
            if line.starts_with('#') {
                continue;
            }
            if let Some(value) = line.strip_prefix("msgid ") {
                current.commit(&mut catalog)?;
                current.key = Some(po_string(value, index + 1)?);
                current.active = Some(PoField::Key);
            } else if let Some(value) = line.strip_prefix("msgid_plural ") {
                current.plural_key = Some(po_string(value, index + 1)?);
                current.active = Some(PoField::Plural);
            } else if let Some(value) = line.strip_prefix("msgstr ") {
                current.forms.insert(0, po_string(value, index + 1)?);
                current.active = Some(PoField::Form(0));
            } else if line.starts_with("msgstr[") {
                let close = line.find(']').ok_or_else(|| I18nError::InvalidCatalog(format!("line {}: malformed plural index", index + 1)))?;
                let number = line[7..close].parse::<usize>().map_err(|_| I18nError::InvalidCatalog(format!("line {}: malformed plural index", index + 1)))?;
                current.forms.insert(number, po_string(line[close + 1..].trim(), index + 1)?);
                current.active = Some(PoField::Form(number));
            } else if line.starts_with('"') {
                let extra = po_string(line, index + 1)?;
                current.append(extra)?;
            } else {
                return Err(I18nError::InvalidCatalog(format!("line {}: unsupported PO directive", index + 1)));
            }
        }
        current.commit(&mut catalog)?;
        Ok(catalog)
    }

    /// Reads a compiled gettext `.mo` catalog from disk.
    pub fn from_mo_file(domain: impl Into<String>, locale: LocaleId, path: impl AsRef<Path>) -> Result<Self, I18nError> {
        Self::from_mo(domain, locale, &fs::read(path)?)
    }

    /// Parses a GNU gettext `.mo` catalog with strict bounds and UTF-8 checks.
    pub fn from_mo(domain: impl Into<String>, locale: LocaleId, bytes: &[u8]) -> Result<Self, I18nError> {
        if bytes.len() < 28 {
            return Err(I18nError::InvalidCatalog("MO header is truncated".to_owned()));
        }
        let little_endian = match read_u32_le(bytes, 0)? {
            0x9504_12de => true,
            0xde12_0495 => false,
            _ => return Err(I18nError::InvalidCatalog("invalid MO magic".to_owned())),
        };
        let read_u32 = |offset| if little_endian { read_u32_le(bytes, offset) } else { read_u32_be(bytes, offset) };
        let count = read_u32(8)? as usize;
        if count > 100_000 {
            return Err(I18nError::InvalidCatalog("catalog contains too many messages".to_owned()));
        }
        let originals = read_u32(12)? as usize;
        let translations = read_u32(16)? as usize;
        checked_table(bytes, originals, count)?;
        checked_table(bytes, translations, count)?;
        let mut catalog = Self::new(domain, locale);
        for index in 0..count {
            let original = read_message(bytes, originals + index * 8, &read_u32)?;
            let translation = read_message(bytes, translations + index * 8, &read_u32)?;
            let key = original.split('\u{4}').last().unwrap_or_default().split('\0').next().unwrap_or_default();
            if key.is_empty() {
                continue;
            }
            let forms = translation.split('\0').map(str::to_owned).collect::<Vec<_>>();
            for form in &forms {
                crate::format::validate_placeholders(key, form)?;
            }
            catalog.entries.insert(key.to_owned(), forms);
        }
        Ok(catalog)
    }
}

#[derive(Default)]
struct PoEntry {
    key: Option<String>,
    plural_key: Option<String>,
    forms: BTreeMap<usize, String>,
    active: Option<PoField>,
}

#[derive(Clone, Copy)]
enum PoField { Key, Plural, Form(usize) }

impl PoEntry {
    fn append(&mut self, text: String) -> Result<(), I18nError> {
        match self.active {
            Some(PoField::Key) => self.key.as_mut().ok_or_else(|| I18nError::InvalidCatalog("continued missing msgid".to_owned()))?.push_str(&text),
            Some(PoField::Plural) => self.plural_key.as_mut().ok_or_else(|| I18nError::InvalidCatalog("continued missing plural key".to_owned()))?.push_str(&text),
            Some(PoField::Form(index)) => self.forms.get_mut(&index).ok_or_else(|| I18nError::InvalidCatalog("continued missing msgstr".to_owned()))?.push_str(&text),
            None => return Err(I18nError::InvalidCatalog("orphan continued string".to_owned())),
        }
        Ok(())
    }

    fn commit(&mut self, catalog: &mut Catalog) -> Result<(), I18nError> {
        let Some(key) = self.key.take() else { return Ok(()); };
        if key.is_empty() {
            self.reset();
            return Ok(());
        }
        let forms = std::mem::take(&mut self.forms).into_values().collect::<Vec<_>>();
        if forms.is_empty() {
            return Err(I18nError::InvalidCatalog(format!("missing translation for {key}")));
        }
        for form in &forms {
            crate::format::validate_placeholders(&key, form)?;
        }
        catalog.entries.insert(key, forms);
        self.reset();
        Ok(())
    }

    fn reset(&mut self) {
        self.plural_key = None;
        self.forms.clear();
        self.active = None;
    }
}

fn po_string(value: &str, line: usize) -> Result<String, I18nError> {
    if value.len() < 2 || !value.starts_with('"') || !value.ends_with('"') {
        return Err(I18nError::InvalidCatalog(format!("line {line}: expected quoted string")));
    }
    let mut text = String::new();
    let mut escaped = false;
    for character in value[1..value.len() - 1].chars() {
        if escaped {
            match character { 'n' => text.push('\n'), '"' => text.push('"'), '\\' => text.push('\\'), _ => return Err(I18nError::InvalidCatalog(format!("line {line}: unsupported escape"))), }
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else {
            text.push(character);
        }
    }
    if escaped { return Err(I18nError::InvalidCatalog(format!("line {line}: dangling escape"))); }
    Ok(text)
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, I18nError> {
    let data = bytes.get(offset..offset + 4).ok_or_else(|| I18nError::InvalidCatalog("truncated MO field".to_owned()))?;
    Ok(u32::from_le_bytes(data.try_into().expect("fixed length")))
}

fn read_u32_be(bytes: &[u8], offset: usize) -> Result<u32, I18nError> {
    let data = bytes.get(offset..offset + 4).ok_or_else(|| I18nError::InvalidCatalog("truncated MO field".to_owned()))?;
    Ok(u32::from_be_bytes(data.try_into().expect("fixed length")))
}

fn checked_table(bytes: &[u8], offset: usize, count: usize) -> Result<(), I18nError> {
    let bytes_required = count.checked_mul(8).and_then(|size| offset.checked_add(size)).ok_or_else(|| I18nError::InvalidCatalog("MO table overflow".to_owned()))?;
    if bytes_required > bytes.len() { return Err(I18nError::InvalidCatalog("MO table is truncated".to_owned())); }
    Ok(())
}

fn read_message<F>(bytes: &[u8], entry: usize, read_u32: &F) -> Result<&str, I18nError>
where F: Fn(usize) -> Result<u32, I18nError> {
    let length = read_u32(entry)? as usize;
    let offset = read_u32(entry + 4)? as usize;
    let message = bytes.get(offset..offset.checked_add(length).ok_or_else(|| I18nError::InvalidCatalog("MO message overflow".to_owned()))?).ok_or_else(|| I18nError::InvalidCatalog("MO message is truncated".to_owned()))?;
    std::str::from_utf8(message).map_err(|_| I18nError::InvalidCatalog("MO message is not UTF-8".to_owned()))
}
