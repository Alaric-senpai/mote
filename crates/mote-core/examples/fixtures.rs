// SPDX-License-Identifier: GPL-3.0-or-later

//! Generates the repositories the engine benchmarks are measured against.
//!
//! Fixtures are expensive to build, so each one is kept once it exists and is
//! only rebuilt with `--force`. They live outside version control.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use git2::{Oid, Repository, Signature, Time};

/// The file mode recorded for every generated file.
const FILE_MODE: i32 = 0o100_644;
/// How many files share one directory in the large fixtures.
const FILES_PER_DIRECTORY: usize = 100;
/// Bumped whenever the generated layout changes, so cached fixtures rebuild.
const FORMAT: &str = "2";

/// One repository to generate.
struct Plan {
    name: &'static str,
    commits: usize,
    files: usize,
    checkout: bool,
    packed: bool,
}

/// Where the fixtures are written and how much of them to build.
struct Options {
    output: PathBuf,
    quick: bool,
    force: bool,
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = parse(&args)?;
    fs::create_dir_all(&options.output)
        .map_err(|error| format!("cannot create {}: {error}", options.output.display()))?;

    let mode = format!("{} {FORMAT}", if options.quick { "quick" } else { "full" });
    for plan in plans(&options) {
        let path = options.output.join(plan.name);
        let marker = options.output.join(format!(".{}.mode", plan.name));
        let recorded = fs::read_to_string(&marker).ok();
        if path.join(".git").is_dir()
            && !options.force
            && recorded.as_deref().map(str::trim) == Some(mode.as_str())
        {
            println!("{}: already generated ({mode})", plan.name);
            continue;
        }
        if path.exists() {
            fs::remove_dir_all(&path)
                .map_err(|error| format!("cannot clear {}: {error}", path.display()))?;
        }
        let started = Instant::now();
        generate(&path, &plan)?;
        fs::write(&marker, &mode)
            .map_err(|error| format!("cannot record {}: {error}", marker.display()))?;
        println!(
            "{}: {} commits, {} files in {:.1} s",
            plan.name,
            plan.commits,
            plan.files,
            started.elapsed().as_secs_f32()
        );
    }
    Ok(())
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        output: PathBuf::from("target/fixtures"),
        quick: false,
        force: false,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--quick" => options.quick = true,
            "--force" => options.force = true,
            "--output" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| "--output needs a directory".to_owned())?;
                options.output = PathBuf::from(value);
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option `{other}`"));
            }
            directory => options.output = PathBuf::from(directory),
        }
        index += 1;
    }
    Ok(options)
}

fn plans(options: &Options) -> Vec<Plan> {
    let scale = |full: usize, reduced: usize| {
        if options.quick { reduced } else { full }
    };
    vec![
        Plan {
            name: "small",
            commits: scale(200, 100),
            files: 20,
            checkout: true,
            packed: false,
        },
        Plan {
            name: "medium",
            commits: scale(5_000, 500),
            files: scale(500, 100),
            checkout: true,
            packed: false,
        },
        Plan {
            name: "graph-100k",
            commits: scale(100_000, 20_000),
            files: 20,
            checkout: false,
            packed: true,
        },
        Plan {
            name: "files-50k",
            commits: 1,
            files: scale(50_000, 10_000),
            checkout: true,
            packed: false,
        },
    ]
}

fn generate(path: &Path, plan: &Plan) -> Result<(), String> {
    let repository = Repository::init(path)
        .map_err(|error| format!("cannot create {}: {error}", path.display()))?;
    configure(&repository)?;
    let entries = build_files(&repository, plan.files)?;
    let last = build_history(&repository, plan.commits, &entries)?;
    let tree = repository
        .find_commit(last)
        .and_then(|commit| commit.tree())
        .map_err(|error| format!("cannot read the generated tree: {error}"))?;
    repository
        .reference("refs/heads/main", last, true, "fixtures")
        .map_err(|error| format!("cannot create the main branch: {error}"))?;
    if plan.checkout {
        let mut checkout = git2::build::CheckoutBuilder::new();
        checkout.force();
        repository
            .checkout_tree(tree.as_object(), Some(&mut checkout))
            .map_err(|error| format!("cannot check out the fixture: {error}"))?;
    }
    repository
        .set_head("refs/heads/main")
        .map_err(|error| format!("cannot select the main branch: {error}"))?;
    if plan.packed {
        pack(&repository)?;
    }
    Ok(())
}

/// Packs every reachable object into one pack and removes the loose copies.
///
/// Real repositories are packed; a chain of loose commit objects measures file
/// system latency rather than the graph walk. Packing also keeps the large
/// fixture small on disk.
fn pack(repository: &Repository) -> Result<(), String> {
    let mut walk = repository
        .revwalk()
        .map_err(|error| format!("cannot start the pack walk: {error}"))?;
    walk.push_head()
        .map_err(|error| format!("cannot walk from the head: {error}"))?;
    let mut builder = repository
        .packbuilder()
        .map_err(|error| format!("cannot start the pack builder: {error}"))?;
    builder
        .insert_walk(&mut walk)
        .map_err(|error| format!("cannot add the objects to the pack: {error}"))?;
    let pack_directory = repository.path().join("objects").join("pack");
    fs::create_dir_all(&pack_directory)
        .map_err(|error| format!("cannot create {}: {error}", pack_directory.display()))?;
    builder
        .write(&pack_directory, 0)
        .map_err(|error| format!("cannot write the pack: {error}"))?;
    let objects = repository.path().join("objects");
    let entries = fs::read_dir(&objects)
        .map_err(|error| format!("cannot list {}: {error}", objects.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read an object entry: {error}"))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.len() == 2 && entry.path().is_dir() {
            fs::remove_dir_all(entry.path())
                .map_err(|error| format!("cannot remove {}: {error}", entry.path().display()))?;
        }
    }
    Ok(())
}

fn configure(repository: &Repository) -> Result<(), String> {
    let mut config = repository
        .config()
        .map_err(|error| format!("cannot read the configuration: {error}"))?;
    for (key, value) in [
        ("user.name", "Mote Fixtures"),
        ("user.email", "fixtures@mote.invalid"),
        ("commit.gpgsign", "false"),
    ] {
        config
            .set_str(key, value)
            .map_err(|error| format!("cannot set `{key}`: {error}"))?;
    }
    Ok(())
}

/// A tree entry that every generated commit shares.
struct Entry {
    name: String,
    id: Oid,
    mode: i32,
}

/// Writes the blobs and directories that make up the fixture's file set.
fn build_files(repository: &Repository, files: usize) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    let mut written = 0;
    let mut directory = 0;
    while written < files {
        let count = FILES_PER_DIRECTORY.min(files - written);
        let mut builder = repository
            .treebuilder(None)
            .map_err(|error| format!("cannot start a directory: {error}"))?;
        for offset in 0..count {
            let name = format!("file-{:03}.txt", offset + 1);
            let content = format!("fixture line {}\n", written + offset);
            let id = repository
                .blob(content.as_bytes())
                .map_err(|error| format!("cannot write a blob: {error}"))?;
            builder
                .insert(name, id, FILE_MODE)
                .map_err(|error| format!("cannot add a file: {error}"))?;
        }
        let id = builder
            .write()
            .map_err(|error| format!("cannot write a directory: {error}"))?;
        entries.push(Entry {
            name: format!("dir-{directory:05}"),
            id,
            mode: 0o040_000,
        });
        written += count;
        directory += 1;
    }
    if entries.is_empty() {
        entries.push(Entry {
            name: "README".to_owned(),
            id: repository
                .blob(b"fixture\n")
                .map_err(|error| format!("cannot write a blob: {error}"))?,
            mode: FILE_MODE,
        });
    }
    Ok(entries)
}

/// Creates a chain of commits that all share `entries`, reusing every written
/// object so a long history stays cheap to generate.
fn build_history(
    repository: &Repository,
    commits: usize,
    entries: &[Entry],
) -> Result<Oid, String> {
    let mut parent: Option<Oid> = None;
    let mut last = Oid::ZERO_SHA1;
    let base = Time::new(1_700_000_000, 0);
    for index in 0..commits {
        let readme = repository
            .blob(format!("commit {index}\n").as_bytes())
            .map_err(|error| format!("cannot write a blob: {error}"))?;
        let mut builder = repository
            .treebuilder(None)
            .map_err(|error| format!("cannot start a tree: {error}"))?;
        for entry in entries {
            builder
                .insert(entry.name.as_str(), entry.id, entry.mode)
                .map_err(|error| format!("cannot add `{}`: {error}", entry.name))?;
        }
        builder
            .insert("README", readme, FILE_MODE)
            .map_err(|error| format!("cannot add the readme: {error}"))?;
        let tree_id = builder
            .write()
            .map_err(|error| format!("cannot write the tree: {error}"))?;
        let tree = repository
            .find_tree(tree_id)
            .map_err(|error| format!("cannot read the tree: {error}"))?;
        let time = Time::new(base.seconds() + index as i64 * 60, 0);
        let signature = Signature::new("Mote Fixtures", "fixtures@mote.invalid", &time)
            .map_err(|error| format!("cannot build a signature: {error}"))?;
        let message = format!("Commit {index}");
        let parents: Vec<git2::Commit<'_>> = match parent {
            Some(oid) => vec![
                repository
                    .find_commit(oid)
                    .map_err(|error| format!("cannot read the parent: {error}"))?,
            ],
            None => Vec::new(),
        };
        let parent_refs: Vec<&git2::Commit<'_>> = parents.iter().collect();
        last = repository
            .commit(None, &signature, &signature, &message, &tree, &parent_refs)
            .map_err(|error| format!("cannot create a commit: {error}"))?;
        parent = Some(last);
        if index % 10_000 == 0 && index > 0 {
            println!("  {index} commits");
        }
    }
    Ok(last)
}
