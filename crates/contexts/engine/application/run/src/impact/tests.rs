// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which tests a change can reach, asked of the engine that builds each graph over the in-memory forms of the ports and Ruff's parser: `kinds.rs`, a change of each kind; `chains.rs`, the file that a chain ends at and the chain of one test; `many.rs`, a change that thousands of tests reach by long chains; `bases.rs`, the head, the base, several merge bases and graphs that an earlier run kept; `refused.rs`, each refusal and which comes first; `unread.rs`, the files that the head does not read whole; `recorded.rs`, a recording given, fresh or not, and the grounds of a default input and of the run; `modules.rs`, a module named `setup.py`, which is no default input, and the files of that name that stay one; `policy.rs`, the repository's policy of selection, with `policed.rs` what its reading refuses and the bar it keeps, and `moved.rs` a change to it and the recording's file that it names; `written.rs`, the head of a range written from its base, and `whole.rs`, linked whole where its base does not answer the change; `told/`, an empty change, the tests to run first and those owed for a load alone; `digests.rs`, the digests of a working tree's changed files; `pulled.rs`, the calls that a profile names as not worked out, held to the tests that a change owes for them.

use ports::MemoryProjects;

use crate::check::tests::{FOLDER, engine, history};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, End, Impacted, Link, Owing};
use crate::question::Sure;

mod bases;
mod chains;
mod digests;
mod kinds;
mod many;
mod modules;
mod moved;
mod policed;
mod policy;
mod pulled;
mod recorded;
mod refused;
mod told;
mod unread;
mod whole;
mod written;

/// The files of a tree, each its path and its text.
type Files<'a> = [(&'a str, &'a str)];

/// A package whose `orders.py` loads `rates.py`, which a test reaches through it, and a test of nothing.
const SHOP: [(&str, &str); 5] = [
    ("shop/__init__.py", ""),
    ("shop/orders.py", "import shop.rates\n"),
    ("shop/rates.py", "RATE = 1\n"),
    ("tests/test_alone.py", "def test_one():\n    assert 1\n"),
    ("tests/test_orders.py", "import shop.orders\n"),
];

/// Returns `files` with `path` holding `text`, in place of what it held or added.
fn with<'a>(files: &Files<'a>, path: &'a str, text: &'a str) -> Vec<(&'a str, &'a str)> {
    let mut changed = without(files, path);
    changed.push((path, text));
    changed
}

/// Returns `files` without `path`.
fn without<'a>(files: &Files<'a>, path: &str) -> Vec<(&'a str, &'a str)> {
    files
        .iter()
        .copied()
        .filter(|(held, _)| *held != path)
        .collect()
}

/// Returns what the change of `base` into `head` can reach, the head the working tree and a commit alike, with the chain of `test` where one is given.
fn asked(base: &Files<'_>, head: &Files<'_>, test: Option<&str>) -> Impacted {
    engine(head, history(base, head), MemoryProjects::new())
        .impact(&Asked::at(FOLDER), &Asking::of(None, test))
        .unwrap()
}

/// Returns each test owed by `impacted`, with why in one line: `changed`; or its certainty where it is possible, its hops and the file that its chain ends at, with `moved` or `any` where the change leaves that file alone.
fn owed(impacted: &Impacted) -> Vec<(&str, String)> {
    impacted
        .tests
        .iter()
        .map(|test| {
            let why = match &test.why {
                Owing::Changed => "changed".to_owned(),
                Owing::Unrecorded => "unrecorded".to_owned(),
                Owing::Stage { why } => format!("stage {why}"),
                Owing::Reached { sure, end, hops } | Owing::Recorded { sure, end, hops } => {
                    let sure = match sure {
                        Sure::Certain => "",
                        Sure::Possible => "possible ",
                    };
                    let end = match end {
                        End::Touched(path) => path.clone(),
                        End::Moved(path) => format!("moved {path}"),
                        End::LoadsAny(path) => format!("any {path}"),
                        End::Listed(path) => format!("listed {path}"),
                        End::UnresolvedCall { path, called, line } => {
                            format!("unresolved {path}:{line} {called}")
                        }
                    };
                    let by = match &test.why {
                        Owing::Recorded { .. } => "recorded ",
                        Owing::Changed
                        | Owing::Reached { .. }
                        | Owing::Unrecorded
                        | Owing::Stage { .. } => "",
                    };
                    format!("{by}{sure}{hops} {end}")
                }
            };
            (test.path.as_str(), why)
        })
        .collect()
}

/// Returns `tests`, each with why, as [`owed`] gives them.
fn these<'a>(tests: &[(&'a str, &str)]) -> Vec<(&'a str, String)> {
    tests
        .iter()
        .map(|(path, why)| (*path, (*why).to_owned()))
        .collect()
}

/// Returns the hops of the chain of the test that `impacted` was asked about, each as its file, its line, what it imports and its mechanism.
fn hops(impacted: &Impacted) -> Vec<(&str, Option<u32>, &str, &str)> {
    let chain = impacted.asked.as_ref().and_then(|test| test.chain.as_ref());
    chain
        .unwrap()
        .iter()
        .map(|link| match link {
            Link::Edge(hop) => (
                hop.file.as_str(),
                hop.line,
                hop.imports.as_str(),
                hop.mechanism.as_str(),
            ),
            Link::Recorded { file, uses } => (file.as_str(), None, uses.as_str(), "recorded"),
        })
        .collect()
}
