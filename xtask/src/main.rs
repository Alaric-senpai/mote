// SPDX-License-Identifier: GPL-3.0-or-later

//! Automation for the Mote workspace.
//!
//! Every command runs from a laptop exactly as it runs in continuous
//! integration. Commands that depend on machinery not yet present return a
//! clear error and a non-zero exit status instead of pretending to succeed.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

const CONVENTIONAL_TYPES: [&str; 10] = [
    "feat", "fix", "perf", "refactor", "docs", "test", "build", "ci", "chore", "revert",
];

const FORBIDDEN_WORDS: [&str; 20] = [
    "phase", "gate", "batch", "wip", "tmp", "stitch", "design", "designs", "screen", "agent",
    "claude", "llm", "todo", "fixme", "hack", "misc", "stuff", "oops", "g0", "g10",
];

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(command) = args.first().map(String::as_str) else {
        print_usage();
        return Err("a command is required".to_owned());
    };

    match command {
        "test" => test(&args[1..]),
        "clippy" => clippy(),
        "ci" => ci(),
        "bench" => bench(&args[1..]),
        "fixtures" => fixtures(&args[1..]),
        "design" => design(&args[1..]),
        "progress" => not_implemented("progress", "status reporting is not wired yet"),
        "phase-todos" => phase_todos(),
        "lint-commits" => lint_commits(args.get(1).map_or("HEAD", String::as_str)),
        "promote" => not_implemented("promote", "promotion requires completed checks on dev"),
        "advisories" => not_implemented("advisories", "the advisory report is not wired yet"),
        "release" => release(&args[1..]),
        "dist" => dist(&args[1..]),
        "keys" => keys(&args[1..]),
        "licenses" => not_implemented("licenses", "cargo-about is not wired yet"),
        "help" | "--help" | "-h" => {
            print_usage();
            Ok(())
        }
        other => Err(format!("unknown command `{other}`; run `cargo xtask help`")),
    }
}

fn print_usage() {
    println!(
        "Usage: cargo xtask <command>\n\
         \n\
         Commands:\n\
         \x20 test [--all]                 Test changed crates, or the whole workspace\n\
         \x20 clippy                       Lint the whole workspace with warnings denied\n\
         \x20 ci                           Run the local continuous integration checks\n\
         \x20 bench [--quick|--baseline|--json <file>]\n\
         \x20 fixtures [--quick] [--force] [--output <dir>]\n\
         \x20 design shot|diff|check       Render and compare interface screens\n\
         \x20 progress                     Print project status\n\
         \x20 phase-todos                  List deferred-capability comments\n\
         \x20 lint-commits [<range>]       Validate commit messages and sign-offs\n\
         \x20 promote                      Open the integration-to-production pull request\n\
         \x20 advisories                   Create or update the advisory report\n\
         \x20 release prepare|verify       Prepare or verify a release\n\
         \x20 dist <step>                 Package the application\n\
         \x20 keys <command>               Manage signing keys\n\
         \x20 licenses                     Generate third-party notices"
    );
}

fn not_implemented(command: &str, reason: &str) -> Result<(), String> {
    Err(format!("not yet implemented: `{command}`: {reason}"))
}

/// Runs a program, inheriting the current environment, and fails on a
/// non-zero exit status.
fn run_program(program: &str, args: &[&str]) -> Result<(), String> {
    println!("+ {program} {}", args.join(" "));
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|error| format!("failed to start `{program}`: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{program}` exited with {status}"))
    }
}

/// Runs a program and returns its standard output as text.
fn capture(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("failed to start `{program}`: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("`{program}` failed: {stderr}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The crate directory names and their package names.
const CRATES: [(&str, &str); 11] = [
    ("mote", "mote"),
    ("mote-app", "mote-app"),
    ("mote-core", "mote-core"),
    ("mote-gitcli", "mote-gitcli"),
    ("mote-accounts", "mote-accounts"),
    ("mote-providers", "mote-providers"),
    ("mote-workspace", "mote-workspace"),
    ("mote-terminal", "mote-terminal"),
    ("mote-config", "mote-config"),
    ("mote-update", "mote-update"),
    ("mote-version", "mote-version"),
];

fn test(args: &[String]) -> Result<(), String> {
    if args.iter().any(|arg| arg == "--all") {
        return run_program("cargo", &["test", "--workspace"]);
    }

    let packages = changed_packages()?;
    if packages.is_empty() {
        println!("no changed crates detected; testing the whole workspace");
        return run_program("cargo", &["test", "--workspace"]);
    }

    let mut args = vec!["test"];
    for package in &packages {
        args.push("-p");
        args.push(package);
    }
    println!("testing changed crates: {}", packages.join(", "));
    run_program("cargo", &args)
}

/// Maps files changed against `HEAD` to the crates that contain them.
fn changed_packages() -> Result<Vec<String>, String> {
    if Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .output()
        .map(|output| !output.status.success())
        .unwrap_or(true)
    {
        return Ok(Vec::new());
    }

    let mut paths = capture("git", &["diff", "--name-only", "HEAD"])?;
    paths.push('\n');
    paths.push_str(&capture(
        "git",
        &["ls-files", "--others", "--exclude-standard"],
    )?);

    let mut packages = BTreeSet::new();
    for line in paths.lines().filter(|line| !line.is_empty()) {
        if let Some(rest) = line.strip_prefix("crates/")
            && let Some((directory, _)) = rest.split_once('/')
        {
            for (candidate, package) in CRATES {
                if directory == candidate {
                    packages.insert(package.to_owned());
                }
            }
        }
    }
    Ok(packages.into_iter().collect())
}

fn clippy() -> Result<(), String> {
    run_program(
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    )
}

fn ci() -> Result<(), String> {
    run_program("cargo", &["fmt", "--all", "--", "--check"])?;
    clippy()?;
    run_program("cargo", &["test", "--workspace"])?;

    println!("+ cargo doc --workspace --no-deps (with RUSTDOCFLAGS=-D warnings)");
    let status = Command::new("cargo")
        .args(["doc", "--workspace", "--no-deps"])
        .env("RUSTDOCFLAGS", "-D warnings")
        .status()
        .map_err(|error| format!("failed to start `cargo`: {error}"))?;
    if !status.success() {
        return Err(format!("`cargo doc` exited with {status}"));
    }

    run_program("cargo", &["deny", "check"])?;
    run_program("cargo", &["build", "--release", "-p", "mote"])?;

    if Path::new("sites/package.json").exists() {
        run_in("pnpm", &["install", "--frozen-lockfile"], "sites")?;
        run_in("pnpm", &["build"], "sites")?;
        run_in("pnpm", &["lint"], "sites")?;
    }

    if Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
    {
        lint_commits("HEAD")?;
    } else {
        println!("no commits to validate yet");
    }

    println!("all checks passed");
    Ok(())
}

/// Generates the repositories the engine benchmarks and tests run against.
fn fixtures(args: &[String]) -> Result<(), String> {
    let mut command: Vec<&str> = vec![
        "run",
        "-q",
        "--release",
        "-p",
        "mote-core",
        "--example",
        "fixtures",
        "--",
    ];
    command.extend(args.iter().map(String::as_str));
    run_program("cargo", &command)
}

struct BenchOptions {
    quick: bool,
    baseline: bool,
    json: Option<String>,
}

fn parse_bench_options(args: &[String]) -> Result<BenchOptions, String> {
    let mut options = BenchOptions {
        quick: false,
        baseline: false,
        json: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--quick" => options.quick = true,
            "--baseline" => options.baseline = true,
            "--json" => {
                index += 1;
                options.json = Some(
                    args.get(index)
                        .ok_or_else(|| "`--json` needs a file name".to_owned())?
                        .clone(),
                );
            }
            other => return Err(format!("unknown bench option `{other}`")),
        }
        index += 1;
    }
    Ok(options)
}

/// Runs a command and returns its standard output, showing both streams.
fn run_and_capture(program: &str, args: &[&str]) -> Result<String, String> {
    println!("+ {program} {}", args.join(" "));
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("failed to start `{program}`: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    print!("{stdout}");
    eprint!("{stderr}");
    if !output.status.success() {
        return Err(format!("`{program}` exited with {}", output.status));
    }
    Ok(stdout.into_owned())
}

struct Budgets {
    target: Vec<(String, f64)>,
    has_windows_baseline: bool,
}

fn parse_budgets(text: &str) -> Budgets {
    let mut target = Vec::new();
    let mut has_windows_baseline = false;
    let mut section = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_owned();
            if section == "baseline.windows" {
                has_windows_baseline = true;
            }
            continue;
        }
        if section == "target"
            && let Some((key, value)) = line.split_once('=')
            && let Ok(budget) = value.trim().parse::<f64>()
        {
            target.push((key.trim().to_owned(), budget));
        }
    }
    Budgets {
        target,
        has_windows_baseline,
    }
}

fn update_baseline(
    text: &str,
    measurements: &[(String, f64)],
    windows: bool,
) -> Result<String, String> {
    let section = if windows {
        "baseline.windows"
    } else {
        "baseline"
    };
    let header = format!("[{section}]");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let existing = lines.iter().position(|line| line.trim() == header);
    let Some(start) = existing else {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push(header);
        if windows {
            lines.push("machine = \"Windows x86_64\"".to_owned());
        }
        for (key, value) in measurements {
            lines.push(format!("{key} = {value:.3}"));
        }
        return Ok(format!("{}\n", lines.join("\n")));
    };

    let mut end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| line.trim().starts_with('['))
        .map(|(index, _)| index)
        .unwrap_or(lines.len());
    for (key, value) in measurements {
        let found = (start + 1..end).find(|&index| {
            let line = lines[index].trim();
            line.strip_prefix(key.as_str())
                .is_some_and(|rest| rest.trim_start().starts_with('=') || rest.starts_with(' '))
        });
        if let Some(index) = found {
            lines[index] = format!("{key} = {value:.3}");
        } else {
            lines.insert(end, format!("{key} = {value:.3}"));
            end += 1;
        }
    }
    Ok(format!("{}\n", lines.join("\n")))
}

fn bench(args: &[String]) -> Result<(), String> {
    let options = parse_bench_options(args)?;
    let fixture_args: Vec<&str> = if options.quick {
        vec!["--quick"]
    } else {
        vec![]
    };
    let mut fixture_command: Vec<&str> = vec![
        "run",
        "-q",
        "--release",
        "-p",
        "mote-core",
        "--example",
        "fixtures",
        "--",
    ];
    fixture_command.extend(&fixture_args);
    run_program("cargo", &fixture_command)?;

    let mut engine_args: Vec<String> = vec!["--fixtures".to_owned(), "target/fixtures".to_owned()];
    if options.quick {
        engine_args.push("--quick".to_owned());
    }
    if let Some(json) = &options.json {
        engine_args.push("--json".to_owned());
        engine_args.push(json.clone());
    }
    let mut command: Vec<String> = vec![
        "run".to_owned(),
        "-q".to_owned(),
        "--release".to_owned(),
        "-p".to_owned(),
        "mote-core".to_owned(),
        "--example".to_owned(),
        "bench_engine".to_owned(),
        "--".to_owned(),
    ];
    command.extend(engine_args);
    let command_refs: Vec<&str> = command.iter().map(String::as_str).collect();
    let output = run_and_capture("cargo", &command_refs)?;

    let mut measurements: Vec<(String, f64)> = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=')
            && let Ok(value) = value.trim().parse::<f64>()
        {
            measurements.push((key.trim().to_owned(), value));
        }
    }
    if measurements.is_empty() {
        return Err("the benchmark runner reported no measurements".to_owned());
    }

    let budgets_path = Path::new("benches/budgets.toml");
    let budgets_text = fs::read_to_string(budgets_path)
        .map_err(|error| format!("reading benches/budgets.toml: {error}"))?;
    let budgets = parse_budgets(&budgets_text);

    if options.baseline {
        let updated = update_baseline(&budgets_text, &measurements, cfg!(windows))?;
        fs::write(budgets_path, updated)
            .map_err(|error| format!("writing benches/budgets.toml: {error}"))?;
        println!("recorded baselines in benches/budgets.toml");
    }

    let gate = !(cfg!(windows) && !budgets.has_windows_baseline);
    if cfg!(windows) && !budgets.has_windows_baseline {
        println!(
            "notice: no Windows-specific baseline is recorded in benches/budgets.toml; \
             reporting Windows measurements without failing the job"
        );
    }

    let mut failures = Vec::new();
    println!("benchmark results:");
    for (key, value) in &measurements {
        match budgets.target.iter().find(|(name, _)| name == key) {
            Some((_, budget)) => {
                let failed = gate && value > budget;
                let status = if failed {
                    failures.push(format!("{key}: {value:.3} exceeds the target {budget:.3}"));
                    "FAIL"
                } else if gate {
                    "PASS"
                } else {
                    "NOT GATED"
                };
                println!("  {key}: {value:.3} (target {budget:.3}) {status}");
            }
            None => println!("  {key}: {value:.3} (no target)"),
        }
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "benchmark budgets failed:\n{}",
            failures
                .iter()
                .map(|failure| format!("  {failure}"))
                .collect::<Vec<_>>()
                .join("\n")
        ))
    }
}

fn run_in(program: &str, args: &[&str], directory: &str) -> Result<(), String> {
    println!("+ (cd {directory} && {program} {})", args.join(" "));
    let status = Command::new(program)
        .args(args)
        .current_dir(directory)
        .status()
        .map_err(|error| format!("failed to start `{program}`: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{program}` in `{directory}` exited with {status}"))
    }
}

/// A screen the offscreen renderer can draw, with its reference image.
struct ShotScreen {
    id: &'static str,
    view: &'static str,
    reference: &'static str,
}

const SHOT_SCREENS: &[ShotScreen] = &[
    ShotScreen {
        id: "27",
        view: "branches",
        reference: "designs/app/27-branches-manager.png",
    },
    ShotScreen {
        id: "28",
        view: "compare",
        reference: "designs/app/28-branch-compare.png",
    },
    ShotScreen {
        id: "29",
        view: "merge",
        reference: "designs/app/29-merge-dialog.png",
    },
    ShotScreen {
        id: "30",
        view: "dialogs",
        reference: "designs/app/30-reset-revert-and-cherry-pick-dialogs.png",
    },
    ShotScreen {
        id: "38",
        view: "menus",
        reference: "designs/app/38-context-menus.png",
    },
    ShotScreen {
        id: "51",
        view: "hooks",
        reference: "designs/app/51-git-hooks.png",
    },
    ShotScreen {
        id: "52",
        view: "filetree",
        reference: "designs/app/52-file-tree-browser.png",
    },
    ShotScreen {
        id: "01",
        view: "home",
        reference: "designs/app/01-home.png",
    },
    ShotScreen {
        id: "21",
        view: "history",
        reference: "designs/app/21-file-history-blame.png",
    },
    ShotScreen {
        id: "22",
        view: "submodules",
        reference: "designs/app/22-submodules-lfs.png",
    },
    ShotScreen {
        id: "23",
        view: "reflog",
        reference: "designs/app/23-reflog-recovery.png",
    },
    ShotScreen {
        id: "25",
        view: "settings",
        reference: "designs/app/25-repository-settings-remotes.png",
    },
    ShotScreen {
        id: "26",
        view: "bisect",
        reference: "designs/app/26-git-bisect.png",
    },
    ShotScreen {
        id: "20",
        view: "tag",
        reference: "designs/app/20-tag-release-manager.png",
    },
    ShotScreen {
        id: "19",
        view: "stash",
        reference: "designs/app/19-stash-patch-manager.png",
    },
    ShotScreen {
        id: "16",
        view: "rebase",
        reference: "designs/app/16-interactive-rebase.png",
    },
    ShotScreen {
        id: "08",
        view: "conflict",
        reference: "designs/app/08-conflict-resolver.png",
    },
    ShotScreen {
        id: "04",
        view: "changes",
        reference: "designs/app/04-changes-diff-viewer.png",
    },
    ShotScreen {
        id: "00",
        view: "gallery",
        reference: "designs/tokens/00-design-scheme.png",
    },
    ShotScreen {
        id: "03",
        view: "workspace",
        reference: "designs/app/03-repository-workspace.png",
    },
    ShotScreen {
        id: "14",
        view: "workspace",
        reference: "designs/app/14-repository-workspace-light.png",
    },
    ShotScreen {
        id: "02",
        view: "repositories",
        reference: "designs/app/02-repositories.png",
    },
    ShotScreen {
        id: "07",
        view: "worktrees",
        reference: "designs/app/07-worktrees.png",
    },
    ShotScreen {
        id: "13",
        view: "multi-workspace",
        reference: "designs/app/13-multi-repo-workspaces.png",
    },
    ShotScreen {
        id: "37",
        view: "switcher",
        reference: "designs/app/37-create-worktree-and-switcher.png",
    },
    ShotScreen {
        id: "41",
        view: "cross-search",
        reference: "designs/app/41-cross-repo-search-results.png",
    },
    ShotScreen {
        id: "46",
        view: "workspace-editor",
        reference: "designs/app/46-workspace-editor.png",
    },
    ShotScreen {
        id: "47",
        view: "bulk-results",
        reference: "designs/app/47-bulk-operation-results.png",
    },
    ShotScreen {
        id: "17",
        view: "onboarding",
        reference: "designs/app/17-onboarding.png",
    },
];

fn shot_screen(id: &str) -> Result<&'static ShotScreen, String> {
    SHOT_SCREENS
        .iter()
        .find(|screen| screen.id == id || screen.view == id)
        .ok_or_else(|| format!("unknown screen `{id}`; known: 00, 01, home, gallery"))
}

fn shot_path(screen: &ShotScreen, theme: &str) -> String {
    format!("target/design/{}-{}.png", screen.id, theme)
}

fn render_shot(screen: &ShotScreen, theme: &str) -> Result<String, String> {
    let out = shot_path(screen, theme);
    if let Some(parent) = Path::new(&out).parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("creating {}: {error}", parent.display()))?;
    }
    run_program(
        "cargo",
        &[
            "run",
            "-q",
            "-p",
            "mote-app",
            "--example",
            "design_shot",
            "--",
            &out,
            theme,
            screen.view,
        ],
    )?;
    Ok(out)
}

fn theme_arg_optional(args: &[String]) -> Option<String> {
    let mut theme = None;
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--theme"
            && let Some(value) = args.get(index + 1)
        {
            theme = Some(value.clone());
        }
        index += 1;
    }
    theme
}

fn theme_arg(args: &[String]) -> String {
    theme_arg_optional(args).unwrap_or_else(|| "dark".to_owned())
}

fn diff_images(rendered: &str, reference: &str) -> Result<(f64, f64), String> {
    let rendered_bytes = fs::read(rendered).map_err(|e| format!("reading {rendered}: {e}"))?;
    let reference_bytes = fs::read(reference).map_err(|e| format!("reading {reference}: {e}"))?;
    let (width, height, a) =
        cpui_render::png::decode(&rendered_bytes, 4_000_000).map_err(str::to_owned)?;
    let (ref_width, ref_height, b) =
        cpui_render::png::decode(&reference_bytes, 4_000_000).map_err(str::to_owned)?;
    if (width, height) != (ref_width, ref_height) {
        return Err(format!(
            "size mismatch: rendered {width}x{height}, reference {ref_width}x{ref_height}"
        ));
    }
    // Compare colour channels individually: the decoded images are RGBA
    // bytes, so each pixel contributes three channel differences. A
    // difference above 16 in a channel is a visible difference.
    let mut total: u64 = 0;
    let mut differing: u64 = 0;
    let mut channels: u64 = 0;
    for (pixel_a, pixel_b) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0.iter()) {
        for index in 0..3 {
            let delta = u64::from(pixel_a[index].abs_diff(pixel_b[index]));
            total += delta;
            channels += 1;
            if delta > 16 {
                differing += 1;
            }
        }
    }
    let mean = if channels == 0 {
        0.0
    } else {
        total as f64 / channels as f64
    };
    let percent = if channels == 0 {
        0.0
    } else {
        differing as f64 * 100.0 / channels as f64
    };
    Ok((mean, percent))
}

fn design(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("shot") => {
            if args.iter().skip(1).any(|arg| arg == "--all") {
                let explicit = theme_arg_optional(&args[1..]);
                let themes: Vec<String> = match explicit {
                    Some(theme) => vec![theme],
                    None => vec!["dark".to_owned(), "light".to_owned()],
                };
                for screen in SHOT_SCREENS {
                    for theme in &themes {
                        let out = render_shot(screen, theme)?;
                        println!("wrote {out}");
                    }
                }
                return Ok(());
            }
            let id = args
                .get(1)
                .ok_or("usage: cargo xtask design shot <screen-id>|--all [--theme dark|light]")?;
            let screen = shot_screen(id)?;
            let theme = theme_arg(&args[1..]);
            let out = render_shot(screen, &theme)?;
            println!("wrote {out}");
            Ok(())
        }
        Some("diff") => {
            let id = args
                .get(1)
                .ok_or("usage: cargo xtask design diff <screen-id> [--theme dark|light]")?;
            let screen = shot_screen(id)?;
            let theme = theme_arg(&args[1..]);
            let rendered = shot_path(screen, &theme);
            if !Path::new(&rendered).exists() {
                render_shot(screen, &theme)?;
            }
            let (mean, percent) = diff_images(&rendered, screen.reference)?;
            println!(
                "{} ({theme}): mean channel difference {mean:.2}, {percent:.2}% of channels differ by more than 16",
                screen.id
            );
            Ok(())
        }
        Some("check") => {
            // Screens recorded as matched in designs/MANIFEST.md must stay
            // within tolerance; pending screens are reported only.
            const MAX_MEAN: f64 = 12.0;
            const MAX_PERCENT: f64 = 15.0;
            let manifest = fs::read_to_string("designs/MANIFEST.md")
                .map_err(|e| format!("reading designs/MANIFEST.md: {e}"))?;
            let matched = |id: &str| {
                manifest.lines().any(|line| {
                    line.starts_with(&format!("| {id} |")) && line.contains(" matched ")
                })
            };
            let mut failures: Vec<String> = Vec::new();
            for screen in SHOT_SCREENS {
                for theme in ["dark", "light"] {
                    let out = render_shot(screen, theme)?;
                    println!("{out}");
                }
                let rendered = shot_path(screen, "dark");
                let is_matched = matched(screen.id);
                match diff_images(&rendered, screen.reference) {
                    Ok((mean, percent)) => {
                        println!(
                            "  {} dark vs reference: mean {mean:.2}, {percent:.2}% channels differ >16",
                            screen.id
                        );
                        if is_matched && (mean > MAX_MEAN || percent > MAX_PERCENT) {
                            failures.push(format!(
                                "{} exceeds tolerance: mean {mean:.2} > {MAX_MEAN} or {percent:.2}% > {MAX_PERCENT}%",
                                screen.id
                            ));
                        }
                    }
                    Err(error) => {
                        println!("  {} dark vs reference: {error}", screen.id);
                        if is_matched {
                            failures.push(format!("{} could not be compared: {error}", screen.id));
                        }
                    }
                }
            }
            if failures.is_empty() {
                Ok(())
            } else {
                Err(format!(
                    "design check failed:\n{}",
                    failures
                        .iter()
                        .map(|failure| format!("  {failure}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                ))
            }
        }
        _ => Err("usage: cargo xtask design shot|diff|check [--theme dark|light]".to_owned()),
    }
}

fn release(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("prepare") => {
            not_implemented("release prepare", "release automation is not wired yet")
        }
        Some("verify") => not_implemented("release verify", "release automation is not wired yet"),
        _ => Err("usage: cargo xtask release prepare|verify".to_owned()),
    }
}

fn dist(args: &[String]) -> Result<(), String> {
    match args.first() {
        Some(_) => not_implemented("dist", "packaging is not wired yet"),
        None => Err("usage: cargo xtask dist <step>".to_owned()),
    }
}

fn keys(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("generate-update-key") => {
            let path = args.get(1).ok_or_else(|| {
                "usage: cargo xtask keys generate-update-key <seed-file>".to_owned()
            })?;
            generate_update_key(Path::new(path))
        }
        Some("verify") => verify_update_key(),
        Some(other) => Err(format!(
            "unknown keys command `{other}`; expected generate-update-key or verify"
        )),
        None => Err("usage: cargo xtask keys <command>".to_owned()),
    }
}

/// Writes a fresh 32-byte Ed25519 seed to `path` and prints its public key.
///
/// The seed is the private signing key. It is written with owner-only
/// permissions, never overwrites an existing file, and must be moved into the
/// offline backup and the repository secret immediately; only the printed
/// public key belongs in `crates/mote-update/keys/update-public-key.txt`.
fn generate_update_key(path: &Path) -> Result<(), String> {
    use std::io::{Read, Write};

    let mut seed = [0u8; mote_update::PUBLIC_KEY_LENGTH];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut seed))
        .map_err(|error| format!("cannot read system entropy: {error}"))?;

    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|error| format!("cannot create {}: {error}", path.display()))?;
    writeln!(file, "{}", mote_update::to_hex(&seed))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;

    let public = mote_update::public_key_from_seed(&seed);
    println!("private seed written to {}", path.display());
    println!("public key (commit to crates/mote-update/keys/update-public-key.txt):");
    println!("{}", mote_update::to_hex(&public));
    println!(
        "store the seed in the UPDATE_SIGNING_KEY secret and an offline backup, then delete the file"
    );
    Ok(())
}

/// Reports whether the committed update public key is configured and valid.
fn verify_update_key() -> Result<(), String> {
    match mote_update::public_key() {
        Ok(key) => {
            println!("update public key {}", mote_update::to_hex(&key));
            Ok(())
        }
        Err(error) => Err(format!("update public key is not usable: {error}")),
    }
}

/// Lists comments that defer a capability to a later stage.
///
/// A comment matches when it contains `Phase <n> (<name>):`. The command only
/// reports; a release gate decides whether any match blocks it.
fn phase_todos() -> Result<(), String> {
    let files = capture("git", &["ls-files"])?;
    let mut found: Vec<(u32, String, usize, String)> = Vec::new();

    for file in files.lines() {
        let path = Path::new(file);
        // AGENTS.md is the specification itself, not source: it legitimately
        // quotes the deferred-capability comment format as an example.
        if file == "AGENTS.md" || !is_source_file(path) {
            continue;
        }
        let Ok(bytes) = fs::read(path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        for (index, line) in text.lines().enumerate() {
            if let Some(number) = phase_number(line) {
                found.push((number, file.to_owned(), index + 1, line.trim().to_owned()));
            }
        }
    }

    if found.is_empty() {
        println!("no deferred-capability comments");
        return Ok(());
    }

    found.sort();
    let mut current = None;
    for (number, file, line, text) in &found {
        if current != Some(*number) {
            println!("Phase {number}:");
            current = Some(*number);
        }
        println!("  {file}:{line}: {text}");
    }
    println!("\n{} comment(s) found", found.len());
    Ok(())
}

fn phase_number(line: &str) -> Option<u32> {
    let rest = line.split_once("Phase ")?.1;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() || !rest[digits.len()..].starts_with(" (") {
        return None;
    }
    digits.parse().ok()
}

fn is_source_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some(
            "rs" | "toml"
                | "ts"
                | "tsx"
                | "js"
                | "jsx"
                | "css"
                | "md"
                | "yml"
                | "yaml"
                | "json"
                | "html"
        )
    )
}

/// Validates Conventional Commits, the sign-off trailer and the forbidden
/// wording on every commit in `range`, and on `PR_TITLE` when it is set.
fn lint_commits(range: &str) -> Result<(), String> {
    let format = "--format=%x1e%H%x1f%B";
    let output = capture("git", &["log", format, range])?;
    let mut failures = Vec::new();
    let mut checked = 0_usize;

    for record in output
        .split('\u{1e}')
        .filter(|record| !record.trim().is_empty())
    {
        let (hash, body) = record
            .split_once('\u{1f}')
            .ok_or_else(|| "failed to parse the commit log".to_owned())?;
        let hash = hash.trim();
        checked += 1;
        for problem in validate_commit(body) {
            failures.push(format!("{hash}: {problem}"));
        }
    }

    if checked == 0 {
        println!("no commits in range `{range}`");
    }

    if let Ok(title) = env::var("PR_TITLE")
        && !title.trim().is_empty()
    {
        checked += 1;
        // The prescribed titles for a promotion or a release are not
        // Conventional Commit subjects; they still carry the forbidden
        // wording check below.
        let prescribed = title.trim() == "Update main with verified changes from dev"
            || title.trim().starts_with("Release v");
        if !prescribed {
            for problem in validate_subject(&title) {
                failures.push(format!("pull request title: {problem}"));
            }
        }
        for problem in forbidden_wording(&title) {
            failures.push(format!("pull request title: {problem}"));
        }
    }

    if failures.is_empty() {
        println!("validated {checked} commit message(s)");
        return Ok(());
    }

    for failure in &failures {
        eprintln!("{failure}");
    }
    Err(format!("{} problem(s) found", failures.len()))
}

fn validate_commit(body: &str) -> Vec<String> {
    let mut problems = validate_subject(body);
    problems.extend(forbidden_wording(body));

    let signed = body
        .lines()
        .any(|line| line.trim_end().starts_with("Signed-off-by: "));
    if !signed {
        problems.push("missing `Signed-off-by:` trailer".to_owned());
    }
    problems
}

fn validate_subject(body: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let subject = body.lines().next().unwrap_or_default().trim();

    if subject.is_empty() {
        problems.push("empty commit message".to_owned());
        return problems;
    }
    if subject.chars().count() > 72 {
        problems.push(format!(
            "subject is {} characters; the limit is 72",
            subject.chars().count()
        ));
    }
    if subject.ends_with('.') {
        problems.push("subject ends with a period".to_owned());
    }

    let (prefix, description) = match subject.split_once(": ") {
        Some(parts) => parts,
        None => {
            problems.push("subject must read `<type>(<scope>): <description>`".to_owned());
            return problems;
        }
    };

    let (kind, scope) = match prefix.split_once('(') {
        Some((kind, rest)) => match rest.strip_suffix(')') {
            Some(scope) => (kind, Some(scope)),
            None => {
                problems.push(format!("unclosed scope in `{prefix}`"));
                return problems;
            }
        },
        None => (prefix, None),
    };

    if !CONVENTIONAL_TYPES.contains(&kind) {
        problems.push(format!("`{kind}` is not an accepted commit type"));
    }
    if let Some(scope) = scope
        && (scope.is_empty()
            || !scope.chars().all(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
            }))
    {
        problems.push(format!(
            "scope `{scope}` must be lowercase words joined by hyphens"
        ));
    }
    if description.trim().is_empty() {
        problems.push("subject has no description".to_owned());
    }
    problems
}

fn forbidden_wording(body: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for token in body.split(|character: char| !character.is_ascii_alphanumeric()) {
        let token = token.to_ascii_lowercase();
        if token.is_empty() {
            continue;
        }
        let blocked = FORBIDDEN_WORDS.contains(&token.as_str())
            || (token.len() >= 2
                && token.starts_with('g')
                && token[1..]
                    .chars()
                    .all(|character| character.is_ascii_digit()));
        if blocked {
            problems.push(format!("forbidden wording `{token}`"));
        }
    }
    problems
}
