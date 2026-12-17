// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector spelled in another way than its canonical form, and a text broken in one place.

use crate::graph::Point;
use crate::selector::{Own, Selector};

use super::super::random::Random;

/// Returns a text that writes `selector`, each place of it spelled at
/// random: the spaces between its words; parentheses that nothing asks for;
/// a path from the top, or from `home` where it is under it, in quotes or
/// not; and the two orders of two options. `None` where no text writes it.
#[must_use]
pub fn spelled(random: &mut Random, selector: &Selector, home: &str) -> Option<String> {
    let text = operand(random, selector, home, Beside::Nothing)?;
    Some(format!("{}{text}{}", gap(random), gap(random)))
}

/// What stands beside a selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Beside {
    /// Nothing that a reader could take it apart with.
    Nothing,
    /// Another operand, after it, of this operator.
    After(&'static str),
    /// Another operand, before it.
    Before,
}

/// Returns no space, or some.
fn gap(random: &mut Random) -> &'static str {
    ["", "", " ", "\t", "\n ", "\r\n"]
        .get(random.below(6))
        .copied()
        .unwrap_or_default()
}

/// Returns one space or more.
fn space(random: &mut Random) -> &'static str {
    [" ", "\t", "\n", "  "]
        .get(random.below(4))
        .copied()
        .unwrap_or(" ")
}

/// Returns `selector` spelled, in the parentheses that what stands beside it
/// asks for, and once in four in more.
fn operand(random: &mut Random, selector: &Selector, home: &str, beside: Beside) -> Option<String> {
    let (text, operator) = written(random, selector, home)?;
    let needed = match (operator, beside) {
        (Some(_), Beside::Before) => true,
        (Some(inner), Beside::After(outer)) => inner != outer,
        (Some(_) | None, Beside::Nothing) | (None, Beside::Before | Beside::After(_)) => false,
    };
    Some(if needed || random.one_in(4) {
        format!("({}{text}{})", gap(random), gap(random))
    } else {
        text
    })
}

/// Returns `selector` spelled, with its operator where it is an operation.
fn written(
    random: &mut Random,
    selector: &Selector,
    home: &str,
) -> Option<(String, Option<&'static str>)> {
    let operation = |random: &mut Random, one: &Selector, word: &'static str, other: &Selector| {
        let first = operand(random, one, home, Beside::After(word))?;
        let second = operand(random, other, home, Beside::Before)?;
        let (before, after) = (space(random), space(random));
        Some((format!("{first}{before}{word}{after}{second}"), Some(word)))
    };
    let call = |random: &mut Random, word: &str, set: &Selector, own: &Own| {
        called(random, word, set, own, home).map(|text| (text, None))
    };
    let at = |when: &Option<Point>| Own {
        when: *when,
        ..Own::default()
    };
    match selector {
        Selector::Paths(paths) => {
            let (last, rest) = paths.split_last()?;
            if rest.is_empty() {
                return Some((path(random, last, home)?, None));
            }
            let rest = Selector::Paths(rest.to_vec());
            operation(random, &rest, "union", &Selector::paths(&[last]))
        }
        Selector::Unit(name) => Some((format!("unit:{}", held(random, name)?), None)),
        Selector::External(name) => Some((format!("ext:{}", held(random, name)?), None)),
        Selector::Missing(None) => Some(("missing:".to_owned(), None)),
        Selector::Missing(Some(name)) => Some((format!("missing:{}", held(random, name)?), None)),
        Selector::Kind(_) | Selector::Member => {
            crate::selector::canonical(selector).map(|text| (text, None))
        }
        Selector::Siblings => Some((format!("siblings{}(self)", gap(random)), None)),
        Selector::Union(one, other) => operation(random, one, "union", other),
        Selector::Intersection(one, other) => operation(random, one, "intersect", other),
        Selector::Difference(one, other) => operation(random, one, "except", other),
        Selector::Reach(set, own) => call(random, "reach", set, own),
        Selector::Dependents(set, own) => call(random, "dependents", set, own),
        Selector::Imports(set, when) => call(random, "imports", set, &at(when)),
        Selector::Importers(set, when) => call(random, "importers", set, &at(when)),
        Selector::Units(set) => call(random, "units", set, &Own::default()),
        Selector::Files(set) => call(random, "files", set, &Own::default()),
    }
}

/// Returns the call of `word` spelled, its options in either order.
fn called(
    random: &mut Random,
    word: &str,
    set: &Selector,
    own: &Own,
    home: &str,
) -> Option<String> {
    if own.mechanisms.is_some() {
        return None;
    }
    let set = operand(random, set, home, Beside::Nothing)?;
    let mut options = Vec::new();
    if let Some(point) = own.when {
        let point = match point {
            Point::AtImport => "at-import",
            Point::Loaded => "loaded",
            Point::Mentioned => "mentioned",
        };
        options.push(format!("when{}={}{point}", gap(random), gap(random)));
    }
    if let Some(avoided) = &own.avoiding {
        let avoided = operand(random, avoided, home, Beside::Nothing)?;
        options.push(format!("avoiding{}={}{avoided}", gap(random), gap(random)));
    }
    if random.one_in(2) {
        options.reverse();
    }
    let mut text = format!("{word}{}({}{set}", gap(random), gap(random));
    for option in options {
        text.push_str(gap(random));
        text.push(',');
        text.push_str(gap(random));
        text.push_str(&option);
    }
    text.push_str(gap(random));
    text.push(')');
    Some(text)
}

/// Returns the path `from_the_top` spelled from the top, or from `home`
/// where it is under it or above it.
fn path(random: &mut Random, from_the_top: &str, home: &str) -> Option<String> {
    let under = from_the_top
        .strip_prefix(home)
        .and_then(|rest| rest.strip_prefix('/'));
    let text = match under {
        Some(rest) if random.one_in(2) => format!("./{rest}"),
        None if random.one_in(3) => {
            let folders = home.split('/').filter(|part| !part.is_empty());
            let above = "../".repeat(folders.count());
            format!("{above}./{from_the_top}")
        }
        Some(_) | None => format!("//{from_the_top}"),
    };
    held(random, &text)
}

/// Returns `text`, in double quotes once in three.
fn held(random: &mut Random, text: &str) -> Option<String> {
    if text.is_empty() || text.contains(['"', ' ', '(', ')', ',', '=']) {
        None
    } else if random.one_in(3) {
        Some(format!("\"{text}\""))
    } else {
        Some(text.to_owned())
    }
}

/// Returns `text` broken in one place: a character left out, one of the
/// form's put in, two swapped, or a word of the form put in.
#[must_use]
pub fn broken(random: &mut Random, text: &str) -> String {
    let mut characters: Vec<char> = text.chars().collect();
    let at = random.below(characters.len());
    match random.below(4) {
        0 if !characters.is_empty() => {
            characters.remove(at);
        }
        1 if at + 1 < characters.len() => characters.swap(at, at + 1),
        2 => {
            let put = random
                .pick(&['(', ')', ',', '=', '"', ' ', ':', '/', '.', '*', 'x'])
                .copied();
            let rest = characters.split_off(at);
            characters.extend(put.into_iter().chain(rest));
        }
        _ => {
            let words = [
                " union ",
                " except ",
                "reach",
                " self ",
                "tag:",
                "..",
                "(",
                ", when=",
                "unit:",
                ", avoiding=//a",
            ];
            let put = random.pick(&words).copied().unwrap_or_default();
            let rest = characters.split_off(at);
            characters.extend(put.chars().chain(rest));
        }
    }
    characters.into_iter().collect()
}
