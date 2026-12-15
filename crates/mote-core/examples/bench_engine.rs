// SPDX-License-Identifier: GPL-3.0-or-later

//! Measures the engine operations that carry a performance budget.
//!
//! The example prints one `key=value` line per measurement. `cargo xtask bench`
//! reads those lines and compares them with `benches/budgets.toml`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use mote_core::{blame, diff, graph, repo, status};

/// How many commits one graph page holds.
const PAGE: usize = 60;

struct Options {
    fixtures: PathBuf,
    quick: bool,
    json: Option<PathBuf>,
}

struct Measurement {
    key: &'static str,
    value: f64,
    unit: &'static str,
    note: &'static str,
}

impl Measurement {
    fn line(&self) -> String {
        format!("{}={:.3}", self.key, self.value)
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let options = parse(std::env::args().skip(1))?;
    let mut measurements = Vec::new();

    measurements.push(open_first_page(&options)?);
    measurements.push(graph_scroll(&options)?);
    measurements.push(status_many_files(&options)?);
    measurements.extend(micro_timings(&options)?);

    for measurement in &measurements {
        println!("{}", measurement.line());
        println!(
            "# {}: {} {}",
            measurement.key, measurement.note, measurement.unit
        );
    }
    if let Some(path) = &options.json {
        write_json(path, &measurements)?;
    }
    Ok(())
}

fn parse(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        fixtures: PathBuf::from("target/fixtures"),
        quick: false,
        json: None,
    };
    let mut args = args.peekable();
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--quick" => options.quick = true,
            "--fixtures" => {
                options.fixtures = args
                    .next()
                    .map(PathBuf::from)
                    .ok_or_else(|| "`--fixtures` needs a directory".to_owned())?;
            }
            "--json" => {
                options.json = Some(
                    args.next()
                        .map(PathBuf::from)
                        .ok_or_else(|| "`--json` needs a file name".to_owned())?,
                );
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option `{other}`"));
            }
            other => options.fixtures = PathBuf::from(other),
        }
    }
    Ok(options)
}

fn open(repository: &Path) -> Result<repo::Repo, String> {
    repo::open(repository).map_err(|error| format!("{}: {error}", repository.display()))
}

fn fixture(options: &Options, name: &str) -> PathBuf {
    options.fixtures.join(name)
}

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// Repeats a measurement and keeps the fastest run, so unrelated load on the
/// machine cannot inflate a figure that describes the engine itself.
fn fastest<F: FnMut() -> Result<Duration, String>>(mut run: F) -> Result<Duration, String> {
    let mut best = Duration::MAX;
    for _ in 0..5 {
        best = best.min(run()?);
    }
    Ok(best)
}

fn open_first_page(options: &Options) -> Result<Measurement, String> {
    let path = fixture(options, "medium");
    let elapsed = fastest(|| {
        let started = Instant::now();
        let repository = open(&path)?;
        let commits = graph::load_range(&repository, 0, 200)
            .map_err(|error| format!("loading the first page: {error}"))?;
        let elapsed = started.elapsed();
        if commits.len() < 200 {
            return Err(format!(
                "the medium fixture holds {} commits, expected at least 200",
                commits.len()
            ));
        }
        Ok(elapsed)
    })?;
    Ok(Measurement {
        key: "open_repository_first_two_hundred_commits_ms",
        value: millis(elapsed),
        unit: "ms",
        note: "open the repository and read the first 200 commits",
    })
}

fn graph_scroll(options: &Options) -> Result<Measurement, String> {
    let path = fixture(options, "graph-100k");
    let repository = open(&path)?;
    // The first page opens the graph; scrolling then asks for each following
    // page in turn and the slowest one is the frame the reader waits for.
    graph::load_chunk(&repository, 0, PAGE)
        .map_err(|error| format!("opening the graph: {error}"))?;
    let pages = if options.quick { 4 } else { 20 };
    let worst = fastest(|| {
        let mut worst = Duration::ZERO;
        for index in 1..=pages {
            let skip = index * PAGE;
            let started = Instant::now();
            graph::load_chunk(&repository, skip, PAGE)
                .map_err(|error| format!("loading the page at {skip}: {error}"))?;
            worst = worst.max(started.elapsed());
        }
        Ok(worst)
    })?;
    Ok(Measurement {
        key: "graph_scroll_frame_ms",
        value: millis(worst),
        unit: "ms",
        note: "slowest page load while scrolling the commit graph",
    })
}

fn status_many_files(options: &Options) -> Result<Measurement, String> {
    let path = fixture(options, "files-50k");
    let repository = open(&path)?;
    let elapsed = fastest(|| {
        let started = Instant::now();
        let entries =
            status::status(&repository).map_err(|error| format!("reading status: {error}"))?;
        let elapsed = started.elapsed();
        let summary = status::summary(&entries);
        let total = summary.staged + summary.unstaged + summary.untracked + summary.conflicted;
        if total != 0 {
            return Err(format!(
                "the files fixture should be clean, but {total} paths were reported"
            ));
        }
        Ok(elapsed)
    })?;
    Ok(Measurement {
        key: "status_fifty_thousand_files_s",
        value: elapsed.as_secs_f64(),
        unit: "s",
        note: "read status across 50,000 tracked files",
    })
}

fn micro_timings(options: &Options) -> Result<Vec<Measurement>, String> {
    let path = fixture(options, "small");
    let repository = open(&path)?;
    let diff_time = fastest(|| {
        let started = Instant::now();
        diff::diff_refs_file(&repository, "HEAD~2", "HEAD", "README")
            .map_err(|error| format!("reading the diff: {error}"))?;
        Ok(started.elapsed())
    })?;
    let blame_time = fastest(|| {
        let started = Instant::now();
        blame::blame_file(&repository, "README")
            .map_err(|error| format!("reading blame: {error}"))?;
        Ok(started.elapsed())
    })?;

    Ok(vec![
        Measurement {
            key: "diff_file_ms",
            value: millis(diff_time),
            unit: "ms",
            note: "fastest diff of one file across two refs",
        },
        Measurement {
            key: "blame_file_ms",
            value: millis(blame_time),
            unit: "ms",
            note: "fastest blame of one file",
        },
    ])
}

fn write_json(path: &Path, measurements: &[Measurement]) -> Result<(), String> {
    let mut body = String::from("{\n");
    for (index, measurement) in measurements.iter().enumerate() {
        body.push_str(&format!(
            "  \"{}\": {:.3}{}\n",
            measurement.key,
            measurement.value,
            if index + 1 == measurements.len() {
                ""
            } else {
                ","
            }
        ));
    }
    body.push_str("}\n");
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    std::fs::write(path, body).map_err(|error| format!("{}: {error}", path.display()))
}
