// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what no file given to the extractor shows: the tables of
//! Unicode that the parser reads names with, at the versions that the
//! workspace's lock file holds; a reading that stops with a panic; and the
//! stack that the parser states, which its caller gives it.

use std::cell::Cell;
use std::num::NonZeroU32;

use facts::{Facts, ParseStatus, Unparsed};

use ports::Parser as _;

use crate::Ruff;
use crate::extract::{STACK, TABLES, caught, extract};
use crate::syntax::stopped;

thread_local! {
    /// Whether a reading on this thread stops with a panic, as a parser that
    /// fails would.
    static STOPS: Cell<bool> = const { Cell::new(false) };
}

/// Stops with a panic that says `the parser stopped here`, where a test
/// of this thread asked for it: the extractor calls it as it starts a
/// reading.
pub(crate) fn stopping() {
    assert!(!STOPS.get(), "the parser stopped here");
}

/// Returns what `read` gives, run on a thread whose stack is the one that
/// the parser states, as the engine's readers are: the extractor reads on
/// the thread that calls it, and spends the depth of a text there.
pub(crate) fn on_the_parser_s_stack<T: Send>(read: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, read)
            .unwrap()
            .join()
            .unwrap_or_else(|stopped| std::panic::resume_unwind(stopped))
    })
}

/// Returns the facts of the file whose bytes are `bytes`, read on the
/// parser's stack.
pub(crate) fn extracted(bytes: &[u8]) -> Facts {
    on_the_parser_s_stack(|| extract(bytes))
}

/// The workspace's lock file, which Cargo writes one package after the
/// other, each under `[[package]]` with a line for its name and one for its
/// version.
const LOCK: &str = include_str!("../../../../../../Cargo.lock");

/// Returns what `package`, the lines of one package of the lock file, gives
/// `key`.
fn field<'a>(package: &'a str, key: &str) -> Option<&'a str> {
    package.lines().find_map(|line| {
        line.strip_prefix(key)?
            .strip_prefix(" = \"")?
            .strip_suffix('"')
    })
}

/// Returns the version that the lock file holds of each crate named
/// `name`.
fn locked(name: &str) -> Vec<&'static str> {
    LOCK.split("[[package]]")
        .filter(|package| field(package, "name") == Some(name))
        .filter_map(|package| field(package, "version"))
        .collect()
}

/// The lock file holds each of Unicode's tables at the version that the extractor was made with.
///
/// Scenario: the members are the three crates of tables that the parser reads names with, as the extractor lists them: the names of characters, which characters a name may hold, and the form that a name is normalised to; the version of each is read from the workspace's lock file.
///
/// Expected behavior:
/// - the extractor lists `ruff_unicode_names2` at 0.0.23, `unicode-ident` at 1.0.27 and `unicode-normalization` at 0.1.26;
/// - the lock file holds each once, at that version: a table that moves fails here until the extractor's version is raised with it.
#[test]
fn the_lock_file_holds_each_of_unicode_s_tables_at_the_extractor_s_version() {
    let held = TABLES.map(|(name, _)| locked(name));

    assert_eq!(
        TABLES,
        [
            ("ruff_unicode_names2", "0.0.23"),
            ("unicode-ident", "1.0.27"),
            ("unicode-normalization", "0.1.26"),
        ]
    );
    for ((name, version), held) in TABLES.iter().zip(held) {
        assert_eq!(held, [*version], "{name}");
    }
}

/// A reading that stops with a panic is answered with the words that it stopped with, as a place refused on the first line.
///
/// Scenario: two readings are run under the catch that the extractor reads a file under: one that gives 7, and one that stops with a panic that says `the parser stopped here`; the parse status of a text whose reading stopped with those words is asked.
///
/// Expected behavior:
/// - the first reading gives 7;
/// - the second gives the words that it stopped with, and the test goes on;
/// - the parse status is refused at one place, line 1, in those words.
#[test]
fn a_reading_that_stops_with_a_panic_is_answered_with_its_words() {
    let said = "the parser stopped here";

    let given = caught(|| 7);
    let ended = caught(|| -> u8 { panic!("the parser stopped here") });

    assert_eq!(given, Ok(7));
    assert_eq!(ended, Err(said.to_owned()));
    assert_eq!(
        stopped(said.to_owned()),
        ParseStatus::Invalid(vec![Unparsed {
            line: NonZeroU32::MIN,
            message: said.to_owned(),
        }])
    );
}

/// A file whose reading stops with a panic is refused on its first line in the words that it stopped with, and says nothing else.
///
/// Scenario: on a thread of the parser's stack, the readings of the thread are made to stop with a panic that says `the parser stopped here`, as a parser that fails would, and the extractor is given `import os` and a line end.
///
/// Expected behavior:
/// - the extractor answers, and the facts are refused at one place, line 1, in those words;
/// - they hold no import.
#[test]
fn a_file_whose_reading_stops_with_a_panic_is_refused_in_the_words_that_it_stopped_with() {
    let facts = on_the_parser_s_stack(|| {
        STOPS.set(true);
        extract(b"import os\n")
    });

    assert_eq!(
        facts.header.parse,
        ParseStatus::Invalid(vec![Unparsed {
            line: NonZeroU32::MIN,
            message: "the parser stopped here".to_owned(),
        }])
    );
    assert_eq!(facts.imports, []);
}

/// The parser states the stack that it parses a file on, which the engine's readers take.
///
/// Scenario: `Ruff` is asked the stack that its reading of a file takes. The crate's bench keeps `ports-suite` out of its tests (MAP-012), so this mirrors the suite's `assert_states_the_stack_it_parses_on`, in `src/parser/stack.rs` there, and changes with it.
///
/// Expected behavior:
/// - the parser states the stack that it parses a file on;
/// - that stack is 16 MiB.
#[test]
fn the_parser_states_the_stack_that_it_parses_on() {
    assert_eq!(
        Ruff.stack(),
        STACK,
        "the parser states the stack that it parses a file on"
    );
    assert_eq!(STACK, 16 << 20, "16 MiB");
}
