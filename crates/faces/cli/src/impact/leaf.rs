// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `impact` declares: its template, its parameters, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, impact_schema};
use serde_json::json;

use crate::Command;
use crate::check::args::{self, AT, BASE};
use crate::impact::run::{OUT, RECORDING, TEST};
use crate::line::ECHO;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "impact";

/// The command lines that the leaf states will be refused, each with its reason: of the folders and the histories that `check`'s lines name; `tag:core`, a prefix that this version keeps for a later one; `nope.py`, at which no test stands; `tests/slow/test_slow.py`, a test that the suite of `lone` leaves out; `--test` with no path; `--nope`, an option that the leaf does not take; `ORDY_OUTPUT=loud`, a value that the variable does not take; the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, which is no text; and `/dev/null`, which is no folder and cannot be made one; and the configurations of `twofold`, `garbled` and `keyed`, two of them, one that is no TOML and one that holds a key that this version does not know.
const REFUSING: [(Reason, &str); 24] = [
    (Reason::InvalidSelector, "ordy impact --test tag:core"),
    (Reason::UnknownFolder, "ordy impact nope"),
    (Reason::NoRepository, "ordy impact /tmp"),
    (Reason::InsideRepository, "ordy impact shop/billing"),
    (Reason::BareRepository, "ordy impact shop.git"),
    (Reason::UnreadableFolder, "ordy impact locked"),
    (Reason::NotATree, "ordy impact torn"),
    (Reason::UnbuiltGraph, "ordy impact odd"),
    (Reason::NoDefaultBase, "ordy impact lone"),
    (Reason::NoSuchRevision, "ordy impact --base nope"),
    (Reason::NoMergeBase, "ordy impact --base orphan"),
    (Reason::ShallowHistory, "ordy impact cut --base HEAD~1"),
    (
        Reason::MissingObjects,
        "ordy impact thin --at HEAD --base HEAD",
    ),
    (
        Reason::InvalidPath,
        "ordy impact hand --at HEAD --base HEAD",
    ),
    (Reason::TwoConfigurations, "ordy impact twofold"),
    (Reason::InvalidConfiguration, "ordy impact garbled"),
    (Reason::UnknownKey, "ordy impact keyed"),
    (
        Reason::NamesNothing,
        "ordy impact --base HEAD~1 --test nope.py",
    ),
    (
        Reason::OutsideSuite,
        "ordy impact lone --at HEAD --base HEAD --test tests/slow/test_slow.py",
    ),
    (Reason::InvalidOptionUse, "ordy impact --test"),
    (Reason::UnknownOption, "ordy impact --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy impact"),
    (Reason::InvalidWord, "ordy impact $'a\\xff'"),
    (
        Reason::UnwritableOutput,
        "ordy impact --base HEAD~1 --out /dev/null",
    ),
];

/// Returns the leaf `impact` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "folder": {
                "description": "The top of the repository whose change is asked about; the current folder when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            },
            "base": {
                "description": "The revision whose merge bases with the head are the base; the default branch of the history's remote when none is given.",
                "type": "string",
                "maxLength": ECHO + 1
            },
            "at": {
                "description": "The revision whose files are the head, read from the history; the working tree as it stands when none is given.",
                "type": "string",
                "maxLength": ECHO + 1
            },
            "test": {
                "description": "The path of one test, from the top: the answer then names that test alone, with the chain that says why the change owes it.",
                "type": "string",
                "maxLength": ECHO + 1
            },
            "recording": {
                "description": "The file of a recording of a run of the suite, `recording.v1`, or `recording.v0`, deprecated: where it is whole and fresh, what it shows that a test uses joins the walk, and the decision may be narrowed; where it is not, that is a ground, and nothing is refused.",
                "type": "string",
                "maxLength": ECHO + 1
            },
            "out": {
                "description": "A folder to write `decision.json`, the whole decision with each test's chain, and `tests.txt`, the tests to run, in; made where none stands.",
                "type": "string",
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: PATH.to_owned(),
        description: "Decide which tests a change owes, each with the chain that says why, which files pull the most tests, and which changed files no test reaches: narrowed to those tests where nothing changed, or where a fresh recording of a run explains every path that the change touches, else every test, with each ground; and write the decision and the tests to run where `--out` asks.".to_owned(),
        template: "ordy impact [<folder>] [--base <revision>] [--at <revision>] [--recording <file>] [--test <path>] [--out <folder>]".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(impact_schema()).unwrap_or_default(),
        examples: vec![
            "ordy impact --base HEAD~1".to_owned(),
            "ordy impact --base HEAD~1 --test test_app.py".to_owned(),
            "ordy impact --base HEAD~1 --recording run.jsonl".to_owned(),
        ],
        effect: Effect::Write,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::noting(leaf, args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        })
        .taking(&[BASE, AT, RECORDING, TEST, OUT]),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
