// SPDX-License-Identifier: GPL-3.0-or-later

//! A small JSON reader for the update manifest.
//!
//! The update manifest is one small document that Mote publishes itself, so
//! the crate decodes it with a bounded reader instead of adding a serializer
//! dependency. Nesting is depth limited and trailing data is rejected, so a
//! hostile manifest cannot push the stack around or smuggle bytes past the
//! decoder.

use std::fmt;

/// The deepest nesting the reader accepts.
const MAX_DEPTH: usize = 32;

/// A decoded JSON value.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Json {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number. The manifest only uses whole numbers.
    Number(f64),
    /// A string with its escapes resolved.
    String(String),
    /// An array of values.
    Array(Vec<Json>),
    /// An object as name and value pairs in document order.
    Object(Vec<(String, Json)>),
}

impl Json {
    /// Reads one complete document.
    pub(crate) fn parse(text: &str) -> Result<Self, JsonError> {
        let mut reader = Reader {
            bytes: text.as_bytes(),
            index: 0,
        };
        reader.skip_whitespace();
        let value = reader.value(0)?;
        reader.skip_whitespace();
        if reader.index != reader.bytes.len() {
            return Err(JsonError::malformed("there is data after the document"));
        }
        Ok(value)
    }

    /// The value stored under a member name.
    pub(crate) fn get(&self, name: &str) -> Option<&Self> {
        match self {
            Self::Object(entries) => entries
                .iter()
                .find(|(key, _value)| key == name)
                .map(|(_key, value)| value),
            _ => None,
        }
    }

    /// The text of a string value.
    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            _ => None,
        }
    }

    /// A whole number as an unsigned integer.
    pub(crate) fn as_u64(&self) -> Option<u64> {
        match *self {
            Self::Number(number)
                if number >= 0.0 && number.fract() == 0.0 && number <= u64::MAX as f64 =>
            {
                Some(number as u64)
            }
            _ => None,
        }
    }

    /// The members of an array.
    pub(crate) fn as_array(&self) -> Option<&[Self]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }
}

/// A JSON document that could not be read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct JsonError {
    reason: &'static str,
}

impl JsonError {
    const fn malformed(reason: &'static str) -> Self {
        Self { reason }
    }

    /// Why the document could not be read.
    pub(crate) const fn reason(self) -> &'static str {
        self.reason
    }
}

impl fmt::Display for JsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The document is not valid JSON: {}.",
            self.reason
        )
    }
}

impl std::error::Error for JsonError {}

struct Reader<'a> {
    bytes: &'a [u8],
    index: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.index).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.index += 1;
        Some(byte)
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.index += 1;
        }
    }

    fn expect(&mut self, expected: u8) -> Result<(), JsonError> {
        if self.bump() == Some(expected) {
            Ok(())
        } else {
            Err(JsonError::malformed("a value is not shaped as expected"))
        }
    }

    fn literal(&mut self, word: &str) -> Result<(), JsonError> {
        if self.bytes[self.index..].starts_with(word.as_bytes()) {
            self.index += word.len();
            Ok(())
        } else {
            Err(JsonError::malformed("a value is not shaped as expected"))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, JsonError> {
        if depth > MAX_DEPTH {
            return Err(JsonError::malformed("the document nests too deeply"));
        }
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Json::String),
            Some(b't') => self.literal("true").map(|()| Json::Bool(true)),
            Some(b'f') => self.literal("false").map(|()| Json::Bool(false)),
            Some(b'n') => self.literal("null").map(|()| Json::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(JsonError::malformed("a value was expected")),
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, JsonError> {
        self.expect(b'{')?;
        let mut entries = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.index += 1;
            return Ok(Json::Object(entries));
        }
        loop {
            self.skip_whitespace();
            let name = self.string()?;
            self.skip_whitespace();
            self.expect(b':')?;
            self.skip_whitespace();
            let value = self.value(depth + 1)?;
            entries.push((name, value));
            self.skip_whitespace();
            match self.bump() {
                Some(b',') => continue,
                Some(b'}') => return Ok(Json::Object(entries)),
                _ => {
                    return Err(JsonError::malformed(
                        "an object separates its members with a comma",
                    ));
                }
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Json, JsonError> {
        self.expect(b'[')?;
        let mut values = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.index += 1;
            return Ok(Json::Array(values));
        }
        loop {
            self.skip_whitespace();
            values.push(self.value(depth + 1)?);
            self.skip_whitespace();
            match self.bump() {
                Some(b',') => continue,
                Some(b']') => return Ok(Json::Array(values)),
                _ => {
                    return Err(JsonError::malformed(
                        "an array separates its values with a comma",
                    ));
                }
            }
        }
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.expect(b'"')?;
        let mut out = Vec::new();
        loop {
            let byte = self
                .bump()
                .ok_or_else(|| JsonError::malformed("the document ends inside a string"))?;
            match byte {
                b'"' => {
                    return String::from_utf8(out)
                        .map_err(|_| JsonError::malformed("a string is not valid text"));
                }
                b'\\' => self.escape(&mut out)?,
                0x00..=0x1f => {
                    return Err(JsonError::malformed(
                        "a string contains a control character",
                    ));
                }
                _ => out.push(byte),
            }
        }
    }

    fn escape(&mut self, out: &mut Vec<u8>) -> Result<(), JsonError> {
        let escape = self
            .bump()
            .ok_or_else(|| JsonError::malformed("the document ends inside a string"))?;
        let character = match escape {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{0008}',
            b'f' => '\u{000c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                return self.unicode_escape().map(|character| {
                    let mut buffer = [0u8; 4];
                    out.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
                });
            }
            _ => {
                return Err(JsonError::malformed(
                    "an escape is not one of the known ones",
                ));
            }
        };
        let mut buffer = [0u8; 4];
        out.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
        Ok(())
    }

    fn unicode_escape(&mut self) -> Result<char, JsonError> {
        let first = self.hex_quad()?;
        if (0xd800..=0xdbff).contains(&first) {
            // A surrogate pair: the high half is followed by the low half.
            self.expect(b'\\')?;
            self.expect(b'u')?;
            let second = self.hex_quad()?;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(JsonError::malformed("a surrogate pair is incomplete"));
            }
            let code =
                0x1_0000 + ((u32::from(first) - 0xd800) << 10) + (u32::from(second) - 0xdc00);
            return char::from_u32(code)
                .ok_or_else(|| JsonError::malformed("an escape is not a character"));
        }
        char::from_u32(u32::from(first))
            .ok_or_else(|| JsonError::malformed("an escape is not a character"))
    }

    fn hex_quad(&mut self) -> Result<u16, JsonError> {
        let mut value = 0u16;
        for _ in 0..4 {
            let byte = self
                .bump()
                .ok_or_else(|| JsonError::malformed("the document ends inside a string"))?;
            let digit = match byte {
                b'0'..=b'9' => byte - b'0',
                b'a'..=b'f' => byte - b'a' + 10,
                b'A'..=b'F' => byte - b'A' + 10,
                _ => return Err(JsonError::malformed("an escape is not hexadecimal")),
            };
            value = value * 16 + u16::from(digit);
        }
        Ok(value)
    }

    fn number(&mut self) -> Result<Json, JsonError> {
        let start = self.index;
        if self.peek() == Some(b'-') {
            self.index += 1;
        }
        self.digits();
        if self.peek() == Some(b'.') {
            self.index += 1;
            self.digits();
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.index += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.index += 1;
            }
            self.digits();
        }
        let text = std::str::from_utf8(&self.bytes[start..self.index])
            .map_err(|_| JsonError::malformed("a number is not valid text"))?;
        text.parse::<f64>()
            .map(Json::Number)
            .map_err(|_| JsonError::malformed("a number is not valid"))
    }

    fn digits(&mut self) {
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.index += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Json;

    #[test]
    fn a_document_reads_into_values() {
        let document = Json::parse(r#"{"a": [1, -2, 3.5], "b": {"c": "x\ny"}, "d": true}"#)
            .expect("the document should parse");
        let array = document
            .get("a")
            .and_then(Json::as_array)
            .expect("an array");
        assert_eq!(array[0].as_u64(), Some(1));
        assert_eq!(array[1].as_u64(), None);
        assert_eq!(
            document
                .get("b")
                .and_then(|object| object.get("c"))
                .and_then(Json::as_str),
            Some("x\ny")
        );
        assert_eq!(document.get("d"), Some(&Json::Bool(true)));
        assert!(document.get("missing").is_none());
    }

    #[test]
    fn escapes_are_resolved() {
        let document =
            Json::parse(r#"{"text": "a\"b\\c\/d\u00e9\u20ac\ud83e\udd80"}"#).expect("parsed");
        assert_eq!(
            document.get("text").and_then(Json::as_str),
            Some("a\"b\\c/dé€🦀")
        );
    }

    #[test]
    fn damaged_documents_are_rejected() {
        for text in [
            "",
            "{",
            "{\"a\":}",
            "{\"a\":1,}",
            "[1,2",
            "\"unterminated",
            "{\"a\":\"\\q\"}",
            "{\"a\":\"\\u12\"}",
            "{} trailing",
            "\"\\ud800\"",
        ] {
            assert!(Json::parse(text).is_err(), "{text} should be rejected");
        }
    }

    #[test]
    fn nesting_is_bounded() {
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        assert!(Json::parse(&deep).is_err());
    }

    #[test]
    fn whole_numbers_convert_and_fractions_do_not() {
        let document = Json::parse(r#"{"size": 26, "fraction": 1.5}"#).expect("parsed");
        assert_eq!(document.get("size").and_then(Json::as_u64), Some(26));
        assert_eq!(document.get("fraction").and_then(Json::as_u64), None);
    }
}
