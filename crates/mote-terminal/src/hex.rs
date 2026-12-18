// SPDX-License-Identifier: GPL-3.0-or-later

//! Hexadecimal input for colour values.

/// Reads a run of hexadecimal digits into bytes.
///
/// Returns `None` for an odd number of digits or for a character that is not a
/// hexadecimal digit.
pub(crate) fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    let (pairs, _) = text.as_bytes().as_chunks::<2>();
    for pair in pairs {
        let high = digit(pair[0])?;
        let low = digit(pair[1])?;
        out.push(high << 4 | low);
    }
    Some(out)
}

fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::from_hex;

    #[test]
    fn digits_are_read_in_pairs() {
        assert_eq!(from_hex("00ff10").as_deref(), Some(&[0x00, 0xff, 0x10][..]));
        assert_eq!(from_hex("A0b1").as_deref(), Some(&[0xa0, 0xb1][..]));
        assert_eq!(from_hex(""), Some(Vec::new()));
    }

    #[test]
    fn other_input_is_rejected() {
        assert_eq!(from_hex("abc"), None);
        assert_eq!(from_hex("zz"), None);
        assert_eq!(from_hex("#000"), None);
    }
}
