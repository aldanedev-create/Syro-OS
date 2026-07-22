//! Locale identifiers, settings, and the Syro-owned configuration format.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

/// A locale configuration error.
#[derive(Debug)]
pub enum LocaleError {
    /// The locale identifier is malformed.
    InvalidIdentifier(String),
    /// A configuration field is missing or malformed.
    InvalidConfig(String),
    /// A file operation failed.
    Io(std::io::Error),
}

impl fmt::Display for LocaleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidIdentifier(value) => write!(formatter, "invalid locale identifier: {value}"),
            Self::InvalidConfig(value) => write!(formatter, "invalid locale configuration: {value}"),
            Self::Io(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for LocaleError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for LocaleError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// A normalized language-and-region identifier owned by Syro, not the host OS.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LocaleId {
    language: String,
    region: Option<String>,
}

impl LocaleId {
    /// Parses `en` or `en-JM` in a canonical, case-normalized form.
    pub fn parse(value: impl AsRef<str>) -> Result<Self, LocaleError> {
        let value = value.as_ref();
        let mut parts = value.split('-');
        let language = parts.next().unwrap_or_default();
        let region = parts.next();
        if parts.next().is_some()
            || !(2..=3).contains(&language.len())
            || !language.chars().all(|character| character.is_ascii_alphabetic())
        {
            return Err(LocaleError::InvalidIdentifier(value.to_owned()));
        }
        let region = match region {
            Some(region)
                if (region.len() == 2 && region.chars().all(|character| character.is_ascii_alphabetic()))
                    || (region.len() == 3 && region.chars().all(|character| character.is_ascii_digit())) =>
            {
                Some(region.to_ascii_uppercase())
            }
            Some(_) => return Err(LocaleError::InvalidIdentifier(value.to_owned())),
            None => None,
        };
        Ok(Self { language: language.to_ascii_lowercase(), region })
    }

    /// Returns the ISO-style language component.
    pub fn language(&self) -> &str {
        &self.language
    }

    /// Returns the optional ISO-style region component.
    pub fn region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    /// Returns the fallback language-only identifier.
    pub fn language_only(&self) -> Self {
        Self { language: self.language.clone(), region: None }
    }
}

impl fmt::Display for LocaleId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(region) = &self.region {
            write!(formatter, "{}-{region}", self.language)
        } else {
            self.language.fmt(formatter)
        }
    }
}

/// Direction used by UI layout and typography.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextDirection {
    /// Standard left-to-right presentation.
    LeftToRight,
    /// Right-to-left presentation for future locale support.
    RightToLeft,
}

/// User preference for physical units.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MeasurementSystem {
    /// Metric units.
    Metric,
    /// US customary units.
    UsCustomary,
    /// UK mixed usage.
    Uk,
}

/// First day displayed by calendar controls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FirstDayOfWeek {
    /// Monday.
    Monday,
    /// Sunday.
    Sunday,
    /// Saturday.
    Saturday,
}

/// Persisted language-and-region preferences for one Syro user or system.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocaleSettings {
    /// Preferred locale.
    pub locale: LocaleId,
    /// Fallback locale used when a catalog is incomplete.
    pub fallback: LocaleId,
    /// IANA time-zone preference.
    pub timezone: String,
    /// Date presentation pattern owned by Syro UI code.
    pub date_format: String,
    /// Time presentation pattern owned by Syro UI code.
    pub time_format: String,
    /// Decimal separator used by number formatting.
    pub decimal_separator: char,
    /// Thousands separator used by number formatting.
    pub thousands_separator: char,
    /// ISO 4217-style currency preference.
    pub currency: String,
    /// Measurement preference.
    pub measurement_system: MeasurementSystem,
    /// Calendar-start preference.
    pub first_day_of_week: FirstDayOfWeek,
    /// Layout direction exposed to GUI callers.
    pub text_direction: TextDirection,
}

impl Default for LocaleSettings {
    fn default() -> Self {
        Self {
            locale: LocaleId::parse("en").expect("built-in locale is valid"),
            fallback: LocaleId::parse("en").expect("built-in locale is valid"),
            timezone: "UTC".to_owned(),
            date_format: "yyyy-MM-dd".to_owned(),
            time_format: "HH:mm".to_owned(),
            decimal_separator: '.',
            thousands_separator: ',',
            currency: "USD".to_owned(),
            measurement_system: MeasurementSystem::Metric,
            first_day_of_week: FirstDayOfWeek::Monday,
            text_direction: TextDirection::LeftToRight,
        }
    }
}

impl LocaleSettings {
    /// Reads a Syro locale TOML file without consulting host environment variables.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, LocaleError> {
        Self::from_toml(&fs::read_to_string(path)?)
    }

    /// Parses the documented flat `locale.toml` format.
    pub fn from_toml(text: &str) -> Result<Self, LocaleError> {
        let mut values = BTreeMap::new();
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (raw_key, raw_value) = line.split_once('=').ok_or_else(|| LocaleError::InvalidConfig(format!("expected key = value: {line}")))?;
            let key = raw_key.trim();
            let raw_value = raw_value.trim();
            if raw_value.len() < 2 || !raw_value.starts_with('"') || !raw_value.ends_with('"') {
                return Err(LocaleError::InvalidConfig(format!("{key} must be a quoted string")));
            }
            values.insert(key.to_owned(), raw_value[1..raw_value.len() - 1].to_owned());
        }
        let required = |key: &str| values.get(key).cloned().ok_or_else(|| LocaleError::InvalidConfig(format!("missing {key}")));
        let locale = LocaleId::parse(required("locale")?)?;
        let fallback = LocaleId::parse(required("fallback")?)?;
        let language = required("language")?;
        let region = values.get("region").cloned().unwrap_or_default();
        if language != locale.language() || (!region.is_empty() && Some(region.as_str()) != locale.region()) {
            return Err(LocaleError::InvalidConfig("language/region must agree with locale".to_owned()));
        }
        Ok(Self {
            locale,
            fallback,
            timezone: required("timezone")?,
            date_format: required("date_format")?,
            time_format: required("time_format")?,
            decimal_separator: one_character(&required("decimal_separator")?, "decimal_separator")?,
            thousands_separator: one_character(&required("thousands_separator")?, "thousands_separator")?,
            currency: required("currency")?,
            measurement_system: parse_measurement(&required("measurement_system")?)?,
            first_day_of_week: parse_first_day(&required("first_day_of_week")?)?,
            text_direction: parse_direction(&required("text_direction")?)?,
        })
    }

    /// Serializes a deterministic configuration file suitable for system or user storage.
    pub fn to_toml(&self) -> String {
        format!(
            "language = \"{}\"\nregion = \"{}\"\nlocale = \"{}\"\nfallback = \"{}\"\ntimezone = \"{}\"\ndate_format = \"{}\"\ntime_format = \"{}\"\ndecimal_separator = \"{}\"\nthousands_separator = \"{}\"\ncurrency = \"{}\"\nmeasurement_system = \"{}\"\nfirst_day_of_week = \"{}\"\ntext_direction = \"{}\"\n",
            self.locale.language(), self.locale.region().unwrap_or(""), self.locale, self.fallback,
            self.timezone, self.date_format, self.time_format, self.decimal_separator,
            self.thousands_separator, self.currency, measurement_name(self.measurement_system),
            first_day_name(self.first_day_of_week), direction_name(self.text_direction),
        )
    }

    /// Writes this locale configuration to an explicitly supplied Syro path.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), LocaleError> {
        fs::write(path, self.to_toml())?;
        Ok(())
    }
}

fn one_character(value: &str, name: &str) -> Result<char, LocaleError> {
    let mut characters = value.chars();
    match (characters.next(), characters.next()) {
        (Some(character), None) => Ok(character),
        _ => Err(LocaleError::InvalidConfig(format!("{name} must contain one character"))),
    }
}

fn parse_measurement(value: &str) -> Result<MeasurementSystem, LocaleError> {
    match value {
        "metric" => Ok(MeasurementSystem::Metric),
        "us" => Ok(MeasurementSystem::UsCustomary),
        "uk" => Ok(MeasurementSystem::Uk),
        _ => Err(LocaleError::InvalidConfig(format!("unknown measurement_system {value}"))),
    }
}

fn measurement_name(value: MeasurementSystem) -> &'static str {
    match value { MeasurementSystem::Metric => "metric", MeasurementSystem::UsCustomary => "us", MeasurementSystem::Uk => "uk" }
}

fn parse_first_day(value: &str) -> Result<FirstDayOfWeek, LocaleError> {
    match value {
        "monday" => Ok(FirstDayOfWeek::Monday),
        "sunday" => Ok(FirstDayOfWeek::Sunday),
        "saturday" => Ok(FirstDayOfWeek::Saturday),
        _ => Err(LocaleError::InvalidConfig(format!("unknown first_day_of_week {value}"))),
    }
}

fn first_day_name(value: FirstDayOfWeek) -> &'static str {
    match value { FirstDayOfWeek::Monday => "monday", FirstDayOfWeek::Sunday => "sunday", FirstDayOfWeek::Saturday => "saturday" }
}

fn parse_direction(value: &str) -> Result<TextDirection, LocaleError> {
    match value {
        "ltr" => Ok(TextDirection::LeftToRight),
        "rtl" => Ok(TextDirection::RightToLeft),
        _ => Err(LocaleError::InvalidConfig(format!("unknown text_direction {value}"))),
    }
}

fn direction_name(value: TextDirection) -> &'static str {
    match value { TextDirection::LeftToRight => "ltr", TextDirection::RightToLeft => "rtl" }
}
