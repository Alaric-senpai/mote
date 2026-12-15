// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading progress out of the text Git writes while it works.

/// One progress update reported by a running command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// How much of the work is done, from 0 to 100.
    pub percent: u8,
    /// The line the value was read from, without the `remote:` prefix.
    pub message: String,
}

impl Progress {
    /// Reads a percentage out of a Git progress line. Returns `None` for
    /// lines that carry no percentage, such as ordinary log output.
    pub fn parse(line: &str) -> Option<Self> {
        let message = line
            .trim()
            .strip_prefix("remote: ")
            .unwrap_or(line.trim())
            .trim();
        let percent_index = message.find('%')?;
        let digits: String = message[..percent_index]
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .collect::<Vec<char>>()
            .into_iter()
            .rev()
            .collect();
        if digits.is_empty() {
            return None;
        }
        let percent: u8 = digits.parse().ok()?;
        if percent > 100 {
            return None;
        }
        Some(Self {
            percent,
            message: message.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_transfer_percentage() {
        let progress = Progress::parse("Receiving objects:  45% (450/1000), 1.2 MiB | 3.0 MiB/s")
            .expect("a percentage");
        assert_eq!(progress.percent, 45);
        assert!(progress.message.starts_with("Receiving objects"));
    }

    #[test]
    fn reads_a_line_from_the_remote() {
        let progress =
            Progress::parse("remote: Counting objects: 100% (5/5), done.").expect("a percentage");
        assert_eq!(progress.percent, 100);
        assert!(progress.message.starts_with("Counting objects"));
    }

    #[test]
    fn ignores_lines_without_a_percentage() {
        assert!(Progress::parse("Switched to branch 'main'").is_none());
        assert!(Progress::parse("").is_none());
    }

    #[test]
    fn rejects_values_above_one_hundred() {
        assert!(Progress::parse("Unpacking 480%").is_none());
    }
}
