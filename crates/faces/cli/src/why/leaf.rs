// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `why` declares: its template, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Reason, chain_schema};

use crate::Command;
use crate::question::{self, Declared, Of};

/// The command lines that the leaf states will be refused, each with its reason: `nope.py` names no file of the repository, `tag:core` is a prefix that this version keeps for a later one, and `soon` is no point; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, is no text.
const REFUSING: [(Reason, &str); 8] = [
    (Reason::MissingOption, "ordy why app.py"),
    (Reason::InvalidOptionUse, "ordy why app.py --to"),
    (
        Reason::InvalidPoint,
        "ordy why app.py --to app.py --when soon",
    ),
    (Reason::InvalidSelector, "ordy why app.py --to tag:core"),
    (Reason::NamesNothing, "ordy why app.py --to nope.py"),
    (Reason::UnknownOption, "ordy why --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy why"),
    (Reason::InvalidWord, "ordy why $'a\\xff'"),
];

/// Returns the leaf `why` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    question::command(
        Declared {
            of: Of::Why,
            description: "Prove whether one set of files can load another: the shortest chain of imports from the first set to the second, certain where certain edges make it, each hop with its hop word, its mechanism and its line where its edge keeps one; or no chain, where none joins them.",
            template: "ordy why <from> --to <to> [--when <point>] [--avoiding <selector>] [--only <selector>] [--exclude <selector>] [--at <revision>]",
            examples: &[
                "ordy why app.py --to app.py",
                "ordy why app.py --to app.py --when at-import",
                "ordy why app.py --to app.py --at HEAD",
            ],
            refusing: &REFUSING,
            result: chain_schema,
        },
        engine,
    )
}
