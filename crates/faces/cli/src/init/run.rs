// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `init` returns: the units of the draft, with its configuration written, or its refusal, with the next actions.

use std::path::Path;

use ::run::Engine;
use formats::{NextAction, Outcome, PROGRAM};
use serde_json::{Map, Value};

use crate::check::args::{asked, here};
use crate::init::leaf::PATH;
use crate::migrate::write;
use crate::{Asking, Ran, Tree};

/// Returns what `engine` answers of the draft that the words of `asking` ask for, its configuration written, as an outcome with `args`, and the next actions: after a draft of the current folder that wrote its configuration, the native check of what the working tree changes since `HEAD`; then the leaf's description and the list of the tree.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Ran {
    let asked = asked(asking.words, asking.options);
    let answer = ::run::init(engine, &asked, asking.version);
    let refused = |args, refusal| {
        let args = Some(args);
        (Outcome::Refusal { args, refusal }, false)
    };
    let (outcome, checked) = match answer {
        Ok(drafting) => match write(Path::new(asked.folder()), &drafting.texts, None) {
            Ok(()) => {
                let checked = drafting.draft.file.is_some() && here(asking.words);
                let result = drafting.draft.value();
                (Outcome::Result { args, result }, checked)
            }
            Err(unwritten) => refused(args, unwritten.refusal(asked.folder())),
        },
        Err(answered) => refused(args, answered.refusal),
    };
    let check = NextAction::new(
        format!("{PROGRAM} check --base HEAD"),
        "Judge the rules written, on what the working tree changes since `HEAD`.",
    );
    let check = checked.then_some(check).into_iter();
    let next = check.chain([Tree::describing(PATH), Tree::listing()]);
    (outcome, next.collect())
}
