// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line that says what a breach is, in the words of what its rule judges: what its members load, what they name, or the cycle that they close and the members that it passes; and, of one that a straight import alone makes new, that its member could load what it reaches before; of one that its rule by imports makes new, that it could load it before only through a package's `__init__.py`.

use graph::Point;
use rules::{Declaration, Forbidden, Identity, Member, State};

/// Returns the line that says what the breach `identity` of the rule that
/// `declaration` declares is, with `now` where its state is new: of an
/// acyclic rule, with the members `passed` that its routes pass, where they
/// pass any.
pub(super) fn message(
    declaration: &Declaration,
    (identity, passed): (&Identity, &[&str]),
    state: State,
) -> String {
    let [first, second] = identity.fingerprint();
    let point = declaration.rule.followed.point();
    let now = match state {
        State::New => "now ",
        State::Owed | State::Accepted => "",
    };
    match identity {
        Identity::Acyclic { .. } => {
            let through = through(passed);
            match point {
                Point::AtImport => {
                    format!("{first} and {second} {now}load each other at import{through}.")
                }
                Point::Loaded => format!("{first} and {second} {now}load each other{through}."),
                Point::Mentioned => {
                    format!("{first} and {second} {now}mention each other{through}.")
                }
            }
        }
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

/// Returns the line that says what the breach `identity` of the rule that
/// `declaration` declares is, where an import straight from `file` into
/// what it reaches alone makes it new, the base owing it (7.17 of
/// `docs/spec/rules.md`): that its member could load what it reaches
/// before, and imports it straight now, from `file` where the member is a
/// unit.
pub(super) fn straight(declaration: &Declaration, identity: &Identity, file: &str) -> String {
    let [first, second] = identity.fingerprint();
    let point = declaration.rule.followed.point();
    let from = match identity {
        Identity::Forbid {
            member: Member::Unit(_),
            ..
        } => format!(" from {file}"),
        Identity::Forbid {
            member: Member::File(_),
            ..
        }
        | Identity::Acyclic { .. } => String::new(),
    };
    match identity {
        Identity::Acyclic { .. }
        | Identity::Forbid {
            reached: Forbidden::Missing(_),
            ..
        } => message(declaration, (identity, &[]), State::New),
        Identity::Forbid { .. } if declaration.rule.names() => {
            format!("{first} named {second} before, and now names it{from} too.")
        }
        Identity::Forbid { .. } => match point {
            Point::AtImport => format!(
                "{first} could load {second} at import before, and now imports it straight{from}."
            ),
            Point::Loaded => {
                format!("{first} could load {second} before, and now imports it straight{from}.")
            }
            Point::Mentioned => format!(
                "{first} could reach {second} before, counting what is imported for types only, and now imports it straight{from}."
            ),
        },
    }
}

/// Returns the line that says what the breach `identity` of the rule that
/// `declaration` declares is, where its rule by imports alone makes it new,
/// the base owing it (7.17 of `docs/spec/rules.md`): that its member could
/// load what it reaches before only through a package's `__init__.py`, and
/// imports its way there now.
pub(super) fn imports(declaration: &Declaration, identity: &Identity) -> String {
    let [first, second] = identity.fingerprint();
    let through = "only through a package's __init__.py";
    match identity {
        Identity::Acyclic { .. }
        | Identity::Forbid {
            reached: Forbidden::Missing(_),
            ..
        } => message(declaration, (identity, &[]), State::New),
        Identity::Forbid { .. } if declaration.rule.names() => {
            message(declaration, (identity, &[]), State::New)
        }
        Identity::Forbid { .. } => match declaration.rule.followed.point() {
            Point::AtImport => format!(
                "{first} could load {second} at import before {through}, and now imports its way there."
            ),
            Point::Loaded => format!(
                "{first} could load {second} before {through}, and now imports its way there."
            ),
            Point::Mentioned => format!(
                "{first} could reach {second} before {through}, counting what is imported for types only, and now imports its way there."
            ),
        },
    }
}

/// Returns the words that name the members `passed` after a line's verb:
/// none where it holds none, and otherwise `, through` and their names, the
/// last after `and`.
fn through(passed: &[&str]) -> String {
    match passed {
        [] => String::new(),
        [one] => format!(", through {one}"),
        [rest @ .., last] => format!(", through {} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests;
