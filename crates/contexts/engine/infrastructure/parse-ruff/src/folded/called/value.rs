// SPDX-License-Identifier: MIT OR Apache-2.0
//! The value that the facts keep of a call's argument that names modules,
//! folded: as it is, or read at `__import__`'s level and list of names, as
//! `monkeypatch.setattr`'s target but for its last part, or as the modules
//! that `exec`'s code imports.

use std::collections::BTreeSet;

use facts::Values;
use fold::Shape;

use super::{Given, Level};
use crate::folded::anchor::{Folding, Start};
use crate::folded::programs;

/// Returns the value that the facts keep of `folding`, a call's argument,
/// whatever it is: its anchor, and its known strings in order and each
/// once, or its open value; any string where it is not worked out; no
/// string where it is none. The name of `__import__` given a level of 1 or
/// more is kept after that many dots, as the relative name that a `from`
/// statement writes for it, and any string where it follows an anchor;
/// any string where its level is not worked out, or where, after no
/// anchor, a name of its starts with a dot, or is empty at level 0, which
/// it does not import as written; after an anchor, the name is the
/// anchor's followed by what is written, as a folded string's is.
/// Where it is given a list of names, they are imported beneath its module
/// too: one known name is read as its prefix, followed by the dot that
/// joins a name to it, none after dots alone, and any other value as any
/// string after its prefix.
pub(in crate::folded) fn value(folding: &Folding, given: Given<'_>) -> (Option<Start>, Values) {
    let any = || Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };
    let values = match folding.rest.shape() {
        Shape::Exact(text) => Values::Known(vec![text.to_owned()]),
        Shape::Several(strings) => Values::Known(strings.iter().cloned().collect()),
        Shape::Open { prefix, suffix } => Values::Open {
            prefix: prefix.to_owned(),
            suffix: suffix.to_owned(),
        },
        Shape::Anything => any(),
        Shape::Nothing => Values::Known(Vec::new()),
    };
    if let Given::Target(_) = given {
        return owner(folding.start, values);
    }
    if let Given::Code(_) | Given::Sealed { .. } = given {
        let code = (folding.text && folding.start.is_none()).then_some(values);
        let ran = if let Given::Sealed { .. } = given {
            programs::Ran::Sealed
        } else {
            programs::Ran::Within
        };
        return (None, programs::code(code, ran));
    }
    let Given::Imported { listed, level, .. } = given else {
        return (folding.start, values);
    };
    let (start, values) = match level {
        Level::Top if folding.start.is_some() || !dot_first(&values) && !empty_name(&values) => {
            (folding.start, values)
        }
        Level::Up(dots) if folding.start.is_none() && !dot_first(&values) => {
            (None, below(dots, values))
        }
        Level::Top | Level::Up(_) | Level::Unknown => return (None, any()),
    };
    if !listed {
        return (start, values);
    }
    let values = match values {
        Values::Known(strings) => match strings.as_slice() {
            [one] => {
                let dot = if one.ends_with('.') { "" } else { "." };
                Values::Open {
                    prefix: format!("{one}{dot}"),
                    suffix: String::new(),
                }
            }
            _ => any(),
        },
        Values::Open { prefix, .. } => Values::Open {
            prefix,
            suffix: String::new(),
        },
    };
    (start, values)
}

/// Returns the module that pytest's `monkeypatch.setattr` imports of a
/// target that `values` may be, after `start` where there is one: each
/// known target but for its last part, and none of a target with no dot,
/// which it refuses; any string after the anchor where such a target
/// follows one, whose name then holds the last dot. An open value is kept
/// as it is: the package that its start names, as linking reads it (2.71),
/// holds every module that it may be cut to.
fn owner(start: Option<Start>, values: Values) -> (Option<Start>, Values) {
    let Values::Known(strings) = values else {
        return (start, values);
    };
    if start.is_some() && strings.iter().any(|string| !string.contains('.')) {
        let any = Values::Open {
            prefix: String::new(),
            suffix: String::new(),
        };
        return (start, any);
    }
    let modules: BTreeSet<String> = strings
        .iter()
        .filter_map(|string| string.rsplit_once('.'))
        .map(|(module, _)| module.to_owned())
        .collect();
    (start, Values::Known(modules.into_iter().collect()))
}

/// Returns whether a name that `values` may be starts with a dot, which
/// `__import__` does not import as it is written: a known name, or the start
/// of an open value.
fn dot_first(values: &Values) -> bool {
    match values {
        Values::Known(strings) => strings.iter().any(|string| string.starts_with('.')),
        Values::Open { prefix, .. } => prefix.starts_with('.'),
    }
}

/// Returns whether `values` knows the empty name, which `__import__` imports
/// only at a level of 1 or more, as the package itself.
fn empty_name(values: &Values) -> bool {
    matches!(values, Values::Known(strings) if strings.iter().any(String::is_empty))
}

/// Returns `values`, the names of `__import__` at a level of `dots`, each
/// after that many dots, as a relative name is written.
fn below(dots: u8, values: Values) -> Values {
    let dots = ".".repeat(usize::from(dots));
    match values {
        Values::Known(strings) => Values::Known(
            strings
                .into_iter()
                .map(|string| format!("{dots}{string}"))
                .collect(),
        ),
        Values::Open { prefix, suffix } => Values::Open {
            prefix: format!("{dots}{prefix}"),
            suffix,
        },
    }
}
