// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `rules migrate` declares: its template, its parameters, its result, its example and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, migration_schema};
use serde_json::json;

use crate::Command;
use crate::check::args::{self, CONFIG};
use crate::line::ECHO;
use crate::migrate::run::OUT;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "rules migrate";

/// The command lines that the leaf states will be refused, each with its reason: of the folders that `check`'s lines name; of `moved`, whose `ordy.toml` declares a rule; of `stood`, whose local file stands where one is made; of `blocked`, whose local file git ignores; of `miskeyed`, whose configuration holds a key that no version knows; of `doubled`, which holds two configurations, and `jumbled`, whose `ordy.toml` is no TOML; `shop`, which holds no contracts; `app.py`, which `--config` names, a file that does not read as one; `--config` with no file; `--nope`, an option that the leaf does not take; `ORDY_OUTPUT=loud`, a value that the variable does not take; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, which is no text.
const REFUSING: [(Reason, &str); 20] = [
    (Reason::UnknownFolder, "ordy rules migrate nope"),
    (Reason::NoRepository, "ordy rules migrate /tmp"),
    (Reason::InsideRepository, "ordy rules migrate shop/billing"),
    (Reason::BareRepository, "ordy rules migrate shop.git"),
    (Reason::UnreadableFolder, "ordy rules migrate locked"),
    (Reason::NotATree, "ordy rules migrate torn"),
    (Reason::UnbuiltGraph, "ordy rules migrate odd"),
    (Reason::NoContractFile, "ordy rules migrate shop"),
    (
        Reason::InvalidContractFile,
        "ordy rules migrate --config app.py",
    ),
    (Reason::TwoConfigurations, "ordy rules migrate doubled"),
    (Reason::InvalidConfiguration, "ordy rules migrate jumbled"),
    (Reason::UnknownKey, "ordy rules migrate miskeyed"),
    (Reason::AlreadyDeclared, "ordy rules migrate moved"),
    (Reason::UnreadFile, "ordy rules migrate unparsed"),
    (Reason::OutputExists, "ordy rules migrate stood"),
    (Reason::UnwritableOutput, "ordy rules migrate blocked"),
    (Reason::InvalidOptionUse, "ordy rules migrate --config"),
    (Reason::UnknownOption, "ordy rules migrate --nope"),
    (
        Reason::InvalidSetting,
        "ORDY_OUTPUT=loud ordy rules migrate",
    ),
    (Reason::InvalidWord, "ordy rules migrate $'a\\xff'"),
];

/// Returns the leaf `rules migrate` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "folder": {
                "description": "The top of the repository whose contracts are migrated; the current folder when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            },
            "config": {
                "description": "The file of import-linter's contracts, by its path from the top; the first of `setup.cfg`, `.importlinter`, `pyproject.toml` and `importlinter.toml` that holds them when none is given.",
                "type": "string",
                "maxLength": ECHO + 1
            },
            "out": {
                "description": "A file to write the whole result in, every contract and every entry left, as one line; made where none stands, and never over one.",
                "type": "string",
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: PATH.to_owned(),
        description: "Write import-linter's contracts as ordy's rules, each as the rules that keep its verdict, in the configuration at the top where it declares nothing and in a local file beside the folders that a rule judges, with each ignored import as an exception or an accept; and say what was not written as it stood, all of it in the file that `--out` names. No file is written over, and nothing is written where a configuration declares something.".to_owned(),
        template: "ordy rules migrate [<folder>] [--config <file>] [--out <file>]".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(migration_schema()).unwrap_or_default(),
        examples: vec!["ordy rules migrate".to_owned()],
        effect: Effect::Write,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::asking(leaf, args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        })
        .taking(&[CONFIG, OUT]),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
