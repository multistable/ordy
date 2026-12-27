// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `profile` declares: its template, its parameters, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, profile_schema};
use serde_json::json;

use crate::Command;
use crate::line::ECHO;
use crate::profile::args;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "profile";

/// The command lines that the leaf states will be refused, each with its reason: a cut lacks its second set, `tag:core` is a prefix kept for a later version, and `nope.py` names no file; of the folders that they name, `nope` is not there, `/tmp` is in no repository, `shop/billing` lies inside a repository, `shop.git` has no working tree, `locked` cannot be read, `torn` lists entries that are no tree's, `twofold` holds an `ordy.toml` and a `[tool.ordy]` table, `garbled`'s `ordy.toml` is no TOML, and `odd` gives no graph; the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, is no text; `--at` is given no value; the current folder's history holds no revision `nope`; `cut`'s history is cut, and holds no revision before its last; `thin` holds its last revision and not the objects beneath it; `hand`'s last revision, written by hand, records a folder named `.GIT`, which no checkout can hold; the current folder stands at `.`, where no file can be made; and no folder `nope` stands to write `nope/graph` in.
const REFUSING: [(Reason, &str); 22] = [
    (Reason::MissingOption, "ordy profile --cut app.py"),
    (
        Reason::InvalidSelector,
        "ordy profile --cut app.py --to tag:core",
    ),
    (
        Reason::NamesNothing,
        "ordy profile --cut app.py --to nope.py",
    ),
    (Reason::UnknownFolder, "ordy profile nope"),
    (Reason::NoRepository, "ordy profile /tmp"),
    (Reason::InsideRepository, "ordy profile shop/billing"),
    (Reason::BareRepository, "ordy profile shop.git"),
    (Reason::UnreadableFolder, "ordy profile locked"),
    (Reason::NotATree, "ordy profile torn"),
    (Reason::TwoConfigurations, "ordy profile twofold"),
    (Reason::InvalidConfiguration, "ordy profile garbled"),
    (Reason::UnbuiltGraph, "ordy profile odd"),
    (Reason::UnknownOption, "ordy profile --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy profile"),
    (Reason::InvalidWord, "ordy profile $'a\\xff'"),
    (Reason::InvalidOptionUse, "ordy profile --at"),
    (Reason::NoSuchRevision, "ordy profile --at nope"),
    (Reason::ShallowHistory, "ordy profile cut --at HEAD~1"),
    (Reason::MissingObjects, "ordy profile thin --at HEAD"),
    (Reason::InvalidPath, "ordy profile hand --at HEAD"),
    (Reason::OutputExists, "ordy profile --snapshot ."),
    (
        Reason::UnwritableOutput,
        "ordy profile --snapshot nope/graph",
    ),
];

/// Returns the leaf `profile` as a command of a tree, which asks `engine`.
///
/// # Examples
///
/// ```
/// use std::sync::Arc;
///
/// use ordy_cli::{Tree, answer, profile};
/// use run::{Asked, Files, InMemory, Profile, Unread};
///
/// let held = Profile::working(
///     [0; 32],
///     Files { source: 2, test: 1, through_links: 0 },
///     Vec::new(),
///     Unread::default(),
/// );
/// let engine = InMemory::new().with_profile(Asked::HERE, held);
/// let tree = Tree::new(vec![profile(Arc::new(engine))]);
///
/// let answered = answer(&tree, &["profile".to_owned(), "--human".to_owned()], None, "1.2.3");
/// assert!(answered.text().starts_with("3 files, no cycle at import\n"));
/// assert_eq!(answered.exit(), 0);
/// ```
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "folder": {
                "description": "The folder whose files are read; the current folder when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            },
            "at": {
                "description": "The revision whose files are read, from the repository's history with no checkout, as git names it; the files as they stand when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            },
            "cut": { "description": "The files whose imports of the files of `to` a typical change is told without, as a selector; given with `to`.", "type": "string", "minLength": 1, "maxLength": ECHO + 1 },
            "to": { "description": "The files whose imports by the files of `cut` a typical change is told without, as a selector; given with `cut`.", "type": "string", "minLength": 1, "maxLength": ECHO + 1 },
            "snapshot": {
                "description": "The file that the graph's snapshot is written to, made where none stands; no file is written when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: PATH.to_owned(),
        description: "Count what the graph of a folder's files holds, as they stand or at a revision of its history: its files of each kind, the roots it was read under, what its statements name outside it, its cycles at import, and what was not read whole; with `--cut` and `--to`, a typical change without the imports from the first set to the second; with `--snapshot`, write the graph to a file as well.".to_owned(),
        template: "ordy profile [<folder>] [--at <revision>] [--cut <selector> --to <selector>] [--snapshot <file>]".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(profile_schema()).unwrap_or_default(),
        examples: vec![
            "ordy profile".to_owned(),
            "ordy profile .".to_owned(),
            "ordy profile --at HEAD".to_owned(),
            "ordy profile --cut test_app.py --to app.py".to_owned(),
        ],
        effect: Effect::Write,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::asking(leaf, args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        })
        .taking(&[args::AT, args::SNAPSHOT, args::CUT[0], args::CUT[1]]),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
