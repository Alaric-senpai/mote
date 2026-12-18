// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal appearance and the import of an existing Ghostty configuration.
//!
//! Mote stores its own terminal settings in the settings file. A user who
//! already has a Ghostty configuration can import the parts that Mote draws:
//! the font, the cursor, the scrollback budget, the colours and the theme name.

/// A colour in the design system's 8-bit form.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgba {
    red: u8,
    green: u8,
    blue: u8,
    alpha: u8,
}

impl Rgba {
    /// Builds a colour.
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }

    /// Reads `#rrggbb` or `#rrggbbaa`, with or without the leading `#`.
    ///
    /// Returns `None` for any other length or for a character that is not a
    /// hexadecimal digit.
    #[must_use]
    pub fn from_hex(text: &str) -> Option<Self> {
        let digits = text.trim().trim_start_matches('#');
        let bytes = crate::hex::from_hex(digits)?;
        match bytes.len() {
            3 => Some(Self::new(bytes[0], bytes[1], bytes[2], 0xff)),
            4 => Some(Self::new(bytes[0], bytes[1], bytes[2], bytes[3])),
            _ => None,
        }
    }

    /// Returns the red channel.
    #[must_use]
    pub const fn red(self) -> u8 {
        self.red
    }

    /// Returns the green channel.
    #[must_use]
    pub const fn green(self) -> u8 {
        self.green
    }

    /// Returns the blue channel.
    #[must_use]
    pub const fn blue(self) -> u8 {
        self.blue
    }

    /// Returns the alpha channel.
    #[must_use]
    pub const fn alpha(self) -> u8 {
        self.alpha
    }

    /// Writes the colour as `#rrggbb`, or `#rrggbbaa` when it is not opaque.
    #[must_use]
    pub fn to_hex(self) -> String {
        if self.alpha == 0xff {
            format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
        } else {
            format!(
                "#{:02x}{:02x}{:02x}{:02x}",
                self.red, self.green, self.blue, self.alpha
            )
        }
    }
}

/// How the cursor is drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CursorStyle {
    /// A filled rectangle over the character.
    Block,
    /// A vertical line at the left of the character.
    Bar,
    /// A line under the character.
    Underline,
}

impl CursorStyle {
    /// Every cursor style, in the order the settings list shows them.
    pub const ALL: [Self; 3] = [Self::Block, Self::Bar, Self::Underline];

    /// Returns the stable spelling used in configuration files.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Bar => "bar",
            Self::Underline => "underline",
        }
    }

    /// Returns the label shown in Settings.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Block => "Block",
            Self::Bar => "Bar",
            Self::Underline => "Underline",
        }
    }

    /// Reads the spelling used in configuration files.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim() {
            "block" => Some(Self::Block),
            "bar" => Some(Self::Bar),
            "underline" => Some(Self::Underline),
            _ => None,
        }
    }
}

/// The smallest font size Settings offers, in points.
pub const MIN_FONT_SIZE: u16 = 6;

/// The largest font size Settings offers, in points.
pub const MAX_FONT_SIZE: u16 = 48;

/// The smallest scrollback Settings offers, in lines.
pub const MIN_SCROLLBACK: u32 = 100;

/// The largest scrollback Settings offers, in lines.
pub const MAX_SCROLLBACK: u32 = 1_000_000;

/// The number of bytes of scrollback Mote estimates for one line when it
/// imports a Ghostty `scrollback-limit` value, which is a byte budget.
pub const SCROLLBACK_BYTES_PER_LINE: u64 = 120;

/// Terminal appearance and behaviour.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TerminalStyle {
    font_family: String,
    font_size: u16,
    cursor: CursorStyle,
    blink: bool,
    scrollback: u32,
    background: Option<Rgba>,
    foreground: Option<Rgba>,
    cursor_colour: Option<Rgba>,
    theme: Option<String>,
}

impl Default for TerminalStyle {
    fn default() -> Self {
        Self {
            font_family: "JetBrains Mono".to_owned(),
            font_size: 13,
            cursor: CursorStyle::Block,
            blink: false,
            scrollback: 10_000,
            background: None,
            foreground: None,
            cursor_colour: None,
            theme: None,
        }
    }
}

impl TerminalStyle {
    /// Returns the font family the terminal draws with.
    #[must_use]
    pub fn font_family(&self) -> &str {
        &self.font_family
    }

    /// Replaces the font family, ignoring an empty value.
    pub fn set_font_family(&mut self, family: &str) {
        let family = family.trim();
        if !family.is_empty() {
            self.font_family = family.to_owned();
        }
    }

    /// Returns the font size in whole points.
    #[must_use]
    pub const fn font_size(&self) -> u16 {
        self.font_size
    }

    /// Replaces the font size, keeping it inside the supported range.
    pub fn set_font_size(&mut self, size: u16) {
        self.font_size = size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
    }

    /// Returns the cursor style.
    #[must_use]
    pub const fn cursor(&self) -> CursorStyle {
        self.cursor
    }

    /// Replaces the cursor style.
    pub fn set_cursor(&mut self, cursor: CursorStyle) {
        self.cursor = cursor;
    }

    /// Returns whether the cursor blinks.
    #[must_use]
    pub const fn blink(&self) -> bool {
        self.blink
    }

    /// Records whether the cursor blinks.
    pub fn set_blink(&mut self, blink: bool) {
        self.blink = blink;
    }

    /// Returns how many lines of scrollback are kept per session.
    #[must_use]
    pub const fn scrollback(&self) -> u32 {
        self.scrollback
    }

    /// Replaces the scrollback budget, keeping it inside the supported range.
    pub fn set_scrollback(&mut self, lines: u32) {
        self.scrollback = lines.clamp(MIN_SCROLLBACK, MAX_SCROLLBACK);
    }

    /// Returns the background colour, when the settings name one.
    #[must_use]
    pub const fn background(&self) -> Option<Rgba> {
        self.background
    }

    /// Returns the foreground colour, when the settings name one.
    #[must_use]
    pub const fn foreground(&self) -> Option<Rgba> {
        self.foreground
    }

    /// Returns the cursor colour, when the settings name one.
    #[must_use]
    pub const fn cursor_colour(&self) -> Option<Rgba> {
        self.cursor_colour
    }

    /// Returns the imported theme name, when the settings name one.
    #[must_use]
    pub fn theme(&self) -> Option<&str> {
        self.theme.as_deref()
    }

    /// Sets the background, foreground and cursor colours together, which is
    /// how the appearance settings present them.
    pub fn set_colours(
        &mut self,
        background: Option<Rgba>,
        foreground: Option<Rgba>,
        cursor: Option<Rgba>,
    ) {
        self.background = background;
        self.foreground = foreground;
        self.cursor_colour = cursor;
    }

    /// Records the theme name.
    pub fn set_theme(&mut self, theme: Option<&str>) {
        self.theme = theme.map(str::to_owned);
    }
}

/// The result of importing a Ghostty configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Import {
    style: TerminalStyle,
    applied: usize,
    ignored: Vec<String>,
}

impl Import {
    /// Returns the style built from the lines that Mote understands.
    #[must_use]
    pub const fn style(&self) -> &TerminalStyle {
        &self.style
    }

    /// Returns how many lines were applied.
    #[must_use]
    pub const fn applied(&self) -> usize {
        self.applied
    }

    /// Returns the settings that were left alone because Mote does not draw
    /// them, or because their value was not valid.
    #[must_use]
    pub fn ignored(&self) -> &[String] {
        &self.ignored
    }

    /// Returns whether the configuration contained nothing Mote understands.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.applied == 0
    }

    /// Takes the imported style.
    #[must_use]
    pub fn into_style(self) -> TerminalStyle {
        self.style
    }
}

/// Reads a Ghostty configuration and returns the settings Mote can apply.
///
/// The format is one `key = value` pair per line, with `#` starting a comment.
/// Keys Mote does not draw, such as key bindings and window padding, are
/// reported back in [`Import::ignored`] so Settings can say how much of the
/// file was used. An `include` line is not followed, because a configuration
/// that reaches outside itself is not imported without the user's copy of it.
#[must_use]
pub fn import(text: &str) -> Import {
    let mut style = TerminalStyle::default();
    let mut applied = 0;
    let mut ignored = Vec::new();

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            ignored.push(line.to_owned());
            continue;
        };
        let key = key.trim();
        let value = unquote(value.trim());
        if apply(&mut style, key, &value) {
            applied += 1;
        } else {
            ignored.push(key.to_owned());
        }
    }

    Import {
        style,
        applied,
        ignored,
    }
}

fn apply(style: &mut TerminalStyle, key: &str, value: &str) -> bool {
    match key {
        "font-family" => {
            if value.trim().is_empty() {
                return false;
            }
            style.set_font_family(value);
            true
        }
        "font-size" => match value.parse::<f32>() {
            Ok(size) if size.is_finite() && size > 0.0 => {
                style.set_font_size(size.round() as u16);
                true
            }
            _ => false,
        },
        "cursor-style" => match CursorStyle::from_key(value) {
            Some(cursor) => {
                style.set_cursor(cursor);
                true
            }
            None => false,
        },
        "cursor-style-blink" => match parse_bool(value) {
            Some(blink) => {
                style.set_blink(blink);
                true
            }
            None => false,
        },
        "scrollback-limit" => match value.parse::<u64>() {
            Ok(bytes) => {
                style.set_scrollback(lines_from_bytes(bytes));
                true
            }
            Err(_) => false,
        },
        "background" => set_colour(value, |colour| style.background = Some(colour)),
        "foreground" => set_colour(value, |colour| style.foreground = Some(colour)),
        "cursor-color" => set_colour(value, |colour| style.cursor_colour = Some(colour)),
        "theme" => {
            if value.trim().is_empty() {
                return false;
            }
            style.set_theme(Some(value.trim()));
            true
        }
        _ => false,
    }
}

fn set_colour(value: &str, apply: impl FnOnce(Rgba)) -> bool {
    match Rgba::from_hex(value) {
        Some(colour) => {
            apply(colour);
            true
        }
        None => false,
    }
}

/// Converts a Ghostty byte budget into a line count inside the supported range.
fn lines_from_bytes(bytes: u64) -> u32 {
    let lines = bytes / SCROLLBACK_BYTES_PER_LINE;
    u32::try_from(lines)
        .unwrap_or(u32::MAX)
        .clamp(MIN_SCROLLBACK, MAX_SCROLLBACK)
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.trim() {
        "true" | "yes" | "1" | "on" => Some(true),
        "false" | "no" | "0" | "off" => Some(false),
        _ => None,
    }
}

fn unquote(value: &str) -> String {
    let bytes = value.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        value[1..value.len() - 1].to_owned()
    } else {
        value.to_owned()
    }
}
