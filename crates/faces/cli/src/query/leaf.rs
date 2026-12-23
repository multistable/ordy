// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `query` declares: its template, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Reason, set_schema};

use crate::Command;
use crate::question::{self, Declared, Of};

/// The command lines that the leaf states will be refused, each with its reason: `nope.py` names no file of the repository, `tag:core` is a prefix that this version keeps for a later one, `units(app.py)` names the units that hold `app.py` and no file, and `missing:` the missing names that the files write; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, is no text.
const REFUSING: [(Reason, &str); 9] = [
    (Reason::MissingOption, "ordy query"),
    (Reason::InvalidOptionUse, "ordy query app.py --at"),
    (Reason::InvalidSelector, "ordy query tag:core"),
    (Reason::HoldsUnits, "ordy query 'units(app.py)'"),
    (Reason::HoldsMissing, "ordy query missing:"),
    (Reason::NamesNothing, "ordy query nope.py"),
    (Reason::UnknownOption, "ordy query --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy query"),
    (Reason::InvalidWord, "ordy query $'a\\xff'"),
];

/// Returns the leaf `query` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    question::command(
        Declared {
            of: Of::Query,
            description: "List every file and external package that a selector names, each certain where the selector's lenient reading names it too and possible otherwise, so that a set can be seen before a rule or a question is given it.",
            template: "ordy query <selector> [--at <revision>]",
            examples: &[
                "ordy query app.py",
                "ordy query 'reach(app.py, when=at-import) except app.py'",
                "ordy query app.py --at HEAD",
            ],
            refusing: &REFUSING,
            result: set_schema,
        },
        engine,
    )
}
