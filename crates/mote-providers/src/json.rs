// SPDX-License-Identifier: GPL-3.0-or-later

//! A small JSON reader for provider responses.
//!
//! Provider payloads are read, not written, so the reader covers the whole of
//! RFC 8259 but offers typed accessors instead of a serialisation framework.
//! Object members keep their document order and lookup is linear, which is
//! ample for the handful of members the adapters read from each object.
//!
//! Numbers are held as `f64`. Every identifier Mote reads is below 2^53, where
//! that representation is exact.

use std::fmt;

/// A parsed JSON value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// The `null` literal.
    Null,
    /// A boolean.
    Bool(bool),
    /// A number.
    Number(f64),
    /// A string.
    String(String),
    /// An array.
    Array(Vec<Value>),
    /// An object whose members keep document order.
    Object(Vec<(String, Value)>),
}

impl Value {
    /// Parses a JSON document.
    pub fn parse(text: &str) -> Result<Self, JsonError> {
        Parser {
            bytes: text.as_bytes(),
            index: 0,
        }
        .document()
    }

    /// The member value of an object, by key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(members) => members
                .iter()
                .find(|(member, _)| member == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// The element of an array, by position.
    #[must_use]
    pub fn index(&self, position: usize) -> Option<&Self> {
        match self {
            Self::Array(items) => items.get(position),
            _ => None,
        }
    }

    /// The value as a string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    /// The value as a boolean.
    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    /// The value as a number.
    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }

    /// The value as an unsigned integer.
    #[must_use]
    pub fn as_u64(&self) -> Option<u64> {
        let value = self.as_f64()?;
        (value.is_finite() && value >= 0.0 && value <= u64::MAX as f64).then_some(value as u64)
    }

    /// The value as an array.
    #[must_use]
    pub fn as_array(&self) -> Option<&[Self]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The value as an object.
    #[must_use]
    pub fn as_object(&self) -> Option<&[(String, Self)]> {
        match self {
            Self::Object(members) => Some(members),
            _ => None,
        }
    }

    /// Whether the value is `null`.
    #[must_use]
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// A string member of an object.
    #[must_use]
    pub fn string_at(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Self::as_str)
    }

    /// A string member, or a fallback when it is absent or not a string.
    #[must_use]
    pub fn string_or<'a>(&'a self, key: &str, fallback: &'a str) -> &'a str {
        self.string_at(key).unwrap_or(fallback)
    }

    /// A boolean member of an object.
    #[must_use]
    pub fn bool_at(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(Self::as_bool)
    }

    /// A boolean member, or a fallback when it is absent or not a boolean.
    #[must_use]
    pub fn bool_or(&self, key: &str, fallback: bool) -> bool {
        self.bool_at(key).unwrap_or(fallback)
    }

    /// An unsigned integer member of an object.
    #[must_use]
    pub fn u64_at(&self, key: &str) -> Option<u64> {
        self.get(key).and_then(Self::as_u64)
    }

    /// An unsigned integer member, or a fallback when it is absent.
    #[must_use]
    pub fn u64_or(&self, key: &str, fallback: u64) -> u64 {
        self.u64_at(key).unwrap_or(fallback)
    }

    /// An array member of an object.
    #[must_use]
    pub fn array_at(&self, key: &str) -> Option<&[Self]> {
        self.get(key).and_then(Self::as_array)
    }

    /// Every string in an array member, used for labels and user lists.
    ///
    /// An element that is an object is read through `member`, which lets a
    /// caller collect names out of the `{ "name": ... }` shape without a
    /// second pass.
    #[must_use]
    pub fn strings_at(&self, key: &str, member: Option<&str>) -> Vec<String> {
        let Some(items) = self.array_at(key) else {
            return Vec::new();
        };
        items
            .iter()
            .filter_map(|item| match member {
                Some(member) => item.string_at(member).map(str::to_owned),
                None => item.as_str().map(str::to_owned),
            })
            .collect()
    }
}

/// Why a document could not be read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsonError {
    /// What went wrong.
    pub message: String,
    /// The byte offset where reading stopped.
    pub position: usize,
}

impl fmt::Display for JsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid JSON at byte {}: {}",
            self.position, self.message
        )
    }
}

impl std::error::Error for JsonError {}

struct Parser<'a> {
    bytes: &'a [u8],
    index: usize,
}

impl Parser<'_> {
    fn document(mut self) -> Result<Value, JsonError> {
        self.skip_whitespace();
        let value = self.value()?;
        self.skip_whitespace();
        if self.index != self.bytes.len() {
            return Err(self.error("trailing characters"));
        }
        Ok(value)
    }

    fn value(&mut self) -> Result<Value, JsonError> {
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => Ok(Value::String(self.string()?)),
            Some(b't') => {
                self.literal("true")?;
                Ok(Value::Bool(true))
            }
            Some(b'f') => {
                self.literal("false")?;
                Ok(Value::Bool(false))
            }
            Some(b'n') => {
                self.literal("null")?;
                Ok(Value::Null)
            }
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error("unexpected character")),
            None => Err(self.error("unexpected end of input")),
        }
    }

    fn object(&mut self) -> Result<Value, JsonError> {
        self.index += 1;
        let mut members = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.index += 1;
            return Ok(Value::Object(members));
        }
        loop {
            self.skip_whitespace();
            if self.peek() != Some(b'"') {
                return Err(self.error("expected a member name"));
            }
            let name = self.string()?;
            self.skip_whitespace();
            if self.peek() != Some(b':') {
                return Err(self.error("expected a colon"));
            }
            self.index += 1;
            self.skip_whitespace();
            members.push((name, self.value()?));
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => self.index += 1,
                Some(b'}') => {
                    self.index += 1;
                    return Ok(Value::Object(members));
                }
                Some(_) => return Err(self.error("expected a comma or closing brace")),
                None => return Err(self.error("unexpected end of input")),
            }
        }
    }

    fn array(&mut self) -> Result<Value, JsonError> {
        self.index += 1;
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.index += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.skip_whitespace();
            items.push(self.value()?);
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => self.index += 1,
                Some(b']') => {
                    self.index += 1;
                    return Ok(Value::Array(items));
                }
                Some(_) => return Err(self.error("expected a comma or closing bracket")),
                None => return Err(self.error("unexpected end of input")),
            }
        }
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.index += 1;
        let mut out = String::new();
        loop {
            let start = self.index;
            while let Some(byte) = self.peek() {
                if byte == b'"' || byte == b'\\' {
                    break;
                }
                if byte < 0x20 {
                    return Err(self.error("control character in a string"));
                }
                self.index += 1;
            }
            out.push_str(
                std::str::from_utf8(&self.bytes[start..self.index])
                    .map_err(|_| self.error("string is not valid UTF-8"))?,
            );
            match self.next() {
                Some(b'"') => return Ok(out),
                Some(b'\\') => {
                    let escape = self
                        .next()
                        .ok_or_else(|| self.error("unexpected end of input"))?;
                    match escape {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let character = self.unicode_escape()?;
                            out.push(character);
                        }
                        _ => return Err(self.error("unknown escape sequence")),
                    }
                }
                Some(_) => return Err(self.error("unexpected character in a string")),
                None => return Err(self.error("unexpected end of input")),
            }
        }
    }

    fn unicode_escape(&mut self) -> Result<char, JsonError> {
        let code = self.hex4()?;
        let scalar = if (0xD800..0xDC00).contains(&code) {
            if self.next() != Some(b'\\') || self.next() != Some(b'u') {
                return Err(self.error("lone high surrogate"));
            }
            let low = self.hex4()?;
            if !(0xDC00..0xE000).contains(&low) {
                return Err(self.error("invalid surrogate pair"));
            }
            0x1_0000 + ((code - 0xD800) << 10) + (low - 0xDC00)
        } else {
            code
        };
        char::from_u32(scalar).ok_or_else(|| self.error("invalid unicode escape"))
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let mut value = 0u32;
        for _ in 0..4 {
            let digit = self
                .next()
                .ok_or_else(|| self.error("unexpected end of input"))?;
            let digit = (digit as char)
                .to_digit(16)
                .ok_or_else(|| self.error("invalid unicode escape"))?;
            value = value * 16 + digit;
        }
        Ok(value)
    }

    fn number(&mut self) -> Result<Value, JsonError> {
        let start = self.index;
        while let Some(byte) = self.peek() {
            if byte.is_ascii_digit() || matches!(byte, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.index += 1;
            } else {
                break;
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.index])
            .map_err(|_| self.error("number is not valid UTF-8"))?;
        text.parse::<f64>()
            .map(Value::Number)
            .map_err(|_| self.error("invalid number"))
    }

    fn literal(&mut self, word: &str) -> Result<(), JsonError> {
        let end = self.index + word.len();
        if self.bytes.get(self.index..end) == Some(word.as_bytes()) {
            self.index = end;
            return Ok(());
        }
        Err(self.error("invalid literal"))
    }

    fn skip_whitespace(&mut self) {
        while let Some(byte) = self.peek() {
            if matches!(byte, b' ' | b'\t' | b'\n' | b'\r') {
                self.index += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.index).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.index += 1;
        Some(byte)
    }

    fn error(&self, message: &str) -> JsonError {
        JsonError {
            message: message.to_owned(),
            position: self.index,
        }
    }
}
