// SPDX-License-Identifier: GPL-3.0-or-later

//! Design tokens: the single source for colour, type, spacing and radii.
//!
//! Values come from the design token sheet. Both themes share the same
//! metrics; only the palette changes.

use cpui::{Color, Theme};

/// Semantic colours that do not map onto a single CPUI theme field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// Tertiary text, timestamps and hints.
    pub text_tertiary: Color,
    /// Text added in a diff.
    pub added: Color,
    /// Text removed in a diff.
    pub removed: Color,
    /// Modified files and warnings.
    pub modified: Color,
    /// Merge conflicts.
    pub conflict: Color,
    /// Renamed files.
    pub renamed: Color,
    /// Informational highlights.
    pub info: Color,
    /// Subtle accent fill for selected rows and active controls.
    pub accent_subtle: Color,
    /// Text and glyphs drawn on an accent fill.
    pub on_accent: Color,
    /// Disabled text and glyphs.
    pub text_disabled: Color,
    /// Neutral emphasis for collaboration metadata.
    pub neutral: Color,
    /// Background of added lines in a diff.
    pub diff_added_bg: Color,
    /// Background of removed lines in a diff.
    pub diff_removed_bg: Color,
    /// Commit-graph lane colours, in order.
    pub lanes: [Color; 8],
}

fn hex(value: u32) -> Color {
    Color::hex(value)
}

/// The dark palette and its CPUI theme.
pub fn dark() -> (Theme, Palette) {
    let accent = hex(0xF2C879);
    let theme = Theme {
        background: hex(0x0E0F11),
        foreground: hex(0xE8E6E1),
        surface: hex(0x141518),
        muted: hex(0x1A1C20),
        muted_foreground: hex(0xA3A29D),
        border: hex(0x2A2D33),
        border_strong: hex(0x3A3E46),
        accent,
        accent_hover: hex(0xF7D690),
        accent_active: hex(0xD9AE5F),
        accent_foreground: hex(0x1D1C1A),
        secondary: hex(0x22252A),
        secondary_foreground: hex(0xE8E6E1),
        danger: hex(0xEB6F6F),
        danger_hover: hex(0xF08383),
        danger_active: hex(0xD95F5F),
        danger_foreground: hex(0x1D1C1A),
        success: hex(0x6FCF97),
        success_foreground: hex(0x1D1C1A),
        warning: hex(0xE5C07B),
        warning_foreground: hex(0x1D1C1A),
        ring: accent.alpha(0.45),
        shadow: hex(0x000000).alpha(0.35),
        scrim: hex(0x000000).alpha(0.6),
        tooltip: hex(0x22252A),
        tooltip_foreground: hex(0xE8E6E1),
        selection: accent.alpha(0.25),
        ..Theme::dark()
    };
    let palette = Palette {
        text_tertiary: hex(0x6F6F6B),
        added: hex(0x6FCF97),
        removed: hex(0xEB6F6F),
        modified: hex(0xE5C07B),
        conflict: hex(0xD98CD0),
        renamed: hex(0x8E9AAF),
        info: hex(0x7FB7C9),
        accent_subtle: hex(0x2B251B),
        on_accent: hex(0x1A1408),
        text_disabled: hex(0x4A4B4D),
        neutral: hex(0x8E9AAF),
        diff_added_bg: hex(0x1B2922),
        diff_removed_bg: hex(0x2A1B1D),
        lanes: [
            hex(0x7FB7C9),
            hex(0xF2C879),
            hex(0x9B8CE0),
            hex(0x6FCF97),
            hex(0xE28F6B),
            hex(0xD98CD0),
            hex(0x6FB1A0),
            hex(0xC4C77A),
        ],
    };
    (sized(theme), palette)
}

/// The light palette and its CPUI theme.
pub fn light() -> (Theme, Palette) {
    let accent = hex(0xB9791A);
    let theme = Theme {
        background: hex(0xFAF8F4),
        foreground: hex(0x1D1C1A),
        surface: hex(0xFFFFFF),
        muted: hex(0xF3F0EA),
        muted_foreground: hex(0x5E5C57),
        border: hex(0xDDD8CE),
        border_strong: hex(0xC5BFB3),
        accent,
        accent_hover: hex(0xA36914),
        accent_active: hex(0x8D5A10),
        accent_foreground: hex(0xFFFFFF),
        secondary: hex(0xEAE6DE),
        secondary_foreground: hex(0x1D1C1A),
        danger: hex(0xB33636),
        danger_hover: hex(0x9E2E2E),
        danger_active: hex(0x862626),
        danger_foreground: hex(0xFFFFFF),
        success: hex(0x1D7344),
        success_foreground: hex(0xFFFFFF),
        warning: hex(0x8F6212),
        warning_foreground: hex(0xFFFFFF),
        ring: accent.alpha(0.35),
        shadow: hex(0x000000).alpha(0.12),
        scrim: hex(0x000000).alpha(0.32),
        tooltip: hex(0x1D1C1A),
        tooltip_foreground: hex(0xFAF8F4),
        selection: accent.alpha(0.18),
        ..Theme::light()
    };
    let palette = Palette {
        text_tertiary: hex(0x737069),
        added: hex(0x1D7344),
        removed: hex(0xB33636),
        modified: hex(0x8F6212),
        conflict: hex(0x883880),
        renamed: hex(0x505D73),
        info: hex(0x246478),
        accent_subtle: hex(0xF4ECE0),
        on_accent: hex(0x1D1C1A),
        text_disabled: hex(0xA8A49C),
        neutral: hex(0x505D73),
        diff_added_bg: hex(0xE6F4EC),
        diff_removed_bg: hex(0xFCEAEA),
        lanes: [
            hex(0x7FB7C9),
            hex(0xF2C879),
            hex(0x9B8CE0),
            hex(0x6FCF97),
            hex(0xE28F6B),
            hex(0xD98CD0),
            hex(0x6FB1A0),
            hex(0xC4C77A),
        ],
    };
    (sized(theme), palette)
}

/// Applies the shared type scale: 13px body on every platform.
fn sized(mut theme: Theme) -> Theme {
    theme.font_size = 13.0;
    theme.font_size_sm = 12.0;
    theme.font_size_heading = 16.0;
    theme.font_size_title = 20.0;
    theme.text_scale = 1.0;
    theme
}

/// The palette matching a theme's appearance.
pub fn palette_for(theme: &Theme) -> Palette {
    if theme.is_dark() { dark().1 } else { light().1 }
}

/// The embedded interface and monospaced fonts.
pub fn fonts() -> cpui::FontSet {
    let mut fonts = cpui::FontSet::default();
    fonts.ui = vec![
        cpui::FontSpec::Bytes(include_bytes!("../assets/Inter-Regular.ttf")),
        cpui::FontSpec::Bytes(include_bytes!("../assets/Inter-SemiBold.ttf")),
    ];
    fonts.mono = vec![
        cpui::FontSpec::Bytes(include_bytes!("../assets/JetBrainsMono-Regular.ttf")),
        cpui::FontSpec::Bytes(include_bytes!("../assets/JetBrainsMono-Medium.ttf")),
        cpui::FontSpec::Bytes(include_bytes!("../assets/JetBrainsMono-SemiBold.ttf")),
    ];
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_background_is_the_token_value() {
        assert_eq!(dark().0.background, Color::hex(0x0E0F11));
        assert!(dark().0.is_dark());
    }

    #[test]
    fn light_background_is_the_token_value() {
        assert_eq!(light().0.background, Color::hex(0xFAF8F4));
        assert!(!light().0.is_dark());
    }

    #[test]
    fn body_size_is_fixed_across_platforms() {
        assert_eq!(dark().0.font_size, 13.0);
        assert_eq!(light().0.font_size, 13.0);
    }
}
