// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `rules freeze` declares: its template, its parameters, its result, its example and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, frozen_schema};
use serde_json::json;

use crate::Command;
use crate::freeze::run::OUT;
use crate::line::ECHO;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "rules freeze";

/// The command lines that the leaf states will be refused, each with its reason: of the folders that `rules migrate`'s lines name; of `shop`, which declares nothing; `app.py`, which stands, and `app.py/flat.ini`, beneath a file, each named by `--out`; no `--out`, and one that names a TOML file; `--nope`, an option that the leaf does not take; `ORDY_OUTPUT=loud`, a value that the variable does not take; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, which is no text.
const REFUSING: [(Reason, &str); 20] = [
    (
        Reason::UnknownFolder,
        "ordy rules freeze nope --out flat.ini",
    ),
    (
        Reason::NoRepository,
        "ordy rules freeze /tmp --out flat.ini",
    ),
    (
        Reason::InsideRepository,
        "ordy rules freeze shop/billing --out flat.ini",
    ),
    (
        Reason::BareRepository,
        "ordy rules freeze shop.git --out flat.ini",
    ),
    (
        Reason::UnreadableFolder,
        "ordy rules freeze locked --out flat.ini",
    ),
    (Reason::NotATree, "ordy rules freeze torn --out flat.ini"),
    (Reason::UnbuiltGraph, "ordy rules freeze odd --out flat.ini"),
    (
        Reason::TwoConfigurations,
        "ordy rules freeze doubled --out flat.ini",
    ),
    (
        Reason::InvalidConfiguration,
        "ordy rules freeze jumbled --out flat.ini",
    ),
    (
        Reason::UnknownKey,
        "ordy rules freeze miskeyed --out flat.ini",
    ),
    (
        Reason::NoConfiguration,
        "ordy rules freeze shop --out flat.ini",
    ),
    (
        Reason::NothingToFreeze,
        "ordy rules freeze moved --out flat.ini",
    ),
    (
        Reason::UnreadFile,
        "ordy rules freeze unfrozen --out flat.ini",
    ),
    (Reason::OutputExists, "ordy rules freeze --out app.py"),
    (
        Reason::UnwritableOutput,
        "ordy rules freeze --out app.py/flat.ini",
    ),
    (Reason::MissingOption, "ordy rules freeze"),
    (
        Reason::InvalidOptionUse,
        "ordy rules freeze --out flat.toml",
    ),
    (Reason::UnknownOption, "ordy rules freeze --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy rules freeze"),
    (
        Reason::InvalidWord,
        "ordy rules freeze $'a\\xff' --out flat.ini",
    ),
];

/// Returns the leaf `rules freeze` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "folder": {
                "description": "The top of the repository whose rules are frozen; the current folder when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            },
            "out": {
                "description": "The flat file to make, inside the repository, by its path from the top, as `--config` reads one; made where none stands, and never over one. Its name does not end in `.toml`: this version writes the INI form alone.",
                "type": "string",
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: PATH.to_owned(),
        description: "Write the declared rules as import-linter's contracts, one flat file in its INI form, at the path that `--out` names: on what `ordy rules migrate` writes, the contracts that it read; on other rules, each that has a flat form, written as a contract; and say each rule left out, widened or narrowed, with why. Some differences are not said, and import-linter may refuse the file, so check it with `lint-imports`. The program's default rules, `decline` and `[impact]` are not frozen. No file is written over.".to_owned(),
        template: "ordy rules freeze [<folder>] --out <file>".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(frozen_schema()).unwrap_or_default(),
        examples: vec!["ordy rules freeze --out flat.ini".to_owned()],
        effect: Effect::Write,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::asking(leaf, crate::check::args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        })
        .taking(&[OUT]),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
