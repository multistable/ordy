// SPDX-License-Identifier: MIT OR Apache-2.0
//! A program that holds, over ranges of a repository's history, what `ordy impact` answers with each head written from its base equal to what it answers with the head linked whole, every byte of the answer: one engine as the program `ordy` composes it, and one alike that links every head whole.
//!
//! Run it as `cargo run --release -p ordy --example history --
//! <repository> <ranges> <cache>`: `repository` the top of a repository's
//! working tree; `ranges` a file of one range a line, the head's commit and
//! then the base's, apart by a space; and `cache` the folder that both
//! engines keep their graphs and facts in, so that each base after the
//! first is the head that the engine linking whole kept before it. For each
//! range the engine that writes heads asks first, so that it never takes a
//! head that the other kept, then the other. It writes a line of JSON for
//! each range, its two commits, whether the two answers are the same bytes,
//! the status of the first and the wall time of each, then a line of the ranges, the differences
//! and how the first engine had each head; and exits 1 where any answer
//! differs, or where ranges were given and no head was written from its
//! base, so that answers alike because both engines linked every head
//! whole pass for nothing; and 2 where its words or its file do not read. It is a program
//! of the tree's own, for its history's figures, and no part of `ordy`.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

/// How an engine has the head of a range.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Heads {
    /// Written from its base where the base's layer of names answers.
    Written,
    /// Linked whole, every one.
    Linked,
}

/// The engine of the program `ordy`.
type Ordy = run::Building<
    tree_git::Repositories,
    parse_ruff::Ruff,
    project_files::ProjectFiles,
    cache_disk::DiskCaches,
    recordings_files::RecordingFiles,
>;

/// Returns the engine of the program `ordy`, its caches in `cache`, for a
/// run that began at `begun`, having each head as `heads` says.
fn engine(cache: &Path, begun: SystemTime, heads: Heads) -> Ordy {
    let available = std::thread::available_parallelism().ok();
    let threads = run::Threads::of(available, None);
    let engine = run::Building::new(run::Outside {
        trees: tree_git::Repositories::on(threads.get()),
        parser: parse_ruff::Ruff,
        projects: project_files::ProjectFiles,
        caches: cache_disk::DiskCaches::new(Some(cache.to_path_buf()), begun),
        threads,
    })
    .recorded_by(recordings_files::RecordingFiles);
    match heads {
        Heads::Written => engine,
        Heads::Linked => engine.linking_heads_whole(),
    }
}

/// Returns the text that `tree` answers of the change from `base` to `head`
/// in the repository at `repository`, its status, and the milliseconds that
/// it took by the clock `now`.
fn answer(
    tree: &cli::Tree,
    repository: &str,
    (head, base): (&str, &str),
    now: &dyn Fn() -> Instant,
) -> (String, u8, u128) {
    let words = ["impact", repository, "--at", head, "--base", base];
    let started = now();
    let answered = cli::answer(tree, &words, None, env!("CARGO_PKG_VERSION"));
    let took = now().duration_since(started).as_millis();
    (answered.text(), answered.exit(), took)
}

/// Returns the lines that the program writes of each range of `ranges` in
/// the repository at `repository`, asked of `from_base` and then of `whole`,
/// with how many ranges there were and how many answers differed; none
/// where a range is no head and base.
fn lines(
    (from_base, whole): (&cli::Tree, &cli::Tree),
    repository: &str,
    ranges: &str,
    now: &dyn Fn() -> Instant,
) -> Option<(Vec<String>, usize, usize)> {
    let (mut lines, mut count, mut differing) = (Vec::new(), 0_usize, 0_usize);
    for range in ranges.lines().filter(|line| !line.trim().is_empty()) {
        let (head, base) = range.split_once(' ')?;
        let (written, exit, written_ms) = answer(from_base, repository, (head, base), now);
        let (linked, _, linked_ms) = answer(whole, repository, (head, base), now);
        let same = written == linked;
        count += 1;
        differing += usize::from(!same);
        lines.push(format!(
            "{{\"head\":\"{head}\",\"base\":\"{base}\",\"same\":{same},\"exit\":{exit},\"written_ms\":{written_ms},\"linked_ms\":{linked_ms}}}"
        ));
    }
    Some((lines, count, differing))
}

/// Runs the program, and returns its status.
#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: a program of the tree's own writes its lines, and reads the clock for its figures and the caches' start"
)]
fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let mut stderr = std::io::stderr().lock();
    let [repository, ranges, cache] = words.as_slice() else {
        let _ = writeln!(
            stderr,
            "history: give a repository, a file of ranges and a cache's folder"
        );
        return ExitCode::from(2);
    };
    let Ok(ranges) = std::fs::read_to_string(ranges) else {
        let _ = writeln!(stderr, "history: the file of ranges does not read");
        return ExitCode::from(2);
    };
    let (cache, begun) = (Path::new(cache), SystemTime::now());
    let writing = Arc::new(engine(cache, begun, Heads::Written));
    let from_base = cli::tree(Arc::clone(&writing) as Arc<dyn run::Engine>);
    let whole = cli::tree(Arc::new(engine(cache, begun, Heads::Linked)));
    let Some((mut lines, count, differing)) =
        lines((&from_base, &whole), repository, &ranges, &Instant::now)
    else {
        let _ = writeln!(stderr, "history: a range is no head and base");
        return ExitCode::from(2);
    };
    let heads = writing.heads_had();
    let written = heads.get("written").copied().unwrap_or_default();
    let had: Vec<String> = heads
        .into_iter()
        .map(|(word, heads)| format!("\"{word}\":{heads}"))
        .collect();
    lines.push(format!(
        "{{\"ranges\":{count},\"differing\":{differing},\"heads\":{{{}}}}}",
        had.join(",")
    ));
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(format!("{}\n", lines.join("\n")).as_bytes());
    if count > 0 && written == 0 {
        let _ = writeln!(stderr, "history: no head was written from its base");
        return ExitCode::from(1);
    }
    if differing == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
