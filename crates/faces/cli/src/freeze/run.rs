// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `rules freeze` returns: the flat file that the freezing made and what it listed, or its refusal, with the next actions.

use std::path::Path;

use ::run::Engine;
use formats::{NextAction, Outcome, PROGRAM, Reason, Refusal, echo};
use serde_json::{Map, Value};

use crate::check::args::{asked, here, valued};
use crate::freeze::inside::from_top;
use crate::freeze::leaf::PATH;
use crate::migrate::{Unwritten, write};
use crate::{Asking, Ran, Tree};

/// The option that names the flat file to make.
pub(super) const OUT: &str = "--out";

/// The why of an `--out` that names a form that this version does not write.
const FORMAT: &str = "format";

/// The why of an `--out` that names a file outside the repository.
const OUTSIDE: &str = "outside";

/// Returns the refusal `refusal` of a line with `args`, and the next actions `next`.
fn refused(
    refusal: Refusal,
    args: Map<String, Value>,
    next: Vec<NextAction>,
) -> (Outcome, Vec<NextAction>) {
    (
        Outcome::Refusal {
            args: Some(args),
            refusal,
        },
        next,
    )
}

/// Returns what `engine` answers of the freezing that the words of `asking` ask for, its flat file written at the path from the top that `--out` names, as an outcome with `args`, and the next actions: after `no_configuration` of the current folder, `rules migrate`; then the leaf's description and the list of the tree. A line with no `--out`, one whose file's name ends in `.toml`, or one that names a file outside the repository, is refused before the engine is asked; one that names a file inside it from the root of the file system is asked by its path from the top.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Ran {
    let (outcome, mut next) = match valued(asking.options, OUT) {
        None => refused(Refusal::missing_option(OUT), args, Vec::new()),
        Some(out) if Path::new(out).extension().is_some_and(|it| it == "toml") => {
            refused(Refusal::invalid_option_use(OUT, FORMAT), args, Vec::new())
        }
        Some(out) => {
            let asked = asked(asking.words, asking.options);
            match from_top(asked.folder(), out) {
                Some(out) => frozen(engine, (asking, &asked), args, &out),
                None => refused(Refusal::invalid_option_use(OUT, OUTSIDE), args, Vec::new()),
            }
        }
    };
    next.extend([Tree::describing(PATH), Tree::listing()]);
    (outcome, next)
}

/// Returns what `engine` answers of the freezing that `asking` asks for, into the file at `out`, with `args`, its file made; and the next action after `no_configuration` of the current folder.
fn frozen(
    engine: &dyn Engine,
    (asking, asked): (Asking<'_>, &::run::Asked),
    args: Map<String, Value>,
    out: &str,
) -> (Outcome, Vec<NextAction>) {
    match ::run::freeze(engine, asked, out, asking.version) {
        Ok(freezing) => match write(Path::new(asked.folder()), &freezing.texts, None) {
            Ok(()) => (
                Outcome::Result {
                    args,
                    result: freezing.frozen.value(),
                },
                Vec::new(),
            ),
            Err(Unwritten::Stands(file)) => {
                refused(Refusal::output_exists(&echo(&file)), args, Vec::new())
            }
            Err(Unwritten::Refused(file, why)) => refused(
                Refusal::unwritable_output(&echo(asked.folder()), &echo(&format!("{file}: {why}"))),
                args,
                Vec::new(),
            ),
        },
        Err(refusal) => {
            let unset = refusal.refusal.known() == Some(Reason::NoConfiguration);
            let next = (unset && here(asking.words)).then(|| {
                NextAction::new(
                    format!("{PROGRAM} rules migrate"),
                    "Write import-linter's contracts as rules, where a file of them stands.",
                )
            });
            refused(refusal.refusal.clone(), args, next.into_iter().collect())
        }
    }
}
