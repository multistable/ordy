// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head's files drawn as a tree of folders and modules, and a configuration that declares units on it with `[[units]]`.

use crate::declarations::{Table, Value};

use super::super::random::Random;
use super::documents::lined;

/// The paths of which [`paths`] draws some: packages, a folder that is no
/// package, modules with a `.pyi` beside them, private modules, and files
/// outside the folders that a match names.
const PATHS: [&str; 22] = [
    "lib/a.py",
    "lib/b/c.py",
    "setup.py",
    "src/billing.py",
    "src/billing.pyi",
    "src/kernel/ids.py",
    "src/sales/__init__.py",
    "src/sales/_private.py",
    "src/sales/api/views.py",
    "src/sales/domain/__init__.py",
    "src/sales/domain/model.py",
    "src/sales/types.pyi",
    "src/shop/__init__.py",
    "src/shop/api/__init__.py",
    "src/shop/api/views.py",
    "src/shop/domain/_rules.py",
    "src/shop/domain/model.py",
    "src/shop/infra/db.py",
    "src/shop/util.py",
    "src/shopping/cart.py",
    "src/x__init__.py",
    "tests/test_shop.py",
];

/// Returns the paths of a head's files, in their order: each of `PATHS`
/// three times in four, and always the shop's model.
#[must_use]
pub fn paths(random: &mut Random) -> Vec<String> {
    PATHS
        .iter()
        .filter(|path| **path == "src/shop/domain/model.py" || !random.one_in(4))
        .map(|path| (*path).to_owned())
        .collect()
}

/// Returns the text `text` as a value.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns one of `items`, drawn, as a value.
fn one(random: &mut Random, items: &[&str]) -> Value {
    text(random.pick(items).copied().unwrap_or_default())
}

/// Returns `items` as an array of their texts.
fn texts(items: &[&str]) -> Value {
    Value::List(items.iter().map(|item| (0, text(item))).collect())
}

/// Returns a table that holds `entries`, in order.
fn table(entries: Vec<(&str, Value)>) -> Table {
    Table {
        line: 0,
        entries: entries
            .into_iter()
            .map(|(key, value)| crate::declarations::Entry {
                key: key.to_owned(),
                line: 0,
                value,
            })
            .collect(),
    }
}

/// Returns one to three of `choices`, each a value of a list, in an order
/// drawn.
fn some(random: &mut Random, choices: &[Value]) -> Value {
    let mut chosen: Vec<(u32, Value)> = Vec::new();
    for _ in 0..=random.below(3) {
        if let Some(choice) = random.pick(choices) {
            chosen.push((0, choice.clone()));
        }
    }
    Value::List(chosen)
}

/// Returns the levels of layers that a `[[units]]` may declare: a layer, a
/// path below one, peers, a table of `open`, one that no unit holds, and,
/// once in a while, one that is no path inside a unit.
fn layers(random: &mut Random) -> Value {
    let open = Value::Table(table(vec![("open", texts(&["api", "util"]))]));
    let mut choices = vec![
        text("api"),
        text("domain"),
        text("infra"),
        text("domain/model"),
        text("missing"),
        texts(&["api", "infra"]),
        open,
    ];
    if random.one_in(16) {
        choices.push(one(random, &["../up", "a*", ""]));
    }
    some(random, &choices)
}

/// Returns the levels of units that a `[[units]]` may declare, by names
/// that its units may have, and one that none has.
fn levels(random: &mut Random) -> Value {
    let choices = [
        text("shop"),
        text("sales"),
        text("billing"),
        text("ghost"),
        texts(&["shop", "sales"]),
        Value::Table(table(vec![("open", texts(&["sales", "kernel"]))])),
    ];
    some(random, &choices)
}

/// What draws a value.
type Draws<'d> = &'d dyn Fn(&mut Random) -> Value;

/// Returns a table of `keys`, each with what `value` draws, each key once
/// in two, or none where it would hold none.
fn keyed(
    random: &mut Random,
    keys: &[&str],
    value: impl Fn(&mut Random) -> Value,
) -> Option<Value> {
    let mut entries: Vec<(&str, Value)> = Vec::new();
    for key in keys {
        if random.one_in(2) {
            entries.push((key, value(random)));
        }
    }
    (!entries.is_empty()).then(|| Value::Table(table(entries)))
}

/// Returns a `[[units]]` drawn on the paths of [`paths`]: a match of one
/// path or glob, or of two, or, once in ten, of every path below `src`; a name once in four; layers once in two and
/// levels once in three; a table of points, of mechanisms, of why and of
/// fix, each once in three; what its units read and publish, each once in
/// two; open and exhaustive, each once in four; a mode and a strictness
/// once in three each. Once in a while a value is one that the format
/// refuses: a match that writes no path, a name with more `*` than its
/// match, a layer outside a unit, or a path that a unit cannot read.
fn units(random: &mut Random) -> Table {
    let globs = [
        "src/*",
        "src/shop",
        "src/*/domain",
        "src/s*",
        "lib/*",
        "nowhere/*",
        "src/billing",
        "src/x__init__",
    ];
    let mut homes = vec![random.pick(&globs).copied().unwrap_or_default()];
    if random.one_in(4) {
        homes.extend(random.pick(&globs));
    }
    if random.one_in(10) {
        homes = vec!["src/**"];
    }
    let mut matched = Value::List(homes.iter().map(|home| (0, text(home))).collect());
    if homes.len() == 1 {
        matched = text(homes.first().copied().unwrap_or_default());
    }
    if random.one_in(16) {
        matched = one(random, &["(", ".", "kind:source"]);
    }
    let mut entries = vec![("match", matched)];
    if random.one_in(4) {
        let starred = homes.iter().all(|home| home.contains('*'));
        let name = if random.one_in(10) {
            one(random, &["*-*", "a//b"])
        } else if starred {
            one(random, &["ctx-*", "*", "a/*"])
        } else {
            text("the-shop")
        };
        entries.push(("name", name));
    }
    if random.one_in(2) {
        entries.push(("layers", layers(random)));
    }
    if random.one_in(3) {
        entries.push(("levels", levels(random)));
    }
    let points = ["at-import", "loaded", "mentioned"];
    let point = |random: &mut Random| one(random, &points);
    let labels = |random: &mut Random| {
        let labels = [
            ["import statement"].as_slice(),
            &["parent package", "declared"],
        ];
        texts(random.pick(&labels).copied().unwrap_or_default())
    };
    let words = |_: &mut Random| text("Its author says so.");
    let kinds = ["reads", "publishes", "layers", "levels"];
    let tables: [(&str, &[&str], Draws<'_>); 4] = [
        ("when", &["layers", "levels"], &point),
        ("mechanisms", &kinds, &labels),
        (
            "why",
            &["reads", "publishes", "layers", "levels", "exhaustive"],
            &words,
        ),
        (
            "fix",
            &["reads", "publishes", "layers", "levels", "exhaustive"],
            &words,
        ),
    ];
    for (key, keys, value) in tables {
        if random.one_in(3)
            && let Some(held) = keyed(random, keys, value)
        {
            entries.push((key, held));
        }
    }
    let reads = [
        "../kernel",
        "..",
        "../*/api",
        "//lib",
        "nothing",
        "api",
        "../billing.py",
    ];
    let publishes = ["api", "*", "domain/model.py", "ghost", "domain/*"];
    for (key, choices) in [
        ("reads", reads.as_slice()),
        ("publishes", publishes.as_slice()),
    ] {
        if random.one_in(2) {
            let mut choices: Vec<Value> = choices.iter().map(|choice| text(choice)).collect();
            if random.one_in(20) {
                choices = vec![text(
                    random
                        .pick(&["reach(", "../../.."])
                        .copied()
                        .unwrap_or_default(),
                )];
            }
            entries.push((key, some(random, &choices)));
        }
    }
    if random.one_in(2) {
        let mut items = match entries.iter().position(|(key, _)| *key == "publishes") {
            Some(at) => match entries.remove(at).1 {
                Value::List(items) => items,
                value @ (Value::Text(_)
                | Value::Whole(_)
                | Value::Boolean(_)
                | Value::Table(_)
                | Value::Other) => vec![(0, value)],
            },
            None => Vec::new(),
        };
        for _ in 0..=random.below(2) {
            items.push((0, Value::Table(published_to(random))));
        }
        entries.push(("publishes", Value::List(items)));
    }
    if random.one_in(4) {
        entries.push(("open", Value::Boolean(true)));
    }
    if random.one_in(4) {
        let except = Value::Table(table(vec![("except", texts(&["util", "_rules.py"]))]));
        let exhaustive = if random.one_in(2) {
            Value::Boolean(true)
        } else {
            except
        };
        entries.push(("exhaustive", exhaustive));
    }
    match random.below(9) {
        0..=2 => entries.push(("mode", one(random, &["hold", "report"]))),
        3 | 4 => entries.push(("possible", text("hold"))),
        _ => {}
    }
    table(entries)
}

/// Returns an entry of `publishes` with a `to`: a path of the unit and
/// one to three units or folders that may name it, read from it; once in a
/// while a `to` that names a file or no unit or folder, an empty or a
/// shapeless `to`, one lacking, or a key that the entry does not hold.
fn published_to(random: &mut Random) -> Table {
    let paths = ["api", "domain", "*", "ghost", "domain/*"];
    let to = [
        "../*/api",
        "..",
        "//lib",
        "unit:sales",
        "unit:*",
        "../ghost",
        "../*",
    ];
    let mut to: Vec<Value> = to.iter().map(|choice| text(choice)).collect();
    if random.one_in(24) {
        to = vec![one(
            random,
            &["../billing.py", "kind:source", "../*/api.pyi"],
        )];
    }
    let to = match random.below(80) {
        0 => return table(vec![("path", one(random, &paths))]),
        1 => Value::Whole(3),
        2 => Value::List(Vec::new()),
        _ => some(random, &to),
    };
    let mut entries = vec![("path", one(random, &paths)), ("to", to)];
    if random.one_in(80) {
        entries.push(("from", text("..")));
    }
    table(entries)
}

/// Returns a configuration that declares one to three `[[units]]`, drawn as
/// [`units`] draws one, each line its own.
#[must_use]
pub fn units_document(random: &mut Random) -> Table {
    let items: Vec<(u32, Value)> = (0..=random.below(3))
        .map(|_| (0, Value::Table(units(random))))
        .collect();
    lined(&table(vec![("units", Value::List(items))]))
}
