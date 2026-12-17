// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `rules migrate` returns: what the migration wrote and what it left, with its files written, or its refusal, with the next actions.

use std::path::Path;

use ::run::Engine;
use formats::{NextAction, Outcome, PROGRAM, Refusal, echo};
use serde_json::{Map, Value};

use crate::check::args::{asked, file, here, valued};
use crate::migrate::leaf::PATH;
use crate::migrate::out::{Unwritten, write};
use crate::{Asking, Ran, Tree};

/// The option that names the file that the whole result is written in.
pub(super) const OUT: &str = "--out";

/// Returns what `engine` answers of the migration that the words of `asking` ask for, its files written, and the whole of it where `--out` names a file, as an outcome with `args`, and the next actions: after a result of the current folder, the native check of what the working tree changes since `HEAD`, and, where `--config` names no file, the contracts read as import-linter reads them; then the leaf's description and the list of the tree.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Ran {
    let asked = asked(asking.words, asking.options);
    let answer = ::run::migrate(engine, &asked, file(asking.options), asking.version);
    let (outcome, mut next) = match answer {
        Ok(migrating) => {
            let top = Path::new(asked.folder());
            let whole = valued(asking.options, OUT);
            let whole = whole.map(|out| (out, format!("{}\n", migrating.whole.value())));
            let whole = whole.as_ref().map(|(out, text)| (*out, text.as_str()));
            match write(top, &migrating.texts, whole) {
                Ok(()) => (
                    Outcome::Result {
                        args,
                        result: migrating.migration.value(),
                    },
                    checked(asking),
                ),
                Err(unwritten) => (
                    Outcome::Refusal {
                        args: Some(args),
                        refusal: match unwritten {
                            Unwritten::Stands(file) => Refusal::output_exists(&echo(&file)),
                            Unwritten::Refused(file, why) => Refusal::unwritable_output(
                                &echo(asked.folder()),
                                &echo(&format!("{file}: {why}")),
                            ),
                        },
                    },
                    Vec::new(),
                ),
            }
        }
        Err(refused) => (
            Outcome::Refusal {
                args: Some(args),
                refusal: refused.refusal.clone(),
            },
            Vec::new(),
        ),
    };
    next.extend([Tree::describing(PATH), Tree::listing()]);
    (outcome, next)
}

/// Returns the next actions after a migration asked with the words and the options of `asking`, where the folder is the current one: the native check of what was written; and, where `--config` names no file, the contracts read again as import-linter reads them.
fn checked(asking: Asking<'_>) -> Vec<NextAction> {
    if !here(asking.words) {
        return Vec::new();
    }
    let native = NextAction::new(
        format!("{PROGRAM} check --base HEAD"),
        "Judge the rules written, on what the working tree changes since `HEAD`.",
    );
    let compatible = file(asking.options).is_none().then(|| {
        NextAction::new(
            format!("{PROGRAM} check --compat"),
            "Judge the contracts as import-linter reads them, which still stand in their file.",
        )
    });
    [Some(native), compatible].into_iter().flatten().collect()
}
