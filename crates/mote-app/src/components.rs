// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared controls built from the design tokens.

use cpui::{Color, IconName, Rect, Ui};

use crate::theme;

/// Tone of a status pill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Amber accent.
    Accent,
    /// Green.
    Success,
    /// Red.
    Danger,
    /// Blue informational.
    Info,
    /// Neutral grey.
    Neutral,
}

fn tone_colours(ui: &Ui<'_>, tone: Tone) -> (Color, Color) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    match tone {
        Tone::Accent => (theme.accent.alpha(0.16), theme.accent),
        Tone::Success => (palette.added.alpha(0.16), palette.added),
        Tone::Danger => (palette.removed.alpha(0.16), palette.removed),
        Tone::Info => (palette.info.alpha(0.16), palette.info),
        Tone::Neutral => (theme.muted, theme.muted_foreground),
    }
}

/// A small rounded status pill with subtle fill.
pub fn status_pill(ui: &mut Ui<'_>, label: &str, tone: Tone) {
    let (fill, foreground) = tone_colours(ui, tone);
    ui.container(cpui::Style::row())
        .rounded(9.0)
        .bg(fill)
        .px(8.0)
        .py(2.0)
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(11.0).text_color(foreground);
        });
}

/// A compact bordered monospaced pill, used for handles and branches.
pub fn mono_pill(ui: &mut Ui<'_>, label: &str) {
    let border = ui.theme().border;
    let foreground = ui.theme().muted_foreground;
    ui.container(cpui::Style::row())
        .rounded(4.0)
        .border(1.0, border)
        .px(6.0)
        .py(1.0)
        .items_center()
        .children(|ui| {
            ui.text(label).mono().text_size(11.0).text_color(foreground);
        });
}

/// A circular initials avatar holding the full two-letter initials.
pub fn initials_avatar(ui: &mut Ui<'_>, initials: &str, size: f32) {
    let theme = ui.theme();
    ui.container(cpui::Style::row())
        .w(size)
        .h(size)
        .rounded(size / 2.0)
        .bg(theme.muted)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(initials)
                .font_semibold()
                .text_size(8.0)
                .text_color(theme.muted_foreground);
        });
}

/// A filled dot, for example the presence indicator or a graph node.
pub fn dot(ui: &mut Ui<'_>, colour: Colour, size: f32) {
    ui.canvas(size, size).paint(move |p| {
        p.rounded(Rect::new(0.0, 0.0, size, size), size / 2.0, colour.0);
    });
}

/// A newtype so a colour can move into the paint closure by value.
#[derive(Debug, Clone, Copy)]
pub struct Colour(pub Color);

/// A glowing head dot: a filled centre with a softer halo.
pub fn head_dot(ui: &mut Ui<'_>, colour: Color) {
    ui.canvas(14.0, 14.0).paint(move |p| {
        p.rounded(Rect::new(0.0, 0.0, 14.0, 14.0), 7.0, colour.alpha(0.25));
        p.rounded(Rect::new(4.0, 4.0, 6.0, 6.0), 3.0, colour);
    });
}

/// The dot-orbit loader: three dots on a short orbit.
pub fn dot_orbit(ui: &mut Ui<'_>, colour: Color) {
    ui.canvas(24.0, 24.0).paint(move |p| {
        p.rounded(Rect::new(10.0, 1.0, 4.0, 4.0), 2.0, colour);
        p.rounded(Rect::new(18.0, 16.0, 4.0, 4.0), 2.0, colour.alpha(0.6));
        p.rounded(Rect::new(2.0, 16.0, 4.0, 4.0), 2.0, colour.alpha(0.3));
    });
}

/// File status letter, coloured by kind.
pub fn file_status(ui: &mut Ui<'_>, letter: &str) {
    let owned = ui.theme();
    let palette = theme::palette_for(&owned);
    let colour = match letter {
        "A" => palette.added,
        "M" => palette.modified,
        "D" => palette.removed,
        "R" => palette.renamed,
        _ => palette.conflict,
    };
    ui.text(letter)
        .mono()
        .font_semibold()
        .text_size(12.0)
        .text_color(colour);
}

/// An icon button with a tooltip naming its action.
pub fn icon_button(ui: &mut Ui<'_>, icon: IconName, tooltip: &str) {
    let _ = ui
        .button("")
        .ghost()
        .small()
        .icon(icon)
        .tooltip(tooltip.to_owned())
        .clicked();
}

/// A keyboard shortcut hint at the end of a control: one pill holding the
/// whole combination, as in the title bar search field.
pub fn shortcut_hint(ui: &mut Ui<'_>, keys: &str) {
    let border = ui.theme().border;
    let foreground = ui.theme().muted_foreground;
    ui.container(cpui::Style::row())
        .rounded(4.0)
        .border(1.0, border)
        .px(6.0)
        .py(1.0)
        .items_center()
        .children(|ui| {
            ui.text(keys).text_size(11.0).text_color(foreground);
        });
}

/// The four-squares grid glyph for the workspaces rail entry, drawn directly
/// because the bundled icon set has no equivalent.
pub fn grid_icon(ui: &mut Ui<'_>, colour: Color) {
    ui.canvas(20.0, 20.0).paint(move |p| {
        for (x, y) in [(1.5, 1.5), (10.5, 1.5), (1.5, 10.5), (10.5, 10.5)] {
            let s = 8.0;
            p.line((x, y), (x + s, y), 1.4, colour);
            p.line((x + s, y), (x + s, y + s), 1.4, colour);
            p.line((x + s, y + s), (x, y + s), 1.4, colour);
            p.line((x, y + s), (x, y), 1.4, colour);
        }
    });
}

/// The prompt-and-underscore glyph for the terminal rail entry, drawn
/// directly because the bundled terminal glyph does not match the design.
pub fn terminal_icon(ui: &mut Ui<'_>, colour: Color) {
    ui.canvas(20.0, 20.0).paint(move |p| {
        p.line((4.0, 4.5), (10.0, 10.0), 1.6, colour);
        p.line((10.0, 10.0), (4.0, 15.5), 1.6, colour);
        p.line((12.0, 15.5), (18.0, 15.5), 1.6, colour);
    });
}
