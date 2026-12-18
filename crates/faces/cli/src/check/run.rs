// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `check` returns: the check of the change asked in the native reading, or of the contracts in the compatible reading that `--compat` chooses, or its refusal, with the next actions; and the class that a result exits with.

use ::run::Engine;
use formats::{ExitClass, NextAction, Outcome, PROGRAM, Refusal};
use serde_json::{Map, Value};

use crate::check::args::{
    AT, COMPAT, EXIT_ZERO, asked, base, compatible, file, here, misread, valued,
};
use crate::check::leaf::PATH;
use crate::{Asking, Ran, Tree};

/// How many rules, new breaches, owed breaches and paid breaches a check
/// names at most, of each: it counts the rest (4.6 of `docs/spec/check.md`).
const NAMED: usize = 20;

/// Returns whether a check's `result` in the compatible reading says that a contract is not kept, or that an id is given twice: import-linter then exits 1 (5.2 of `docs/spec/compat.md`).
pub(crate) fn failing(result: &Value) -> bool {
    let counted = |key: &str| result.get(key).and_then(Value::as_u64).unwrap_or(0);
    let twice = result
        .get("twice")
        .and_then(Value::as_array)
        .is_some_and(|twice| !twice.is_empty());
    counted("broken") + counted("not_judged") > 0 || twice
}

/// Returns whether a check's record says that the run refuses the change (2 of `docs/spec/record.md`).
pub(crate) fn refusing(result: &Value) -> bool {
    result.get("refuses").and_then(Value::as_bool) == Some(true)
}

/// Returns the class that a check's result exits with, given the line's `args`: none with `--exit-zero`, whatever the result holds; `generic`, import-linter's `1`, where the compatible reading fails; `refused` where the native reading refuses the change; and none otherwise (section 5 of `docs/spec/check.md`).
pub(crate) fn exit(args: &Map<String, Value>, result: &Value) -> Option<ExitClass> {
    let set = |key: &str| args.get(key).and_then(Value::as_bool) == Some(true);
    if set("exit_zero") {
        return None;
    }
    if set("compat") {
        return failing(result).then_some(ExitClass::Generic);
    }
    refusing(result).then_some(ExitClass::Refused)
}

/// Returns whether a command line can carry `word` as it is written: of letters and digits of ASCII, `/`, `.`, `_` and `-` alone, with no part that opens with `-`.
fn plain(word: &str) -> bool {
    !word.is_empty()
        && word
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "/._-".contains(letter))
        && word.split('/').all(|part| !part.starts_with('-'))
}

/// Returns the next action that asks the leaf at `path` of the change against `branch`, a branch of a remote as the history shows it, where a command line can carry it; `what` says what it does of the change.
pub(crate) fn against(path: &str, what: &str, branch: &str) -> Option<NextAction> {
    let (remote, name) = branch.split_once('/')?;
    plain(branch).then(|| {
        NextAction::new(
            format!("{PROGRAM} {path} --base {branch}"),
            format!("{what} against the branch `{name}` of the remote `{remote}`."),
        )
    })
}

/// Returns the next action that checks the contracts in the compatible reading, followed by `kept`, the switches of the line that it keeps.
fn compat(kept: &str) -> NextAction {
    NextAction::new(
        format!("{PROGRAM} {PATH} {COMPAT}{kept}"),
        "Check the repository's import-linter contracts, as import-linter judges them.",
    )
}

/// Returns the refusal of a line, with `args`.
const fn refused(args: Map<String, Value>, refusal: Refusal) -> Outcome {
    Outcome::Refusal {
        args: Some(args),
        refusal,
    }
}

/// Returns the check that `engine` answers of the change that the words of `asking` name, in the native reading, against the base that `--base` names or the remote's default branch, or of the contracts in the compatible reading that `--compat` chooses, with the file that `--config` names, as an outcome with `args`, and the next actions: after a native result, the compatible reading where the top holds contracts; after `no_default_base`, a check against each branch that the history offers; each with `--exit-zero` where the line gives it, without which it would exit otherwise; then the leaf's description and the list of the tree. A next action names no word of the caller's, so neither is offered where the line names a folder, and no check against a branch where it names `--at`, which the check would leave out to ask another question (8.5 of `docs/spec/output.md`, 3.5 of `docs/spec/impact.md`). An option that the reading chosen does not take is refused first.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Ran {
    let mut next = vec![Tree::describing(PATH), Tree::listing()];
    if let Some(refusal) = misread(asking.options) {
        return (refused(args, refusal), next);
    }
    let asked = asked(asking.words, asking.options);
    let here = here(asking.words);
    let at = valued(asking.options, AT).is_some();
    // An action that ran the check without `--exit-zero` would exit otherwise, and so ask another question.
    let zero = asking.options.iter().any(|(name, _)| name == EXIT_ZERO);
    let kept = if zero {
        format!(" {EXIT_ZERO}")
    } else {
        String::new()
    };
    if compatible(asking.options) {
        let outcome = match ::run::check(engine, &asked, file(asking.options), asking.version) {
            Ok(checked) => Outcome::Result {
                args,
                result: checked.value(),
            },
            Err(refused) => self::refused(args, refused.refusal),
        };
        return (outcome, next);
    }
    let named = ::run::Named::AtMost(NAMED);
    let outcome = match ::run::native(
        engine,
        &asked,
        base(asking.options),
        (named, asking.version),
    ) {
        Ok(native) => {
            if native.contracts && here {
                next.insert(0, compat(&kept));
            }
            Outcome::Result {
                args,
                result: native.record.value(),
            }
        }
        Err(refused) => {
            let offered = refused.offered.iter().filter(|_| here && !at);
            let offered: Vec<NextAction> = offered
                .filter_map(|branch| against(PATH, "Check the change", branch))
                .map(|action| {
                    NextAction::new(format!("{}{kept}", action.command), action.description)
                })
                .collect();
            next.splice(0..0, offered);
            self::refused(args, refused.refusal)
        }
    };
    (outcome, next)
}
