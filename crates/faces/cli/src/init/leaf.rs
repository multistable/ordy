// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `init` declares: its template, its parameters, its result, its example and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, draft_schema};
use serde_json::json;

use crate::Command;
use crate::check::args;
use crate::line::ECHO;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "init";

/// The command lines that the leaf states will be refused, each with its reason: of the folders that `rules migrate`'s lines name; of `linked`, whose `ordy.toml` is a link; `--nope`, an option that the leaf does not take; `ORDY_OUTPUT=loud`, a value that the variable does not take; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, which is no text.
const REFUSING: [(Reason, &str); 16] = [
    (Reason::UnknownFolder, "ordy init nope"),
    (Reason::NoRepository, "ordy init /tmp"),
    (Reason::InsideRepository, "ordy init shop/billing"),
    (Reason::BareRepository, "ordy init shop.git"),
    (Reason::UnreadableFolder, "ordy init locked"),
    (Reason::NotATree, "ordy init torn"),
    (Reason::UnbuiltGraph, "ordy init odd"),
    (Reason::TwoConfigurations, "ordy init doubled"),
    (Reason::InvalidConfiguration, "ordy init jumbled"),
    (Reason::UnknownKey, "ordy init miskeyed"),
    (Reason::AlreadyDeclared, "ordy init moved"),
    (Reason::OutputExists, "ordy init linked"),
    (Reason::UnwritableOutput, "ordy init blocked"),
    (Reason::UnknownOption, "ordy init --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy init"),
    (Reason::InvalidWord, "ordy init $'a\\xff'"),
];

/// Returns the leaf `init` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "folder": {
                "description": "The top of the repository that is given its first units; the current folder when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: PATH.to_owned(),
        description: "Write the first rules of a repository that declares nothing: a unit for each folder and module of the first level of its package tree that holds two or more, each closed, with `reads` and `publishes` as wide as its import statements need today, so that their rules are kept, and a new import statement by which a source file of one names a file of another that the one does not read, or that the other does not publish, is a new breach. No file is written over, and nothing is written where a configuration declares something.".to_owned(),
        template: "ordy init [<folder>]".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(draft_schema()).unwrap_or_default(),
        examples: vec!["ordy init".to_owned()],
        effect: Effect::Write,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::asking(leaf, args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        }),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
