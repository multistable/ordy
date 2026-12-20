// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `impact` returns: the tests that the change asked owes, with the files that `--out` asks for written, or its refusal, with the next actions (3.5 and 4.3 of `docs/spec/impact.md`).

use std::path::Path;

use ::run::{Engine, Reaching, Refused};
use formats::{NextAction, Outcome, PROGRAM, Reachable, ReachableBy, Reason, Refusal, echo};
use serde_json::{Map, Value};

use crate::check::args::{AT, BASE, asked, base, here, valued};
use crate::check::run::against;
use crate::impact::leaf::PATH;
use crate::question::word::{selector, shell};
use crate::{Asking, Noted, Tree};

/// The option that names the one test asked about.
pub(crate) const TEST: &str = "--test";

/// The option that names the file of a recording of a run.
pub(crate) const RECORDING: &str = "--recording";

/// The option that names the folder that the decision's files are written in.
pub(crate) const OUT: &str = "--out";

/// Returns the next action that asks `line`, a leaf with its options and the place of a path, of the file at `path`, where a command line can carry it.
fn of(path: &str, line: impl Fn(&str) -> String, why: &str) -> Option<NextAction> {
    let word = shell(&selector(path)?)?;
    Some(NextAction::new(format!("{PROGRAM} {}", line(&word)), why))
}

/// Returns the next action that asks for the chain of the test at `path`.
fn chain_of(path: &str, why: &str) -> Option<NextAction> {
    of(path, |word| format!("{PATH} {TEST} {word}"), why)
}

/// Returns the next action that shows the chain of the first test that `reaching` names and that a chain joins.
fn first_chain(reaching: &Reaching) -> Option<NextAction> {
    let joined = |test: &&Reachable| {
        matches!(
            test.by,
            ReachableBy::Reached { .. } | ReachableBy::Recorded { .. }
        )
    };
    let first = reaching.impact.tests.items().iter().find(joined)?;
    chain_of(
        &first.path,
        "Show the chain of the first test that the change reaches.",
    )
}

/// Returns the next action that lists the tests that can load the file that pulls the most, of those that `reaching` says the head holds.
fn pulling(reaching: &Reaching) -> Option<NextAction> {
    of(
        reaching.standing.as_ref()?,
        |word| format!("dependents {word} --only kind:test"),
        "List the tests that can load the file that pulls the most.",
    )
}

/// Returns the words that an action asking the same change again adds for the test that the line asks about, `asked`: `--test` and the test as the program found it, `found`, where it asks about one, and none where it asks about none; nothing where a command line cannot carry them.
fn tested(asked: Option<&str>, found: Option<&str>) -> Option<String> {
    match asked {
        None => Some(String::new()),
        Some(_) => shell(found?).map(|word| format!(" {TEST} {word}")),
    }
}

/// Returns the next actions after the refusal `refused` of a line that asks about the test `asked`, where it asks about one: the change asked against each branch that the history offers, about the same test; or of each test of the suite nearest to one at which none stands, or to one that the suite leaves out.
fn instead(refused: &Refused, asked: Option<&str>) -> Vec<NextAction> {
    let tested = tested(asked, refused.test.as_deref());
    let offered = refused.offered.iter().filter_map(|branch| {
        let words = tested.as_deref()?;
        let action = against(PATH, "Ask about the change", branch)?;
        Some(NextAction::new(
            format!("{}{words}", action.command),
            action.description,
        ))
    });
    let description = if refused.refusal.known() == Some(Reason::OutsideSuite) {
        "Ask about this test of the suite, among those nearest to the test that it leaves out."
    } else {
        "Ask about this test, among those nearest to the path at which none stands."
    };
    let nearest = refused
        .nearest
        .iter()
        .filter_map(|path| chain_of(path, description));
    offered.chain(nearest).collect()
}

/// Returns the tests that `engine` answers that the change that the words of `asking` name can reach, against the base that `--base` names or the remote's default branch, and the chain of the test that `--test` names, as an outcome with `args`, and the next actions: [`first_chain`] and [`pulling`], or those of [`instead`], then the leaf's description and the list of the tree; and, where the change is answered, the notes for standard error that the engine's answer holds, as one of a recording of a deprecated version. A next action asks the same question as the line, with only what it corrects changed (3.5 of `docs/spec/impact.md`): it carries `--test` as the program found the test, is not offered where it would have to repeat a word of the caller's, the line's folder, its `--base`, its `--at` or its `--recording`, since it names none (8.5 of `docs/spec/output.md`), and leaves `--out` out, which changes no answer.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Noted {
    let given = |option: &str| valued(asking.options, option).is_some();
    let standing = here(asking.words) && !given(AT);
    let alone = standing && !given(BASE) && !given(RECORDING);
    let change = asked(asking.words, asking.options);
    let test = valued(asking.options, TEST);
    let out = valued(asking.options, OUT);
    let impact = ::run::impacted::Asking {
        base: base(asking.options),
        test,
        recording: valued(asking.options, RECORDING).map(Path::new),
        chained: out.is_some(),
    };
    let answer = ::run::impact(engine, &change, &impact, asking.version);
    let unwritten = |reaching: &Reaching| match (out, &reaching.decided) {
        (Some(folder), Some(decided)) => super::out::write(Path::new(folder), decided)
            .err()
            .map(|why| Refusal::unwritable_output(&echo(folder), &echo(&why))),
        _ => None,
    };
    let answer = answer.map(|reaching| {
        let unwritten = unwritten(&reaching);
        (reaching, unwritten)
    });
    let notes = answer
        .as_ref()
        .map_or_else(|_| Vec::new(), |(reaching, _)| reaching.notes.clone());
    let (outcome, mut next) = match answer {
        Ok((_, Some(refusal))) => (
            Outcome::Refusal {
                args: Some(args),
                refusal,
            },
            Vec::new(),
        ),
        Ok((reaching, None)) => {
            let chain = (alone && test.is_none()).then(|| first_chain(&reaching));
            let pulling = standing.then(|| pulling(&reaching));
            let next = chain.into_iter().chain(pulling).flatten().collect();
            let result = reaching.impact.value();
            (Outcome::Result { args, result }, next)
        }
        Err(refused) => (
            Outcome::Refusal {
                args: Some(args),
                refusal: refused.refusal.clone(),
            },
            if alone {
                instead(&refused, test)
            } else {
                Vec::new()
            },
        ),
    };
    next.extend([Tree::describing(PATH), Tree::listing()]);
    ((outcome, next), notes)
}
