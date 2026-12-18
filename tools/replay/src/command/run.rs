// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command: the command line read, each file read through the reader that it is given, the comparison, and what it prints with its exit.

use super::args::{Asked, DecisionFiles, Files, USAGE, parse};
use super::report::{failed, folded, lines};
use crate::compare::{Failure, compare};
use crate::compatible::{self, Folded};
use crate::decisions::{self, Paths};
use crate::explained::Explanation;
use crate::records::Roots;
use crate::{Answers, Unread, explained, import_linter, records};

/// What the command gives: the lines for standard output, the lines for standard error, and the exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// Each line for standard output.
    pub out: Vec<String>,
    /// Each line for standard error.
    pub err: Vec<String>,
    /// The exit: `0`, `1` or `2`.
    pub exit: u8,
}

impl Ran {
    /// Returns a run that prints `out` and `err` and exits with `exit`, each text of the two on one line of its own, whatever it holds.
    fn of(out: &[String], err: &[String], exit: u8) -> Self {
        let each = |texts: &[String]| texts.iter().map(|text| formats::plain(text)).collect();
        Self {
            out: each(out),
            err: each(err),
            exit,
        }
    }

    /// Returns a run that failed, with `line` on standard error.
    fn failed(line: String) -> Self {
        Self::of(&[], &[line], Failure::EXIT)
    }
}

/// Returns the text of the file at `path` through `read`, read by `reader`, or the line that says why not.
fn side<T>(
    path: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
    reader: impl Fn(&str) -> Result<T, Unread>,
) -> Result<T, String> {
    let text =
        read(path).map_err(|said| format!("error: the file `{path}` cannot be read: {said}"))?;
    reader(&text).map_err(|unread| format!("error: `{path}`, {unread}"))
}

/// Answers `words`, the words after the program's name, reading each file that they name through `read`.
///
/// A command line that holds `--help` or `-h` prints the usage on standard
/// output and exits `0`. A comparison of decisions, `decisions`, is
/// answered by [`crate::decisions`], with no roots. In a comparison of
/// verdicts, each name of the records and of the explanations is read
/// under the roots that `--root` gives, the codebase's top alone where it
/// gives none. With `--oracle compatible`, the oracle is compat's own
/// answers and the records are folded by the migrations that
/// `--translation` names ([`crate::compatible`]); the counts of the fold
/// are printed on the first line of standard output, before the
/// comparison's. A command line that the comparer does not take, a
/// root that is no folder's path or is given twice, a file that cannot be
/// read or that is not of its format, and a comparison that gives no
/// outcome each exit `2`, with one line or more on standard
/// error. Otherwise the lines of the comparison go to standard output, and
/// the exit is the outcome's. Each line printed is one line: a character
/// of what a file or a side said that could end a line or steer a terminal
/// is written as its escape, by `formats::plain`.
#[must_use]
pub fn run(words: &[String], read: &dyn Fn(&str) -> Result<String, String>) -> Ran {
    let asked = match parse(words) {
        Some(Asked::Verdicts(files)) => files,
        Some(Asked::Decisions(files)) => return decided(&files, read),
        Some(Asked::Usage) => return Ran::of(&[USAGE.to_owned()], &[], 0),
        None => {
            return Ran::failed(format!(
                "error: the command line is not one that the comparer takes; {USAGE}"
            ));
        }
    };
    let roots = match Roots::given(&asked.roots) {
        Ok(roots) => roots,
        Err(said) => return Ran::failed(format!("error: {said}")),
    };
    let sides = match &asked.translation {
        None => side(&asked.oracle, read, import_linter::read).and_then(|oracle| {
            let engine = side(&asked.records, read, |text| records::read(text, &roots));
            engine.map(|engine| (oracle, engine, None))
        }),
        Some(translation) => sides(&asked, translation, (read, &roots)),
    };
    let explanations = match &asked.explained {
        None => Ok(Vec::new()),
        Some(path) => side(path, read, |text| explained::read(text, &roots)),
    };
    match (sides, explanations) {
        (Ok(sides), Ok(explanations)) => compared(sides, &explanations),
        (Err(line), _) | (_, Err(line)) => Ran::failed(line),
    }
}

/// What reads the text of a file by its path, or says why not.
type Read<'r> = dyn Fn(&str) -> Result<String, String> + 'r;

/// The two sides of a comparison of verdicts, and what the fold counted, listed and found at fault, where the records were folded.
type Sides = (Answers, Answers, Option<Folded>);

/// Returns the two sides of `asked`, whose oracle is compat's answers: the oracle, then the migrations at `translation`, then the records, each read through `read` and the records folded by the migrations under `roots`; or the line that says why not.
fn sides(
    asked: &Files,
    translation: &str,
    (read, roots): (&Read<'_>, &Roots),
) -> Result<Sides, String> {
    let oracle = side(&asked.oracle, read, compatible::read)?;
    let migrations = side(translation, read, compatible::translation)?;
    let mut folded = side(&asked.records, read, |text| {
        compatible::fold(text, roots, &migrations, oracle.clone())
    })?;
    let oracle = std::mem::take(&mut folded.oracle);
    let engine = std::mem::take(&mut folded.engine);
    Ok((oracle, engine, Some(folded)))
}

/// Returns what the comparison of `sides` under `explanations` prints and exits with: where the records were folded, what the fold counted, listed and found at fault first, then the comparison's lines; a fault makes the outcome unexplained, whatever else the sides say.
fn compared((oracle, engine, fold): Sides, explanations: &[Explanation]) -> Ran {
    match compare(&oracle, &engine, explanations) {
        Ok(mut comparison) => {
            let mut out: Vec<String> = fold.iter().flat_map(folded).collect();
            if fold.as_ref().is_some_and(|fold| !fold.faults.is_empty()) {
                comparison.outcome = comparison.outcome.unexplained();
            }
            out.extend(lines(&comparison));
            Ran::of(&out, &[], comparison.outcome.exit())
        }
        Err(failure) => Ran::of(&[], &failed(&failure), Failure::EXIT),
    }
}

/// Returns the line that says why the file at `path` is not of its format, as `unread` says.
fn unread_in(path: &str, unread: &Unread) -> String {
    format!("error: `{path}`, {unread}")
}

/// Answers a comparison of decisions of `files`, reading each file through `read`: the oracle's first, then the records, then the explanations, each test's path numbered once for both sides.
///
/// A file that cannot be read or that is not of its format, and a
/// comparison that gives no outcome, each exit `2`, with one line or more
/// on standard error. Otherwise the lines of the comparison go to standard
/// output, and the exit is the outcome's.
fn decided(files: &DecisionFiles, read: &dyn Fn(&str) -> Result<String, String>) -> Ran {
    let mut paths = Paths::default();
    let text = |path: &str| {
        read(path).map_err(|said| format!("error: the file `{path}` cannot be read: {said}"))
    };
    let oracle = text(&files.oracle).and_then(|given| {
        decisions::read::oracle(&given, &mut paths)
            .map_err(|unread| unread_in(&files.oracle, &unread))
    });
    let oracle = match oracle {
        Ok(oracle) => oracle,
        Err(line) => return Ran::failed(line),
    };
    let records = text(&files.records).and_then(|given| {
        decisions::read::records(&given, &mut paths)
            .map_err(|unread| unread_in(&files.records, &unread))
    });
    let records = match records {
        Ok(records) => records,
        Err(line) => return Ran::failed(line),
    };
    let explanations = match &files.explained {
        None => Ok(Vec::new()),
        Some(path) => text(path).and_then(|given| {
            decisions::explained::read(&given).map_err(|unread| unread_in(path, &unread))
        }),
    };
    let explanations = match explanations {
        Ok(explanations) => explanations,
        Err(line) => return Ran::failed(line),
    };
    match decisions::compare(&oracle, &records, &explanations, &paths) {
        Ok(comparison) => Ran::of(
            &decisions::report::lines(&comparison),
            &[],
            comparison.outcome.exit(),
        ),
        Err(failure) => Ran::of(
            &[],
            &decisions::report::failed(&failure),
            decisions::Failure::EXIT,
        ),
    }
}
