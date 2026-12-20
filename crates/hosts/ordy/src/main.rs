// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program `ordy`: it composes the command tree with the process's command line and variables, writes the one output, and holds no logic.
//!
//! This is the one place that writes to standard output or standard error
//! (OUT-001). It composes the engine from its adapters, the working trees
//! of git's repositories, which no variable of the process changes,
//! Ruff's parser, the reader of projects' files and the cache on disk, in
//! the folder that [`CACHE_DIR`] names or else the user's own place for
//! caches, with as many threads as the machine runs at once, fewer where
//! [`THREADS`] asks for fewer, and hands the command
//! tree over that engine the words after the program's name and the value
//! of the variable that asks for a form, each as the process gives it with
//! no byte replaced, and its own version, the one that its manifest states.
//! It writes each note of the answer to standard error, one line each, then
//! the text that comes back to the stream that the answer names, and exits
//! with the answer's status: a note that cannot be written changes neither
//! the text nor the status. A write that the system refuses, as to a pipe whose
//! reader has gone, is one note on standard error when that can be written,
//! and exit `1`. A stream that was closed, or that cannot be written to, when
//! the program started is not detected: the standard library reports a write
//! to it as done.

use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Arc;

/// The variable of the process that lowers the number of threads that list a working tree and read a codebase's files.
const THREADS: &str = "ORDY_THREADS";

/// The variable of the process that names the cache's folder.
const CACHE_DIR: &str = "ORDY_CACHE_DIR";

/// Returns the caches of the folder that the process's variables place, for a run that begins now: none where they place none, as for a process given no `HOME`, so that the cache is placed by the variables alone.
#[expect(
    clippy::disallowed_methods,
    reason = "the host reads the clock once, the time at which the run began, which the cache trusts a file's stamp by"
)]
fn caches() -> cache_disk::DiskCaches {
    let variables = cache_disk::Variables {
        cache_dir: std::env::var_os(CACHE_DIR),
        xdg_cache_home: std::env::var_os("XDG_CACHE_HOME"),
        local_app_data: std::env::var_os("LOCALAPPDATA"),
        home: std::env::var_os("HOME").map(std::path::PathBuf::from),
    };
    let folder = cache_disk::folder(&variables, cache_disk::System::THIS);
    cache_disk::DiskCaches::new(folder, std::time::SystemTime::now())
}

/// Runs the program, and returns the exit status: the answer's own, or `1` when the answer could not be written.
#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this is the one writer of the one output, of the answer's notes, and of the one note of a write that failed"
)]
fn main() -> ExitCode {
    let words: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let setting = std::env::var_os(cli::OUTPUT);
    let available = std::thread::available_parallelism().ok();
    let threads = run::Threads::of(available, std::env::var_os(THREADS).as_deref());
    let engine = run::Building::new(run::Outside {
        trees: tree_git::Repositories::on(threads.get()),
        parser: parse_ruff::Ruff,
        projects: project_files::ProjectFiles,
        caches: caches(),
        threads,
    })
    .recorded_by(recordings_files::RecordingFiles);
    let answered = cli::answer(
        &cli::tree(Arc::new(engine)),
        &words,
        setting.as_deref(),
        env!("CARGO_PKG_VERSION"),
    );
    if !answered.notes().is_empty() {
        let mut stderr = std::io::stderr().lock();
        let noted = answered
            .notes()
            .iter()
            .try_for_each(|note| writeln!(stderr, "{note}"));
        let _ = noted.and_then(|()| stderr.flush());
    }
    let text = answered.text();
    let written = match answered.stream() {
        cli::Stream::Output => {
            let mut stdout = std::io::stdout().lock();
            stdout
                .write_all(text.as_bytes())
                .and_then(|()| stdout.flush())
        }
        cli::Stream::Error => {
            let mut stderr = std::io::stderr().lock();
            stderr
                .write_all(text.as_bytes())
                .and_then(|()| stderr.flush())
        }
    };
    match written {
        Ok(()) => ExitCode::from(answered.exit()),
        Err(failed) => {
            let mut stderr = std::io::stderr().lock();
            let _ = writeln!(stderr, "note: `ordy` could not write its output: {failed}.");
            ExitCode::from(1)
        }
    }
}
