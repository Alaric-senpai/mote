// SPDX-License-Identifier: GPL-3.0-or-later

//! Renders one view offscreen at the reference canvas and writes a PNG.
//!
//! Usage: design_shot <output.png> <dark|light> <home|gallery>

use std::env;
use std::fs;
use std::process::ExitCode;

use cpui::{Context, Offscreen};
use mote_app::{MoteApp, Screen};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 3 {
        eprintln!("usage: design_shot <output.png> <dark|light> <home|gallery>");
        return ExitCode::FAILURE;
    }
    let (path, appearance, view) = (&args[0], args[1].as_str(), args[2].as_str());
    let (theme, _) = match appearance {
        "dark" => mote_app::theme::dark(),
        "light" => mote_app::theme::light(),
        other => {
            eprintln!("unknown appearance `{other}`");
            return ExitCode::FAILURE;
        }
    };
    let screen = match view {
        "home" => Screen::Home,
        "gallery" => Screen::Gallery,
        other => {
            eprintln!("unknown view `{other}`");
            return ExitCode::FAILURE;
        }
    };

    let mut app = MoteApp::for_screen(screen);
    let mut target = match Offscreen::with_fonts(1440.0, 1024.0, 1.0, &mote_app::fonts()) {
        Ok(target) => target,
        Err(error) => {
            eprintln!("offscreen target failed: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut ctx = Context::new(theme);
    ctx.frame(&mut target, &mut app);

    let snapshot = target.snapshot();
    let mut rgba = Vec::with_capacity(snapshot.pixels.len() * 4);
    for pixel in &snapshot.pixels {
        rgba.push(((pixel >> 16) & 0xff) as u8);
        rgba.push(((pixel >> 8) & 0xff) as u8);
        rgba.push((pixel & 0xff) as u8);
        rgba.push(0xff);
    }
    let png = cpui_render::png::encode(snapshot.width, snapshot.height, &rgba);
    if let Some(parent) = std::path::Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = fs::create_dir_all(parent);
    }
    match fs::write(path, png) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("writing {path} failed: {error}");
            ExitCode::FAILURE
        }
    }
}
