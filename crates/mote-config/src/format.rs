// SPDX-License-Identifier: GPL-3.0-or-later

//! A small text format for settings and state files.
//!
//! The format is line oriented so a file stays readable and editable by
//! hand: blank lines and lines beginning with `#` are ignored, `[name]`
//! starts a section and `key = value` sets a value inside it. Values escape
//! backslashes and control characters, so a value can hold any text.
//!
//! ```text
//! schema = 1
//!
//! [appearance]
//! theme = dark
//! density = comfortable
//! ```
//!
//! The reader keeps document order, so rewriting a file does not reshuffle a
//! user's sections and keys.

use std::fmt;

/// One section of a [`Table`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Section {
    name: String,
    entries: Vec<(String, String)>,
}

impl Section {
    /// The section name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Every key and value, in document order.
    #[must_use]
    pub fn entries(&self) -> &[(String, String)] {
        &self.entries
    }

    /// A value by key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(entry, _)| entry == key)
            .map(|(_, value)| value.as_str())
    }

    fn set(&mut self, key: &str, value: String) {
        match self.entries.iter_mut().find(|(entry, _)| entry == key) {
            Some((_, existing)) => *existing = value,
            None => self.entries.push((key.to_owned(), value)),
        }
    }

    fn remove(&mut self, key: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|(entry, _)| entry != key);
        self.entries.len() != before
    }
}

/// A parsed settings or state document.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Table {
    sections: Vec<Section>,
}

impl Table {
    /// Creates an empty document.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses a document.
    pub fn parse(text: &str) -> Result<Self, FormatError> {
        let mut table = Self::new();
        let mut section: Option<Section> = None;
        for (index, raw) in text.lines().enumerate() {
            let number = index + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
            {
                if let Some(previous) = section.take() {
                    table.merge(previous);
                }
                let name = name.trim();
                if !valid_identifier(name) {
                    return Err(FormatError::new(
                        number,
                        "a section name may hold letters, digits, dots, dashes and underscores",
                    ));
                }
                section = Some(Section {
                    name: name.to_owned(),
                    entries: Vec::new(),
                });
                continue;
            }
            let (key, value) = match line.split_once('=') {
                Some((key, value)) => (key.trim(), value.trim()),
                None => {
                    return Err(FormatError::new(
                        number,
                        "expected a key and a value separated by an equals sign",
                    ));
                }
            };
            if !valid_identifier(key) {
                return Err(FormatError::new(
                    number,
                    "a key may hold letters, digits, dots, dashes and underscores",
                ));
            }
            let value = unescape(value).ok_or_else(|| {
                FormatError::new(number, "a value holds an incomplete escape sequence")
            })?;
            match section.as_mut() {
                Some(section) => section.set(key, value),
                None => table.top_level(key, value),
            }
        }
        if let Some(previous) = section.take() {
            table.merge(previous);
        }
        Ok(table)
    }

    /// Writes the document back out.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        for section in &self.sections {
            if !section.entries.is_empty() {
                if !out.is_empty() {
                    out.push('\n');
                }
                if !section.name.is_empty() {
                    out.push('[');
                    out.push_str(&section.name);
                    out.push_str("]\n");
                }
                for (key, value) in &section.entries {
                    out.push_str(key);
                    out.push_str(" = ");
                    out.push_str(&escape(value));
                    out.push('\n');
                }
            }
        }
        out
    }

    /// A value by section and key.
    ///
    /// An empty section name reads a key set before the first section.
    #[must_use]
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.section(section)?.get(key)
    }

    /// Sets a value, creating the section when it does not exist yet.
    pub fn set(&mut self, section: &str, key: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(existing) = self
            .sections
            .iter_mut()
            .find(|existing| existing.name == section)
        {
            existing.set(key, value);
            return;
        }
        let mut created = Section {
            name: section.to_owned(),
            entries: Vec::new(),
        };
        created.set(key, value);
        self.sections.push(created);
    }

    /// Removes a value, reporting whether it existed.
    pub fn remove(&mut self, section: &str, key: &str) -> bool {
        self.sections
            .iter_mut()
            .find(|existing| existing.name == section)
            .is_some_and(|existing| existing.remove(key))
    }

    /// A section by name.
    #[must_use]
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|section| section.name == name)
    }

    /// Every section name, in document order.
    #[must_use]
    pub fn section_names(&self) -> Vec<&str> {
        self.sections
            .iter()
            .filter(|section| !section.name.is_empty())
            .map(|section| section.name.as_str())
            .collect()
    }

    /// Every key of a section, in document order.
    #[must_use]
    pub fn keys(&self, section: &str) -> Vec<&str> {
        self.section(section)
            .map(|section| {
                section
                    .entries
                    .iter()
                    .map(|(key, _)| key.as_str())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Whether a section holds the key.
    #[must_use]
    pub fn contains(&self, section: &str, key: &str) -> bool {
        self.get(section, key).is_some()
    }

    /// A string value, or a fallback when the key is absent.
    #[must_use]
    pub fn string_or(&self, section: &str, key: &str, fallback: &str) -> String {
        self.get(section, key).unwrap_or(fallback).to_owned()
    }

    /// A boolean value, or a fallback when the key is absent or unreadable.
    #[must_use]
    pub fn bool_or(&self, section: &str, key: &str, fallback: bool) -> bool {
        match self.get(section, key) {
            Some("true" | "yes" | "on" | "1") => true,
            Some("false" | "no" | "off" | "0") => false,
            _ => fallback,
        }
    }

    /// An unsigned value, or a fallback when the key is absent or unreadable.
    #[must_use]
    pub fn u64_or(&self, section: &str, key: &str, fallback: u64) -> u64 {
        self.get(section, key)
            .and_then(|value| value.parse().ok())
            .unwrap_or(fallback)
    }

    /// A floating-point value, or a fallback when the key is absent or
    /// unreadable.
    #[must_use]
    pub fn f32_or(&self, section: &str, key: &str, fallback: f32) -> f32 {
        self.get(section, key)
            .and_then(|value| value.parse().ok())
            .filter(|value: &f32| value.is_finite())
            .unwrap_or(fallback)
    }

    /// Reads a list written by [`Table::set_list`].
    #[must_use]
    pub fn list(&self, section: &str, key: &str) -> Vec<String> {
        let Some(section) = self.section(section) else {
            return Vec::new();
        };
        let prefix = format!("{key}.");
        let mut indexed: Vec<(usize, String)> = section
            .entries
            .iter()
            .filter_map(|(entry, value)| {
                let index = entry.strip_prefix(&prefix)?.parse().ok()?;
                Some((index, value.clone()))
            })
            .collect();
        indexed.sort_by_key(|(index, _)| *index);
        indexed.into_iter().map(|(_, value)| value).collect()
    }

    /// Writes a list so [`Table::list`] reads it back, dropping stale entries.
    pub fn set_list(&mut self, section: &str, key: &str, values: &[String]) {
        let prefix = format!("{key}.");
        let stale: Vec<String> = self
            .keys(section)
            .into_iter()
            .filter(|entry| entry.starts_with(&prefix))
            .map(str::to_owned)
            .collect();
        for entry in stale {
            self.remove(section, &entry);
        }
        for (index, value) in values.iter().enumerate() {
            self.set(section, &format!("{prefix}{index}"), value.clone());
        }
    }

    fn merge(&mut self, section: Section) {
        if !section.entries.is_empty() {
            self.sections.push(section);
        }
    }

    fn top_level(&mut self, key: &str, value: String) {
        if let Some(existing) = self.sections.first_mut()
            && existing.name.is_empty()
        {
            existing.set(key, value);
            return;
        }
        let mut created = Section {
            name: String::new(),
            entries: Vec::new(),
        };
        created.set(key, value);
        self.sections.insert(0, created);
    }
}

/// Why a document could not be read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormatError {
    /// The one-based line number where reading stopped.
    pub line: usize,
    /// What went wrong.
    pub message: String,
}

impl FormatError {
    /// Creates an error for a line.
    #[must_use]
    pub fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for FormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for FormatError {}

fn valid_identifier(text: &str) -> bool {
    !text.is_empty()
        && text.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
}

fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn unescape(value: &str) -> Option<String> {
    let mut out = String::with_capacity(value.len());
    let mut characters = value.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match characters.next()? {
            '\\' => out.push('\\'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            _ => return None,
        }
    }
    Some(out)
}
