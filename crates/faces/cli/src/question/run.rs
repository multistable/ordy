// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a question's leaf returns: the answer that the application hands it, or the refusal, with the next actions made from what it found.

use ::run::Engine;
use formats::{Outcome, Refusal};
use serde_json::{Map, Value};

use crate::{Asking, Ran, Tree};

use super::args::{asked, question};
use super::leaf::Of;
use super::next::{after_members, after_refusal, after_why};

/// Returns the refusal of a command line to `of` that lacks `option`, with `args`.
fn missing(of: Of, option: &str, args: Map<String, Value>) -> Ran {
    (
        Outcome::Refusal {
            args: Some(args),
            refusal: Refusal::missing_option(option),
        },
        vec![Tree::describing(of.path()), Tree::listing()],
    )
}

/// Runs the leaf that asks `of` over `engine`, with what `asking` hands it, and with the `args` that its words and options gave.
///
/// It refuses a command line that lacks its set, or `why`'s `--to`, as
/// missing; and else asks the application the question of the graph of
/// the repository that holds the current folder, at the revision that
/// `--at` names where it is given, for the program at its version, and
/// returns what comes back as it is, with the next actions of section 5
/// of `docs/spec/questions.md`.
pub(crate) fn run(
    of: Of,
    engine: &dyn Engine,
    asking: Asking<'_>,
    args: Map<String, Value>,
) -> Ran {
    let Some(question) = question(asking.words, asking.options) else {
        return missing(of, &format!("<{}>", of.asked()), args);
    };
    if of == Of::Why && question.to.is_none() {
        return missing(of, "--to", args);
    }
    let here = asked(asking.options);
    let answered = match of {
        Of::Why => ::run::why(engine, &here, &question, asking.version).map(|answered| {
            (
                answered.answer.value(),
                after_why(&answered.answer, &answered.found),
            )
        }),
        Of::Reach => ::run::reach(engine, &here, &question, asking.version).map(|answered| {
            let next = after_members(of, &answered.answer, &answered.found);
            (answered.answer.value(), next)
        }),
        Of::Dependents => {
            ::run::dependents(engine, &here, &question, asking.version).map(|answered| {
                let next = after_members(of, &answered.answer, &answered.found);
                (answered.answer.value(), next)
            })
        }
        Of::Query => ::run::query(engine, &here, &question, asking.version).map(|answered| {
            let next = after_members(of, &answered.answer, &answered.found);
            (answered.answer.value(), next)
        }),
    };
    match answered {
        Ok((result, next)) => (Outcome::Result { args, result }, next),
        Err(refused) => {
            let next = after_refusal(of, &refused);
            (
                Outcome::Refusal {
                    args: Some(args),
                    refusal: refused.refusal,
                },
                next,
            )
        }
    }
}
