// SPDX-License-Identifier: MIT OR Apache-2.0
//! The canonical form of a selector (8.25 and 8.26 of `docs/spec/selector.md`).

use crate::graph::{Kind, Point};
use crate::selector::{Own, Selector};

use super::words::ends;

/// A text, and the operator of the operation that it writes, if it writes one.
type Written = (String, Option<&'static str>);

/// Returns the canonical form of `selector`, and `None` where it has none: a
/// selector that names mechanisms, a list of no path, and a path or a name
/// that holds a double quote, or a name of no character.
#[must_use]
pub fn canonical(selector: &Selector) -> Option<String> {
    written(selector).map(|(text, _)| text)
}

/// Returns the canonical form of `selector`, with its operator.
fn written(selector: &Selector) -> Option<Written> {
    let alone = |text: String| Some((text, None));
    match selector {
        Selector::Paths(paths) => paths
            .iter()
            .map(|path| quoted("", &format!("//{path}")).map(|text| (text, None)))
            .reduce(|one, other| Some(joined(&one?, "union", &other?)))?,
        Selector::Unit(name) => alone(quoted("unit:", name)?),
        Selector::External(name) => alone(quoted("ext:", name)?),
        Selector::Missing(None) => alone("missing:".to_owned()),
        Selector::Missing(Some(name)) => alone(quoted("missing:", name)?),
        Selector::Kind(Kind::Source) => alone("kind:source".to_owned()),
        Selector::Kind(Kind::Test) => alone("kind:test".to_owned()),
        Selector::Union(one, other) => Some(joined(&written(one)?, "union", &written(other)?)),
        Selector::Intersection(one, other) => {
            Some(joined(&written(one)?, "intersect", &written(other)?))
        }
        Selector::Difference(one, other) => {
            Some(joined(&written(one)?, "except", &written(other)?))
        }
        Selector::Reach(set, own) => alone(call("reach", set, own)?),
        Selector::Dependents(set, own) => alone(call("dependents", set, own)?),
        Selector::Imports(set, when) => alone(call("imports", set, &at(*when))?),
        Selector::Importers(set, when) => alone(call("importers", set, &at(*when))?),
        Selector::Units(set) => alone(call("units", set, &Own::default())?),
        Selector::Files(set) => alone(call("files", set, &Own::default())?),
        Selector::Member => alone("self".to_owned()),
        Selector::Siblings => alone("siblings(self)".to_owned()),
    }
}

/// Returns a point given, and nothing else.
fn at(when: Option<Point>) -> Own {
    Own {
        when,
        ..Own::default()
    }
}

/// Returns the operation of `operator` on two selectors: parentheses around
/// the second where it is an operation, and around the first where it is one
/// of another operator (8.26).
fn joined(one: &Written, operator: &'static str, other: &Written) -> Written {
    let first = match one {
        (text, Some(inner)) if *inner != operator => format!("({text})"),
        (text, Some(_) | None) => text.clone(),
    };
    let second = match other {
        (text, Some(_)) => format!("({text})"),
        (text, None) => text.clone(),
    };
    (format!("{first} {operator} {second}"), Some(operator))
}

/// Returns the call of `word` on `set`, with its options (8.25).
fn call(word: &str, set: &Selector, own: &Own) -> Option<String> {
    if own.mechanisms.is_some() {
        return None;
    }
    let mut text = format!("{word}({}", canonical(set)?);
    if let Some(point) = own.when {
        let point = match point {
            Point::AtImport => "at-import",
            Point::Loaded => "loaded",
            Point::Mentioned => "mentioned",
        };
        text.push_str(", when=");
        text.push_str(point);
    }
    if let Some(avoided) = &own.avoiding {
        text.push_str(", avoiding=");
        text.push_str(&canonical(avoided)?);
    }
    text.push(')');
    Some(text)
}

/// Returns `prefix` and `text`, `text` in double quotes where a character of
/// it ends a word (8.19).
fn quoted(prefix: &str, text: &str) -> Option<String> {
    if text.is_empty() || text.contains('"') {
        return None;
    }
    Some(if text.contains(ends) {
        format!("{prefix}\"{text}\"")
    } else {
        format!("{prefix}{text}")
    })
}
