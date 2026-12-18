// SPDX-License-Identifier: MIT OR Apache-2.0
//! A program that answers, for each commit of a list, what a migration of the repository's import-linter contracts keeps: the contracts checked in the compatible reading, the migration written in process with no file written, and the rules that it writes checked in the native reading against the commit itself, naming every rule and every breach, with the counts of the ignored imports and the milliseconds of each step.
//!
//! Run it as `cargo run --release -p ordy --example migrated --
//! <repository> <commits> <cache> <folder>`: `repository` the top of a
//! repository's working tree; `commits` a file of one commit a line, each
//! by its full id, read from the history with no checkout; `cache` the
//! folder that the engine keeps its graphs and facts in; and `folder` the
//! folder that it writes four files into, each made anew. `compatible.jsonl`
//! holds a first line, the number of commits, `{"commits":<n>}`, and then a
//! line for each commit, `{"commit":<id>,"compatible":<the result>}`, the
//! result a `compatible.v0` that names the commit as the revision read,
//! or `{"commit":<id>,"refused":<reason>}`.
//! `migrations.jsonl` holds a line for each commit,
//! `{"commit":<id>,"migration":<the result>}`, the result a `migration.v0`
//! with every item of each list, or `{"commit":<id>,"refused":<reason>}`.
//! `records.jsonl` holds the `record.v1` of each commit whose migration is
//! checked: the rules that it writes judged in place of the commit's own
//! declarations, against the commit as its base, so that each breach is
//! owed, and every rule and breach named. `steps.jsonl` holds a line for
//! each commit: the milliseconds of each step on the clock, `compatible`,
//! `migration` and `record`, the reason of the first step refused, a check
//! that refuses the change among them with the words that refuse it, and the
//! counts of the ignored imports that the migration gives. A check that
//! refuses for a child that is no layer of a unit that declares a
//! contract's rule is no step refused: it is how that contract is broken,
//! and `tools/replay` reads it so. It exits 1 where a step is refused at any
//! commit, and 2 where its words or its file do not read, or a file cannot
//! be written. It is a program of the tree's own, for its history's
//! figures, and no part of `ordy`.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Instant, SystemTime};

/// The engine of the program `ordy`.
type Ordy = run::Building<
    tree_git::Repositories,
    parse_ruff::Ruff,
    project_files::ProjectFiles,
    cache_disk::DiskCaches,
    recordings_files::RecordingFiles,
>;

/// The version that the program writes in what it answers.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns the engine of the program `ordy`, its caches in `cache`, for a
/// run that began at `begun`.
fn engine(cache: &Path, begun: SystemTime) -> Ordy {
    let available = std::thread::available_parallelism().ok();
    let threads = run::Threads::of(available, None);
    run::Building::new(run::Outside {
        trees: tree_git::Repositories::on(threads.get()),
        parser: parse_ruff::Ruff,
        projects: project_files::ProjectFiles,
        caches: cache_disk::DiskCaches::new(Some(cache.to_path_buf()), begun),
        threads,
    })
    .recorded_by(recordings_files::RecordingFiles)
}

/// The lines that the program writes of one commit, one for each file.
struct Lines {
    /// The line of the compatible reading.
    compatible: String,
    /// The line of the migration.
    migration: String,
    /// The record, where the migration was checked.
    record: Option<String>,
    /// The line of the steps.
    steps: String,
    /// Whether a step was refused.
    refused: bool,
}

/// Returns the milliseconds since `started`, on the clock `now`.
fn since(started: Instant, now: &dyn Fn() -> Instant) -> u128 {
    now().duration_since(started).as_millis()
}

/// Returns the lines of the commit `commit` of the repository at
/// `repository`, asked of the engine that `engine` makes, whose caches are
/// in `cache`, on the clock `now`.
fn lines(
    engine: &dyn Fn() -> Ordy,
    repository: &str,
    commit: &str,
    now: &dyn Fn() -> Instant,
) -> Lines {
    let asked = run::Asked::at(repository).at_revision(commit);
    let plain = engine();
    let started = now();
    let checked = run::check(&plain, &asked, None, VERSION);
    let compatible_ms = since(started, now);
    let compatible = match &checked {
        Ok(checked) => format!(
            "{{\"commit\":\"{commit}\",\"compatible\":{}}}",
            checked.value()
        ),
        Err(refused) => format!(
            "{{\"commit\":\"{commit}\",\"refused\":\"{}\"}}",
            refused.refusal.reason()
        ),
    };
    let started = now();
    let migrating = run::migrate(&plain, &asked, None, VERSION);
    let migration_ms = since(started, now);
    let (migration, counts) = match &migrating {
        Ok(migrating) => {
            let whole = migrating.whole.value();
            (
                format!("{{\"commit\":\"{commit}\",\"migration\":{whole}}}"),
                whole.get("ignores").map(ToString::to_string),
            )
        }
        Err(refused) => (
            format!(
                "{{\"commit\":\"{commit}\",\"refused\":\"{}\"}}",
                refused.refusal.reason()
            ),
            None,
        ),
    };
    let (record, record_ms, refusal) = match migrating {
        Ok(migrating) => {
            let declaring = engine().declaring(migrating.texts);
            let started = now();
            let native = run::native(
                &declaring,
                &asked,
                Some(commit),
                (run::Named::Every, VERSION),
            );
            let record_ms = since(started, now);
            match native {
                Ok(native) => {
                    let refusal = refusing(&native.record, &migrating.whole);
                    (Some(native.record.value().to_string()), record_ms, refusal)
                }
                Err(refused) => (None, record_ms, Some(refused.refusal.reason().to_owned())),
            }
        }
        Err(refused) => (None, 0, Some(refused.refusal.reason().to_owned())),
    };
    let refusal = checked
        .err()
        .map(|refused| refused.refusal.reason().to_owned())
        .or(refusal);
    let refused = refusal.is_some();
    let refusal = refusal.map_or_else(|| "null".to_owned(), |reason| format!("\"{reason}\""));
    let counts = counts.unwrap_or_else(|| "null".to_owned());
    let steps = format!(
        "{{\"commit\":\"{commit}\",\"ms\":{{\"compatible\":{compatible_ms},\"migration\":{migration_ms},\"record\":{record_ms}}},\"refused\":{refusal},\"ignores\":{counts}}}"
    );
    Lines {
        compatible,
        migration,
        record,
        steps,
        refused,
    }
}

/// Returns why the check refuses the change that `record`, of the rules of
/// `migration`, records, or none where it does not: the words of the
/// findings of its declarations that refuse it, each once, but for a child
/// that is no layer of a unit that declares a rule of a migrated contract,
/// which breaks that contract and refuses no step. One of a unit that
/// declares no such rule is named, though compat may find it undeclared too;
/// `faults` of `tools/replay/src/compatible/fold.rs` states the two cases.
fn refusing(record: &formats::Record, migration: &formats::Migration) -> Option<String> {
    let written: BTreeSet<&str> = migration
        .contracts
        .items()
        .iter()
        .filter(|contract| contract.became == formats::Became::Migrated)
        .flat_map(|contract| contract.rules.iter().map(String::as_str))
        .collect();
    let breaks = |finding: &formats::DeclarationFinding| {
        finding.says == "not_exhaustive"
            && record.rules.items().iter().any(|rule| {
                written.contains(rule.id.as_str())
                    && rule.declared.as_ref() == Some(&finding.declared)
            })
    };
    let refusals: Vec<_> = record
        .declarations
        .iter()
        .filter(|finding| finding.refuses)
        .collect();
    if !record.refuses {
        return None;
    }
    if refusals.is_empty() {
        return Some("the check refuses the change".to_owned());
    }
    let words: BTreeSet<&str> = refusals
        .into_iter()
        .filter(|finding| !breaks(finding))
        .map(|finding| finding.says.as_str())
        .collect();
    let words: Vec<&str> = words.into_iter().collect();
    (!words.is_empty()).then(|| format!("the check refuses the change: {}", words.join(", ")))
}

/// Returns each commit of `listed`, one a line, or none where a line that
/// holds something is no commit's full id: forty or sixty-four of `0` to
/// `9` and `a` to `f`.
fn commits(listed: &str) -> Option<Vec<&str>> {
    let full = |commit: &&str| {
        matches!(commit.len(), 40 | 64)
            && commit
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    };
    let lines = listed
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());
    lines.map(|line| Some(line).filter(full)).collect()
}

/// Writes `lines` into the folder `folder`, each file made anew.
///
/// # Errors
///
/// The system's, where a file cannot be written.
fn written(folder: &Path, lines: &[Lines]) -> std::io::Result<()> {
    let count = lines.len();
    let mut compatible = vec![format!("{{\"commits\":{count}}}")];
    compatible.extend(lines.iter().map(|each| each.compatible.clone()));
    let migrations: Vec<String> = lines.iter().map(|each| each.migration.clone()).collect();
    let records: Vec<String> = lines
        .iter()
        .filter_map(|each| each.record.clone())
        .collect();
    let steps: Vec<String> = lines.iter().map(|each| each.steps.clone()).collect();
    for (name, each) in [
        ("compatible.jsonl", compatible),
        ("migrations.jsonl", migrations),
        ("records.jsonl", records),
        ("steps.jsonl", steps),
    ] {
        let text = each.iter().fold(String::new(), |mut text, line| {
            text.push_str(line);
            text.push('\n');
            text
        });
        std::fs::write(folder.join(name), text)?;
    }
    Ok(())
}

/// Runs the program, and returns its status.
#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: a program of the tree's own writes its files, and reads the clock for its figures and the caches' start"
)]
fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let mut stderr = std::io::stderr().lock();
    let [repository, listed, cache, folder] = words.as_slice() else {
        let _ = writeln!(
            stderr,
            "migrated: give a repository, a file of commits, a cache's folder and a folder to write in"
        );
        return ExitCode::from(2);
    };
    let Ok(listed) = std::fs::read_to_string(listed) else {
        let _ = writeln!(stderr, "migrated: the file of commits does not read");
        return ExitCode::from(2);
    };
    let Some(commits) = commits(&listed) else {
        let _ = writeln!(stderr, "migrated: a line is no commit's full id");
        return ExitCode::from(2);
    };
    let (cache, begun) = (Path::new(cache), SystemTime::now());
    let made = || engine(cache, begun);
    let answered: Vec<Lines> = commits
        .iter()
        .map(|commit| lines(&made, repository, commit, &Instant::now))
        .collect();
    if let Err(error) = written(Path::new(folder), &answered) {
        let _ = writeln!(stderr, "migrated: a file is not written: {error}");
        return ExitCode::from(2);
    }
    if answered.iter().any(|each| each.refused) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
