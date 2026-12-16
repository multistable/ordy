// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of a finding of the declarations about an exception or an accept: one that sets nothing aside, and the first exception past its template's limit (16.3 and 16.7 of `docs/spec/rules.md`).

use declarations::Limited;
use formats::{ACCEPT_MATCHES_NOTHING, EXCEPTION_MATCHES_NOTHING, OVER_LIMIT};

use super::declared::Told;
use crate::check::{Unset, Wrong};

/// The word and the name of a finding of an exception that sets nothing
/// aside.
pub(super) const EXCEPTION: (&str, &str) = (EXCEPTION_MATCHES_NOTHING, "exception");

/// The word and the name of a finding of an accept that sets nothing aside.
pub(super) const ACCEPT: (&str, &str) = (ACCEPT_MATCHES_NOTHING, "accept");

/// Returns the words of an exception or an accept, as `(says, what)` says
/// with its word and its name, of the rule `code`, that sets nothing aside,
/// as `unset` says.
pub(super) fn unset(code: &str, (says, what): (&'static str, &str), unset: &Unset) -> Told {
    match unset {
        Unset::NamesNoRule(named) => (
            says,
            None,
            format!(
                "The {what} names `{named}`, which is no rule that its file may set aside, so it sets nothing aside."
            ),
            "Name a rule beside it: in the root, one that the root declares, or one of a `[[units]]` that applies no template, or a match's levels; in a unit's own file, a rule that the file declares, or one that the unit's template gives it, or its `reads`, `publishes` or a layer's rule. Or take it out.",
        ),
        Unset::MasksNothing => (
            says,
            None,
            format!(
                "The exception masks no import that is a breach of the rule `{code}` on the head, or a step of one, with an end in its unit where a unit's file holds it; of a `debt` exception that the base declares too, only the imports that the base holds count."
            ),
            "Name the two ends of an import that breaks the rule, or is a step of a breach of it, as they stand now where they moved, or take the exception out, since what it masked breaks the rule no more.",
        ),
        Unset::TakesNothing => (
            says,
            None,
            format!("The accept takes on no breach of the rule `{code}` on the head."),
            "Take the accept out, since what it took on is paid, or name the two ends of a breach of the rule as they stand now where they moved.",
        ),
    }
}

/// Returns the words of the first exception of the rule `code` past the
/// limit that `limited` states.
pub(super) fn over_limit(code: &str, limited: &Limited) -> Told {
    let Limited {
        limit, template, ..
    } = limited;
    (
        OVER_LIMIT,
        None,
        format!(
            "The rule `{code}` has more exceptions than the {limit} that the template `{template}` lets each unit's have; this is the first past the limit."
        ),
        "Take exceptions out of the unit's file until no more stand than the limit, mend the imports that they mask, or raise the template's limit, which is its author's to set.",
    )
}

/// Returns the line of the place that the finding of the declarations
/// `what` relates beside its own, the rule `by`: of a finding past a
/// template's limit, where the template declares what it limits; of an
/// `overridden`, the rule that overrides its grant.
pub(super) fn related(what: &Wrong, by: &str) -> String {
    match what {
        Wrong::OverLimit(limited) => limit_related(limited),
        Wrong::Unmatched(_)
        | Wrong::NoUnit(..)
        | Wrong::NotExhaustive { .. }
        | Wrong::SameName(_)
        | Wrong::UnitsNest(..)
        | Wrong::Unused { .. }
        | Wrong::Overridden(..)
        | Wrong::Unmembered(_)
        | Wrong::NotAUnit(_)
        | Wrong::Outside(..)
        | Wrong::BeneathTheTop(_)
        | Wrong::ExceptionMatchesNothing(_)
        | Wrong::AcceptMatchesNothing(_) => {
            format!("The rule `{by}` forbids every pair that the grant takes.")
        }
    }
}

/// Returns the line of the place that a finding past `limited` relates:
/// where the template declares what it limits.
fn limit_related(limited: &Limited) -> String {
    let Limited {
        limit,
        template,
        rule,
        ..
    } = limited;
    format!("The template `{template}` lets each unit's `{rule}` have {limit} exceptions.")
}
