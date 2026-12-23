// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `check` declares: its template, its parameters, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, compatible_schema, record_schema};
use serde_json::json;

use crate::Command;
use crate::check::args::{self, AT, BASE, COMPAT, CONFIG, EXIT_ZERO};
use crate::check::run::exit;
use crate::line::ECHO;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "check";

/// The command lines that the leaf states will be refused, each with its reason: of the folders that `profile`'s lines name, `nope`, `/tmp`, `shop/billing`, `shop.git`, `locked`, `torn` and `odd`; `lone`, a repository whose history records no default branch; the current folder, whose history holds no revision `nope` and a branch `orphan` that shares none of its history; `cut`, a clone cut to its last revision; `thin`, which holds its last revision and not the objects beneath it; `hand`, whose last revision records a folder named `.GIT`; `twofold`, which holds an `ordy.toml` and a `[tool.ordy]` table; `garbled`, whose `ordy.toml` is no TOML; `keyed`, whose `ordy.toml` holds a key that no table holds; `unread`, whose working tree adds a file that the grammar refuses; in the compatible reading, `shop`, which holds no file of contracts, and `app.py`, which `--config` names, a file that does not read as one; `--config` with no file; `--nope`, an option that the leaf does not take; `ORDY_OUTPUT=loud`, a value that the variable does not take; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, which is no text.
const REFUSING: [(Reason, &str); 23] = [
    (Reason::UnknownFolder, "ordy check nope"),
    (Reason::NoRepository, "ordy check /tmp"),
    (Reason::InsideRepository, "ordy check shop/billing"),
    (Reason::BareRepository, "ordy check shop.git"),
    (Reason::UnreadableFolder, "ordy check locked"),
    (Reason::NotATree, "ordy check torn"),
    (Reason::UnbuiltGraph, "ordy check odd"),
    (Reason::NoDefaultBase, "ordy check lone"),
    (Reason::NoSuchRevision, "ordy check --base nope"),
    (Reason::NoMergeBase, "ordy check --base orphan"),
    (Reason::ShallowHistory, "ordy check cut --base HEAD~1"),
    (
        Reason::MissingObjects,
        "ordy check thin --at HEAD --base HEAD",
    ),
    (Reason::InvalidPath, "ordy check hand --at HEAD --base HEAD"),
    (Reason::TwoConfigurations, "ordy check twofold"),
    (Reason::InvalidConfiguration, "ordy check garbled"),
    (Reason::UnknownKey, "ordy check keyed"),
    (Reason::UnreadChange, "ordy check unread --base HEAD"),
    (Reason::NoContractFile, "ordy check --compat shop"),
    (
        Reason::InvalidContractFile,
        "ordy check --compat --config app.py",
    ),
    (Reason::InvalidOptionUse, "ordy check --compat --config"),
    (Reason::UnknownOption, "ordy check --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy check"),
    (Reason::InvalidWord, "ordy check $'a\\xff'"),
];

/// Returns the leaf `check` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "folder": {
                "description": "The top of the repository whose change is checked; the current folder when none is given.",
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
            "exit_zero": {
                "description": "Exit 0 after a result, whatever it holds.",
                "type": "boolean"
            },
            "compat": {
                "description": "Check in the compatible reading, as import-linter 2.15 and 2.18 judge the contracts.",
                "type": "boolean"
            },
            "config": {
                "description": "In the compatible reading, the file of import-linter's contracts, by its path from the top; else the first of `setup.cfg`, `.importlinter`, `pyproject.toml` and `importlinter.toml` that holds them.",
                "type": "string",
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let result = json!({ "anyOf": [record_schema(), compatible_schema()] });
    let leaf = Leaf {
        path: PATH.to_owned(),
        description: "Check a change against the default rules and the declared ones, on the graph of its head and of its base, and exit 4 where a held rule has a new certain breach; or, with `--compat`, check import-linter's contracts as import-linter judges them. The default rules, `ordy/no-cycle-at-import` and `ordy/no-missing-import`, hold beside the rules that the repository declares, and where it declares none; `decline` in the configuration turns one off.".to_owned(),
        template: "ordy check [<folder>] [--base <revision>] [--at <revision>] [--exit-zero] [--compat] [--config <file>]".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(result).unwrap_or_default(),
        examples: vec![
            "ordy check --base HEAD~1".to_owned(),
            "ordy check --compat --config .importlinter".to_owned(),
        ],
        effect: Effect::Read,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::asking(leaf, args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        })
        .taking(&[BASE, AT, CONFIG])
        .switching(&[COMPAT, EXIT_ZERO])
        .failing(exit),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
