// SPDX-License-Identifier: GPL-3.0-or-later

//! The token and component gallery: colours, type, spacing and controls.

use cpui::{Color, IconName, Style, Ui};

use crate::app::MoteApp;
use crate::components::{self, Colour, Tone};

/// Renders the gallery into the shell's content area.
pub fn gallery_view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.column().w_fill().h_fill().p(24.0).gap(16.0).children(|ui| {
        ui.row().w_fill().items_center().justify_between().children(|ui| {
            ui.column().gap(4.0).children(|ui| {
                ui.text("Mote — Design Scheme")
                    .font_semibold()
                    .text_size(28.0)
                    .text_color(theme.foreground);
                ui.text("CPU-rendered desktop Git client · Flat surfaces, 1px borders, no blur or glassmorphism, warm amber mote light")
                    .text_size(13.0)
                    .text_color(theme.muted_foreground);
            });
            ui.row().gap(8.0).children(|ui| {
                components::mono_pill(ui, "1440x1024 Desktop");
                components::mono_pill(ui, "Inter + JetBrains Mono");
                components::mono_pill(ui, "4px Grid · Compact");
            });
        });

        ui.row().w_fill().gap(12.0).items_start().children(|ui| {
            palette_card(ui, theme.is_dark());
            type_card(ui);
            spacing_card(ui);
        });

        ui.row().w_fill().gap(12.0).items_start().children(|ui| {
            controls_card(ui, app);
            states_card(ui, app);
        });
    });
}

fn card<'u, 'a>(ui: &'u mut Ui<'a>) -> cpui::Container<'u, 'a> {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(14.0)
        .gap(10.0)
}

fn swatch(ui: &mut Ui<'_>, label: &str, hex_label: &str, colour: Color) {
    let theme = ui.theme();
    ui.row().gap(8.0).items_center().children(|ui| {
        ui.container(Style::row())
            .w(28.0)
            .h(20.0)
            .rounded(4.0)
            .bg(colour)
            .border(1.0, theme.border);
        ui.column().children(|ui| {
            ui.text(label).text_size(12.0).text_color(theme.foreground);
            ui.text(hex_label)
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
    });
}

fn palette_card(ui: &mut Ui<'_>, dark: bool) {
    let (rows, title): (&[(&str, &str, u32)], &str) = if dark {
        (
            &[
                ("bg-base", "#0E0F11", 0x0E0F11),
                ("surface-1", "#141518", 0x141518),
                ("surface-2", "#1A1C20", 0x1A1C20),
                ("surface-3", "#22252A", 0x22252A),
                ("border", "#2A2D33", 0x2A2D33),
                ("accent", "#F2C879", 0xF2C879),
                ("text-primary", "#E8E6E1", 0xE8E6E1),
                ("text-secondary", "#A3A29D", 0xA3A29D),
            ],
            "Dark palette",
        )
    } else {
        (
            &[
                ("bg-base", "#FAF8F4", 0xFAF8F4),
                ("surface-1", "#FFFFFF", 0xFFFFFF),
                ("surface-2", "#F3F0EA", 0xF3F0EA),
                ("surface-3", "#EAE6DE", 0xEAE6DE),
                ("border", "#DDD8CE", 0xDDD8CE),
                ("accent", "#B9791A", 0xB9791A),
                ("text-primary", "#1D1C1A", 0x1D1C1A),
                ("text-secondary", "#5E5C57", 0x5E5C57),
            ],
            "Light palette",
        )
    };
    let fg = ui.theme().foreground;
    card(ui).children(|ui| {
        ui.text(title)
            .font_semibold()
            .text_size(16.0)
            .text_color(fg);
        for (label, hex_label, value) in rows {
            swatch(ui, label, hex_label, Color::hex(*value));
        }
        ui.row().gap(6.0).items_center().children(|ui| {
            components::dot(ui, Colour(Color::hex(0xF2C879)), 8.0);
            components::head_dot(ui, Color::hex(0xF2C879));
            components::dot_orbit(ui, Color::hex(0xF2C879));
            let muted = fg;
            let _ = muted;
            ui.icon(IconName::GitBranch).size(16.0).text_color(fg);
        });
    });
}

fn type_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    card(ui).children(|ui| {
        ui.text("Typography")
            .font_semibold()
            .text_size(16.0)
            .text_color(theme.foreground);
        ui.text("Good evening")
            .font_semibold()
            .text_size(28.0)
            .text_color(theme.foreground);
        ui.text("Page title")
            .font_semibold()
            .text_size(20.0)
            .text_color(theme.foreground);
        ui.text("Section title")
            .font_semibold()
            .text_size(16.0)
            .text_color(theme.foreground);
        ui.text("Emphasis")
            .font_medium()
            .text_size(14.0)
            .text_color(theme.foreground);
        ui.text("Body text at thirteen pixels.")
            .text_size(13.0)
            .text_color(theme.foreground);
        ui.text("Dense text at twelve pixels.")
            .text_size(12.0)
            .text_color(theme.muted_foreground);
        ui.text("a94f2c1")
            .mono()
            .text_size(12.0)
            .text_color(theme.accent);
    });
}

fn spacing_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    card(ui).children(|ui| {
        ui.text("Spacing and shape")
            .font_semibold()
            .text_size(16.0)
            .text_color(theme.foreground);
        for line in [
            "4px grid",
            "Chip radius 4 · Button radius 6 · Card radius 10",
            "Dense row 28 · List item 32",
            "Titlebar 36 · Status bar 24",
            "Flat 1px borders — shadow only on popovers",
        ] {
            ui.text(line)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
        }
        ui.row().gap(8.0).items_center().children(|ui| {
            ui.kbd("Ctrl");
            ui.kbd("K");
            components::status_pill(ui, "Review requested", Tone::Accent);
            components::status_pill(ui, "Clean", Tone::Success);
            components::file_status(ui, "M");
        });
    });
}

fn controls_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    card(ui).children(|ui| {
        ui.text("Core controls")
            .font_semibold()
            .text_size(16.0)
            .text_color(theme.foreground);
        ui.row().gap(8.0).items_center().children(|ui| {
            let _ = ui.button("Primary").primary().clicked();
            let _ = ui.button("Secondary").clicked();
            let _ = ui.button("Ghost").ghost().clicked();
            let _ = ui.button("Danger").danger().clicked();
            let _ = ui
                .button("Fetch all")
                .small()
                .icon(IconName::Refresh)
                .clicked();
        });
        ui.row().gap(8.0).items_center().children(|ui| {
            let _ = ui.button("Disabled").primary().disabled(true).clicked();
            crate::components::initials_avatar(ui, "EV", 26.0);
            crate::components::initials_avatar(ui, "AC", 26.0);
            let _ = ui.spinner();
            let _ = ui.progress(0.6);
        });
        ui.text_input(&mut app.search)
            .placeholder("Search or run a command...")
            .icon(IconName::Search);
    });
}

fn states_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    card(ui).children(|ui| {
        ui.text("Interactive states")
            .font_semibold()
            .text_size(16.0)
            .text_color(theme.foreground);
        let _ = ui.switch(&mut app.notify, "Notify on mentions");
        let _ = ui.checkbox(&mut app.compact_rows, "Compact rows");
        ui.segmented(&mut app.density_choice)
            .small()
            .children(|group| {
                group.item(0_u8, "Compact");
                group.item(1_u8, "Comfortable");
            });
        ui.row().gap(8.0).items_center().children(|ui| {
            components::status_pill(ui, "Token expiring", Tone::Accent);
            components::status_pill(ui, "Fetch error", Tone::Danger);
            components::status_pill(ui, "Assigned", Tone::Info);
            components::status_pill(ui, "Neutral", Tone::Neutral);
        });
    });
}
