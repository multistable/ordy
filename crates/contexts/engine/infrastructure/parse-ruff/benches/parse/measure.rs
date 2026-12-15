// SPDX-License-Identifier: MIT OR Apache-2.0
//! The clock, and the ways of reading a set of files that the tree's report
//! times: on one thread, keeping each file's time, and on every thread; and
//! the two readings that it times, the extractor's and the bare parse. Each
//! thread that reads is given the stack that the parser states, since the
//! extractor reads on the thread that calls it.

use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use ordy_parse_ruff::{Ruff, extract};
use ports::Parser as _;
use ruff_python_ast::PythonVersion;
use ruff_python_parser::{Mode, ParseOptions, parse_unchecked};

/// Reads `bytes` into their facts, as the extractor does.
pub(crate) fn whole(bytes: &[u8]) {
    black_box(extract(black_box(bytes)));
}

/// Reads `bytes` with the parser alone, under the extractor's grammar, and
/// lets the tree go: what the extractor adds is the difference. Bytes that
/// are not UTF-8 are not read.
pub(crate) fn bare(bytes: &[u8]) {
    if let Ok(text) = std::str::from_utf8(black_box(bytes)) {
        let options = ParseOptions::from(Mode::Module).with_target_version(PythonVersion::PY315);
        black_box(parse_unchecked(text, options));
    }
}

/// Returns the clock's present reading.
#[expect(
    clippy::disallowed_methods,
    reason = "a benchmark measures the machine's own clock, and nothing else reads it"
)]
pub(crate) fn now() -> Instant {
    Instant::now()
}

/// Reads each of `files` once on this thread with `read`, and returns how
/// long each took, in the order of the files.
pub(crate) fn each(files: &[Vec<u8>], read: fn(&[u8])) -> Vec<Duration> {
    files
        .iter()
        .map(|bytes| {
            let start = now();
            read(bytes);
            start.elapsed()
        })
        .collect()
}

/// Reads `files` over `copies` times on `threads` threads, each thread
/// taking the next file that no thread has taken, and returns how long the
/// whole took; a thread that the system refuses leaves its files to the
/// others.
pub(crate) fn all(files: &[Vec<u8>], copies: usize, threads: usize) -> Duration {
    let next = AtomicUsize::new(0);
    let total = files.len() * copies;
    let start = now();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let _ = std::thread::Builder::new()
                .stack_size(Ruff.stack())
                .spawn_scoped(scope, || {
                    loop {
                        let taken = next.fetch_add(1, Ordering::Relaxed);
                        if taken >= total {
                            break;
                        }
                        if let Some(bytes) = files.get(taken % files.len().max(1)) {
                            whole(bytes);
                        }
                    }
                });
        }
    });
    start.elapsed()
}

/// Runs `work` on each index below `count`, on `threads` threads, each
/// thread taking the next index that no thread has taken, and returns how
/// long the whole took and what each index gave, in the order of the
/// indexes; an index whose thread stopped, or that no thread took, gives
/// nothing.
pub(crate) fn spread<T: Send>(
    count: usize,
    threads: usize,
    work: impl Fn(usize) -> T + Sync,
) -> (Duration, Vec<T>) {
    let next = AtomicUsize::new(0);
    let start = now();
    let mut done: Vec<(usize, T)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .filter_map(|_| {
                std::thread::Builder::new()
                    .stack_size(Ruff.stack())
                    .spawn_scoped(scope, || {
                        let mut mine = Vec::new();
                        loop {
                            let taken = next.fetch_add(1, Ordering::Relaxed);
                            if taken >= count {
                                break mine;
                            }
                            mine.push((taken, work(taken)));
                        }
                    })
                    .ok()
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap_or_default())
            .collect()
    });
    let took = start.elapsed();
    done.sort_by_key(|(at, _)| *at);
    (took, done.into_iter().map(|(_, value)| value).collect())
}

/// Returns the shortest of `passes` runs of `run`, and what that run
/// returned beside its time.
pub(crate) fn best<T>(
    passes: usize,
    mut run: impl FnMut() -> (Duration, T),
) -> Option<(Duration, T)> {
    (0..passes).map(|_| run()).min_by_key(|(took, _)| *took)
}

/// Returns the time below which `share` per cent of `times` fall, `times`
/// sorted from the shortest.
pub(crate) fn share(times: &[Duration], share: usize) -> Duration {
    let at = times.len().saturating_sub(1) * share / 100;
    times.get(at).copied().unwrap_or_default()
}

/// Returns `count` over `took` in a second, or 0 for no time.
pub(crate) fn rate(count: usize, took: Duration) -> f64 {
    let seconds = took.as_secs_f64();
    if seconds > 0.0 {
        number(count) / seconds
    } else {
        0.0
    }
}

/// Returns `count` as a float, saturated at the largest `u32`.
fn number(count: usize) -> f64 {
    u32::try_from(count).map_or(f64::from(u32::MAX), f64::from)
}
