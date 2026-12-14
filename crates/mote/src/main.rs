// SPDX-License-Identifier: GPL-3.0-or-later

//! Mote: a fast, free and open-source desktop Git client.

#![forbid(unsafe_code)]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("Mote {}", mote_version::version());
        return;
    }
    if let Err(error) = mote_app::run() {
        eprintln!("Mote failed to start: {error}");
        std::process::exit(1);
    }
}
