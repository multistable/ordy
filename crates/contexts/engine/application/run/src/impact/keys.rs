// SPDX-License-Identifier: MIT OR Apache-2.0
//! The keys of the table `impact` of a configuration, each with what it takes and its meaning, in the words of the page's own row, and the first key that the table does not hold (7.3 and 7.8 of `docs/spec/impact.md`).
//!
//! The refusal of a key is made from the rows' names. Which keys an entry
//! must hold, what each takes and its meaning, the file's published schema
//! alone is made from: the reading, in `policy.rs`, states them itself, and
//! files drawn at random in the tests of `spell` hold the two to each other.

use declarations::KeyRow;
use spelling::distance;

use crate::check::Unjudged;

/// The row of a key of the table `impact`, or of an entry of a list of it.
pub(crate) type PolicyRow = KeyRow<Takes>;

/// What a key of the policy takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Takes {
    /// A text, which is not empty.
    Text,
    /// A text, which is not blank.
    Why,
    /// A share of the suite, from 0 to [`SHARE`](super::policy::SHARE).
    Share,
    /// A text of whole hours or days, up to
    /// [`LONGEST`](super::policy::LONGEST).
    Span,
    /// A list of groups of the default inputs, which may be empty.
    Groups,
    /// A text, or a list of texts, one at least, none of them empty.
    Paths,
    /// What a path stands for: one of [`STANDS`](super::policy::STANDS).
    Stands,
    /// A whole number, 1 or more.
    Up,
    /// A list of tables of these keys, which may be empty.
    Entries(&'static [PolicyRow]),
}

/// Returns the row of `name`, a key that its table may leave out.
const fn may(name: &'static str, holds: Takes, says: &'static str) -> PolicyRow {
    KeyRow {
        name,
        required: false,
        holds,
        says,
    }
}

/// Returns the row of `name`, a key that its table must hold.
const fn must(name: &'static str, holds: Takes, says: &'static str) -> PolicyRow {
    KeyRow {
        name,
        required: true,
        holds,
        says,
    }
}

/// The paths that an entry holds.
const CHANGE: PolicyRow = must(
    "change",
    Takes::Paths,
    "a path, a folder or a glob, or a list of them, read from the repository's top",
);

/// Why an entry holds.
const WHY: PolicyRow = must(
    "why",
    Takes::Why,
    "the repository's own sentence of why the entry holds",
);

/// The keys of the table `impact`, in the order of the page.
pub(crate) const KEYS: &[PolicyRow] = &[
    may(
        "suite",
        Takes::Text,
        "The tests chosen among: the head's test modules that it names, read as a selector outside a rule (3.9 of `selector.md`); every test of the head where it is absent.",
    ),
    may(
        "ceiling",
        Takes::Share,
        "The share of the suite past which the tests owed are the ground `ceiling`: one half where it is absent.",
    ),
    may(
        "fresh_for",
        Takes::Span,
        "How long after a recording's commit a base's commit may be made for the recording to be fresh (6.6): `72h` where it is absent, and never longer.",
    ),
    may(
        "recording",
        Takes::Text,
        "The file of a recording, from the repository's top, that the command reads where `--recording` names none.",
    ),
    may(
        "decline",
        Takes::Groups,
        "The groups of the default inputs that the repository states itself: a path of such a group is no input, and is `unread`, a Python file among them, until an entry of `everything`, `owes`, `stands_for` or `inert` holds it.",
    ),
    may(
        "everything",
        Takes::Entries(&[CHANGE, WHY]),
        "Each changed path that `change` holds is an input (3.2).",
    ),
    may(
        "owes",
        Takes::Entries(&[
            may(CHANGE.name, CHANGE.holds, CHANGE.says),
            must(
                "tests",
                Takes::Text,
                "the test modules that are owed, a selector read as `suite` is",
            ),
            WHY,
        ]),
        "The test modules that `tests` names, a selector read as `suite` is, are owed where the change touches a path that `change` holds, and on every change where `change` is absent; each path that it holds is explained, where the entry owes a test of the suite.",
    ),
    may(
        "stands_for",
        Takes::Entries(&[
            CHANGE,
            must(
                "as",
                Takes::Stands,
                "`package` or `folder`: the tests that the path stands for",
            ),
            may(
                "up",
                Takes::Up,
                "a whole number from `1`: how many folders above the path the folder stands; its own where it is absent, and never beside `as = \"package\"`",
            ),
            WHY,
        ]),
        "Each changed path that `change` holds stands for tests, as `as` says: `package`, the tests that reach, on the head's graph, the `__init__.py` of the nearest folder above the path that holds one; `folder`, the tests beneath the folder that stands `up` folders above it, a whole number from `1`, its own folder where `up` is absent, which `package` never takes.",
    ),
    may(
        "inert",
        Takes::Entries(&[CHANGE, WHY]),
        "Each changed path that `change` holds is explained: no test uses it.",
    ),
];

/// One step of a key's path, as [`ports::Projects::paths`] writes one: its
/// name, read from its quotes where it is quoted, and the place of a table
/// of a list, counted from 1, where it is one.
struct Step {
    /// The key's name.
    name: String,
    /// The place of a table of the list that the key holds, where it is one.
    place: Option<usize>,
}

/// Returns the first step of `rest`, a path that [`ports::Projects::paths`]
/// writes or what follows a step of one, with what follows it; none where
/// it writes none.
fn step(rest: &str) -> Option<(Step, &str)> {
    let (name, after) = if let Some(quoted) = rest.strip_prefix('"') {
        let mut name = String::new();
        let mut chars = quoted.char_indices();
        let end = loop {
            match chars.next()? {
                (_, '\\') => name.push(chars.next()?.1),
                (at, '"') => break at + 1,
                (_, other) => name.push(other),
            }
        };
        (name, quoted.get(end..)?)
    } else {
        let end = rest.find(['.', '[']).unwrap_or(rest.len());
        (rest.get(..end)?.to_owned(), rest.get(end..)?)
    };
    let Some(counted) = after.strip_prefix('[') else {
        return Some((Step { name, place: None }, after));
    };
    let (number, after) = counted.split_once(']')?;
    let place = Some(number.parse().ok()?);
    Some((Step { name, place }, after))
}

/// Returns the steps of `path`, a path that [`ports::Projects::paths`]
/// writes; none where it writes none.
fn steps(path: &str) -> Option<Vec<Step>> {
    let mut steps = Vec::new();
    let mut rest = path;
    loop {
        let (step, after) = step(rest)?;
        steps.push(step);
        let Some(next) = after.strip_prefix('.') else {
            return after.is_empty().then_some(steps);
        };
        rest = next;
    }
}

/// Returns the keys that the last step of `steps`, a key's path beneath the
/// table `impact`, may be, where they are known, with the path above it as
/// a known key's path is written: the table's own for a key of it, and an
/// entry's for a key of an entry of a list; none for a key deeper, whose
/// value is refused as its key's.
fn known(steps: &[Step]) -> Option<(&'static [PolicyRow], String)> {
    match steps {
        [_] => Some((KEYS, KEY.to_owned())),
        [list, _] => {
            let place = list.place?;
            let row = KEYS.iter().find(|row| row.name == list.name)?;
            let Takes::Entries(keys) = row.holds else {
                return None;
            };
            Some((keys, format!("{KEY}.{}[{place}]", list.name)))
        }
        _ => None,
    }
}

/// The key of a configuration that holds the policy.
pub(crate) const KEY: &str = "impact";

/// Returns the line at which `document`, the configuration's table, writes
/// the key at `steps` beneath its table `impact`: the line of the deepest
/// key of them that it holds, or the table's own where it holds none.
fn written_at(document: &declarations::Table, steps: &[Step]) -> u32 {
    let Some(entry) = document.entry(KEY) else {
        return document.line;
    };
    let mut line = entry.line;
    let mut value = &entry.value;
    for step in steps {
        let declarations::Value::Table(table) = value else {
            return line;
        };
        let Some(entry) = table.entry(&step.name) else {
            return line;
        };
        line = entry.line;
        value = &entry.value;
        if let Some(place) = step.place {
            let declarations::Value::List(items) = value else {
                return line;
            };
            let Some((at, item)) = place.checked_sub(1).and_then(|at| items.get(at)) else {
                return line;
            };
            line = *at;
            value = item;
        }
    }
    line
}

/// Returns the refusal of the first key of `paths`, the keys beneath the
/// table `impact` in the order that they come in, each named apart from its
/// path, that this version does not know, with the known key nearest to it
/// and its line in `document`, the configuration's table; none where it
/// knows each.
pub(crate) fn unknown(
    file: &str,
    paths: &[String],
    document: &declarations::Table,
) -> Option<Unjudged> {
    for path in paths {
        let Some(steps) = steps(path) else {
            continue;
        };
        let Some(((keys, above), last)) = known(&steps).zip(steps.last()) else {
            continue;
        };
        let names = keys.iter().map(|row| row.name);
        if names.clone().any(|name| name == last.name) {
            continue;
        }
        let nearest = names.min_by_key(|key| distance(&last.name, key));
        let nearest = nearest.map_or_else(String::new, |key| format!("{above}.{key}"));
        return Some(Unjudged::UnknownKey {
            file: file.to_owned(),
            key: format!("{KEY}.{path}"),
            nearest,
            line: written_at(document, &steps),
        });
    }
    None
}
