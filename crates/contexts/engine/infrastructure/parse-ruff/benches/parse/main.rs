// SPDX-License-Identifier: MIT OR Apache-2.0
//! Measures how fast the extractor reads Python into facts, beside the bare
//! parse: a tree of files, or the files a caller names, under the grammar
//! of Python 3.15.
//!
//! `parse <folder> [--passes <n>] [--faults]` finds every `.py` and `.pyi`
//! file under `folder`, leaving out each folder whose name opens with `.`
//! and every `__pycache__`, and prints one line for each measure, a name
//! and its value apart by a tab: what the files are, how many the grammar
//! admits and what their facts hold, then the times of each way of reading
//! them ([`tree`]), then each distinct message with its count. `--faults`
//! adds a line for each place that the grammar refuses and for each cap,
//! with its file and its line.
//!
//! `parse --named <file>...` reads each file named once and prints its
//! answer, so that a run of the program, timed from outside, is the floor of
//! an answer for the files a caller names: the process, its start, and the
//! reading of those files.
//!
//! A command line that it does not take, or a file or folder that it cannot
//! read, is one line on standard error and exit 2. It reads on a thread
//! with the stack that the parser states, and so does each thread of
//! `measure.rs`.

mod measure;
mod tree;

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use facts::ParseStatus;
use ordy_parse_ruff::{Ruff, extract};
use ports::Parser as _;

/// What the command line asks for.
enum Asked {
    /// Measure the tree under a folder.
    Tree {
        /// The folder.
        folder: PathBuf,
        /// How many times each warm way of reading is run; the best is kept.
        passes: usize,
        /// Whether each place that the grammar refuses gets its own line.
        faults: Faults,
    },
    /// Read the files named, once.
    Named(Vec<PathBuf>),
}

/// Whether the report names each place that the grammar refuses.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Faults {
    /// One line for each place.
    Listed,
    /// The counts alone.
    Counted,
}

/// Returns what `words`, the command line after the program's name, asks
/// for, or the sentence that says why it is not taken.
fn asked(words: &[String]) -> Result<Asked, String> {
    let usage = "Give a folder, with `--passes <n>` and `--faults` if wanted, or `--named` and the files to read.";
    let mut words = words.iter();
    let Some(first) = words.next() else {
        return Err(usage.to_owned());
    };
    if first == "--named" {
        let named: Vec<PathBuf> = words.map(PathBuf::from).collect();
        return if named.is_empty() {
            Err(usage.to_owned())
        } else {
            Ok(Asked::Named(named))
        };
    }
    let mut passes = 3;
    let mut faults = Faults::Counted;
    while let Some(word) = words.next() {
        match word.as_str() {
            "--faults" => faults = Faults::Listed,
            "--passes" => {
                passes = words
                    .next()
                    .and_then(|count| count.parse().ok())
                    .filter(|count| *count > 0)
                    .ok_or_else(|| "`--passes` takes a whole number above 0.".to_owned())?;
            }
            other => {
                return Err(format!(
                    "The word `{other}` is not one that the benchmark takes. {usage}"
                ));
            }
        }
    }
    Ok(Asked::Tree {
        folder: PathBuf::from(first),
        passes,
        faults,
    })
}

/// Returns the report on the files named: one line for each, its path and
/// its answer, and one more for each place that the grammar refuses.
fn named(paths: &[PathBuf]) -> Result<String, String> {
    let mut report = String::new();
    for path in paths {
        let bytes = std::fs::read(path)
            .map_err(|error| format!("The file `{}` cannot be read: {error}.", path.display()))?;
        let facts = extract(&bytes);
        let answer = match &facts.header.parse {
            ParseStatus::Valid => "valid".to_owned(),
            ParseStatus::NotUtf8 { offset } => format!("not-utf8\t{offset}"),
            ParseStatus::Invalid(places) => format!("invalid\t{}", places.len()),
            ParseStatus::Encoded { encoding } => format!("encoded\t{encoding}"),
        };
        let _ = writeln!(
            report,
            "{}\t{answer}\t{} imports\t{} definitions",
            path.display(),
            facts.imports.len(),
            facts.definitions.len()
        );
        if let ParseStatus::Invalid(places) = facts.header.parse {
            for place in places {
                let _ = writeln!(report, "\t{}\t{}", place.line, place.message);
            }
        }
    }
    Ok(report)
}

/// Writes `text` to standard output, the benchmark's one output.
#[expect(
    clippy::disallowed_methods,
    reason = "a benchmark's report is the program's one output, and `main` writes it here"
)]
fn print(text: &str) -> std::io::Result<()> {
    std::io::stdout().lock().write_all(text.as_bytes())
}

/// Writes `text` to standard error, as the one line of a command line or a
/// file that the benchmark cannot take.
#[expect(
    clippy::disallowed_methods,
    reason = "a benchmark that cannot run says why on standard error, from `main`"
)]
fn complain(text: &str) {
    let _ = writeln!(std::io::stderr().lock(), "{text}");
}

/// Runs the benchmark that the command line asks for.
fn main() -> ExitCode {
    // Cargo hands a benchmark `--bench` after the words it is given.
    let words: Vec<String> = std::env::args()
        .skip(1)
        .filter(|word| word != "--bench")
        .collect();
    let reading = std::thread::Builder::new()
        .stack_size(Ruff.stack())
        .spawn(move || {
            asked(&words).and_then(|asked| match asked {
                Asked::Tree {
                    folder,
                    passes,
                    faults,
                } => tree::report(&folder, passes, faults),
                Asked::Named(paths) => named(&paths),
            })
        });
    let report = reading
        .map_err(|error| format!("No thread with the parser's stack could be made: {error}."))
        .and_then(|reading| {
            reading
                .join()
                .unwrap_or_else(|_| Err("The report stopped before its end.".to_owned()))
        });
    match report.map(|text| print(&text)) {
        Ok(Ok(())) => ExitCode::SUCCESS,
        Ok(Err(error)) => {
            complain(&format!("The report could not be written: {error}."));
            ExitCode::from(2)
        }
        Err(why) => {
            complain(&why);
            ExitCode::from(2)
        }
    }
}
