// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line that says what a breach is, in the words of what its rule judges: what its members load, what they name, or the cycle that they close.

use graph::Point;
use rules::{Declaration, Forbidden, Identity, State};

/// Returns the line that says what the breach `identity` of the rule that
/// `declaration` declares is, with `now` where its state is new.
pub(super) fn message(declaration: &Declaration, identity: &Identity, state: State) -> String {
    let [first, second] = identity.fingerprint();
    let point = declaration.rule.followed.point();
    let now = match state {
        State::New => "now ",
        State::Owed | State::Accepted => "",
    };
    match identity {
        Identity::Acyclic { .. } => match point {
            Point::AtImport => format!("{first} and {second} {now}load each other at import."),
            Point::Loaded => format!("{first} and {second} {now}load each other."),
            Point::Mentioned => format!("{first} and {second} {now}mention each other."),
        },
        Identity::Forbid {
            reached: Forbidden::Missing(_),
            ..
        } => format!("{first} imports {second}, which names nothing in the codebase."),
        Identity::Forbid { .. } if declaration.rule.names() => {
            format!("{first} {now}names {second}.")
        }
        Identity::Forbid { .. } => match point {
            Point::AtImport => format!("{first} can {now}load {second} at import."),
            Point::Loaded => format!("{first} can {now}load {second}."),
            Point::Mentioned => format!(
                "{first} can {now}reach {second}, counting what is imported for types only."
            ),
        },
    }
}

#[cfg(test)]
mod tests;
