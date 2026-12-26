// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `reach` declares: its template, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Reason, set_schema};

use crate::Command;
use crate::question::{self, Declared, Of};

/// The command lines that the leaf states will be refused, each with its reason: `nope.py` names no file of the repository, `tag:core` is a prefix that this version keeps for a later one, and `soon` is no point; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, is no text.
const REFUSING: [(Reason, &str); 8] = [
    (Reason::MissingOption, "ordy reach"),
    (Reason::InvalidOptionUse, "ordy reach app.py --when"),
    (Reason::InvalidPoint, "ordy reach app.py --when soon"),
    (Reason::InvalidSelector, "ordy reach tag:core"),
    (Reason::NamesNothing, "ordy reach nope.py"),
    (Reason::UnknownOption, "ordy reach --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy reach"),
    (Reason::InvalidWord, "ordy reach $'a\\xff'"),
];

/// Returns the leaf `reach` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    question::command(
        Declared {
            of: Of::Reach,
            description: "List what a set of files can load, each file and external package certain where the lenient reading of the answer's selector names it too and possible otherwise, with how many unresolved calls in those files could load more.",
            template: "ordy reach <from> [--when <point>] [--avoiding <selector>] [--only <selector>] [--exclude <selector>] [--at <revision>]",
            examples: &[
                "ordy reach app.py",
                "ordy reach app.py --when at-import",
                "ordy reach app.py --at HEAD",
            ],
            refusing: &REFUSING,
            result: set_schema,
        },
        engine,
    )
}
