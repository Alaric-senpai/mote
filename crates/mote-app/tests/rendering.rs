// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen render smoke tests for the shell views.

use cpui::{Context, Offscreen};
use mote_app::theme;
use mote_app::{MoteApp, Screen};

fn render(screen: Screen, dark: bool) -> Vec<u32> {
    let (theme_value, _) = if dark { theme::dark() } else { theme::light() };
    let mut app = MoteApp::for_screen(screen);
    let mut target = Offscreen::with_fonts(1440.0, 1024.0, 1.0, &theme::fonts())
        .expect("offscreen target with embedded fonts");
    let mut ctx = Context::new(theme_value);
    ctx.frame(&mut target, &mut app);
    target.snapshot().pixels.clone()
}

#[test]
fn home_renders_at_the_reference_canvas() {
    let pixels = render(Screen::Home, true);
    assert_eq!(pixels.len(), 1440 * 1024);
    // The amber accent appears in the title bar dot and active rail item.
    let accent = 0xFF_F2_C8_79_u32;
    assert!(pixels.contains(&accent));
}

#[test]
fn gallery_renders_in_both_themes() {
    for dark in [true, false] {
        let pixels = render(Screen::Gallery, dark);
        assert_eq!(pixels.len(), 1440 * 1024);
        assert!(pixels.iter().any(|&pixel| pixel != 0));
    }
}
