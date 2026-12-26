// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `dependents` declares: its template, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Reason, set_schema};

use crate::Command;
use crate::question::{self, Declared, Of};

/// The command lines that the leaf states will be refused, each with its reason: `nope.py` names no file of the repository, `tag:core` is a prefix that this version keeps for a later one, and `soon` is no point; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, is no text.
const REFUSING: [(Reason, &str); 8] = [
    (Reason::MissingOption, "ordy dependents"),
    (Reason::InvalidOptionUse, "ordy dependents app.py --only"),
    (Reason::InvalidPoint, "ordy dependents app.py --when soon"),
    (Reason::InvalidSelector, "ordy dependents tag:core"),
    (Reason::NamesNothing, "ordy dependents nope.py"),
    (Reason::UnknownOption, "ordy dependents --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy dependents"),
    (Reason::InvalidWord, "ordy dependents $'a\\xff'"),
];

/// Returns the leaf `dependents` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    question::command(
        Declared {
            of: Of::Dependents,
            description: "List what can load a set of files or external packages, each file certain where the lenient reading of the answer's selector names it too and possible otherwise, with how many unresolved calls in other files could load it too.",
            template: "ordy dependents <to> [--when <point>] [--avoiding <selector>] [--only <selector>] [--exclude <selector>] [--at <revision>]",
            examples: &[
                "ordy dependents app.py",
                "ordy dependents app.py --only kind:source",
                "ordy dependents app.py --at HEAD",
            ],
            refusing: &REFUSING,
            result: set_schema,
        },
        engine,
    )
}
