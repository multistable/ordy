// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record carries each rule's id once, whatever units a configuration declares: a property over drawn configurations of `[[units]]` whose names hold `/`, whose layers are paths, and whose templates give rules, and beside local files whose rules may spell theirs (6.1 of `docs/spec/record.md`, 15.3 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use declarations::{Entry, Table, Value};

use ports::MemoryProjects;

use super::declared::{OWN, asked, declaring, rule, set, text};
use super::units::texts;
use super::{engine, history, judged};
use crate::check::Unjudged;

/// The files of the drawn trees, each the `__init__.py` of a package.
const FILES: [(&str, &str); 18] = [
    ("x/__init__.py", ""),
    ("x/web/__init__.py", ""),
    ("x/top/__init__.py", ""),
    ("x/reads/__init__.py", ""),
    ("x/levels/__init__.py", ""),
    ("x/a/__init__.py", ""),
    ("x/a/reads/__init__.py", ""),
    ("x/layers/__init__.py", ""),
    ("y/__init__.py", ""),
    ("p/__init__.py", ""),
    ("p/top/__init__.py", ""),
    ("p/layers/__init__.py", ""),
    ("a/__init__.py", ""),
    ("a/x/__init__.py", ""),
    ("a/x/web/__init__.py", ""),
    ("a/x/reads/__init__.py", ""),
    ("shop/__init__.py", ""),
    ("shop/sales/__init__.py", ""),
];

/// A draw of numbers, the same for one seed.
struct Draw(u64);

impl Draw {
    /// Returns a number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(bound.max(1)).unwrap_or(1)).unwrap_or(0)
    }

    /// Returns one of `items`.
    fn pick<'i>(&mut self, items: &[&'i str]) -> &'i str {
        items
            .get(self.below(items.len()))
            .copied()
            .unwrap_or_default()
    }
}

/// Returns a `[[units]]` at `line`, drawn: a match, perhaps a name holding
/// `/`, perhaps layers some of which are paths or a key's word, perhaps
/// levels, open or closed, applying the template `t` or not.
fn units(draw: &mut Draw, line: u32) -> (&'static str, declarations::Table) {
    let matches = ["x", "y", "p/*", "a/x", "x/**", "shop/*", "x/*"];
    let names = ["x/layers", "x/layers/a", "x/*", "*", "x/top"];
    let layers: [&[&str]; 4] = [
        &["web", "reads"],
        &["web", "a/reads"],
        &["web", "levels"],
        &["web", "top"],
    ];
    let mut entries: Vec<Entry> = vec![text("match", line + 1, draw.pick(&matches))];
    if draw.below(2) == 0 {
        entries.push(text("name", line + 2, draw.pick(&names)));
    }
    if draw.below(2) == 0 {
        let drawn = layers
            .get(draw.below(layers.len()))
            .copied()
            .unwrap_or_default();
        entries.push(texts("layers", line + 3, drawn));
    }
    if draw.below(3) == 0 {
        entries.push(texts("levels", line + 4, &["x/top", "x/layers"]));
    }
    if draw.below(2) == 0 {
        entries.push(set("open", line + 5));
    }
    if draw.below(2) == 0 {
        entries.push(text("template", line + 6, "t"));
    }
    rule("units", line, entries)
}

/// Returns `document` with the template `t`, at line 90, where a `[[units]]` of it applies it: its layers once in two, drawn as a `[[units]]`'s are, and one or two forbids whose ids are a layer's word or one of their own.
fn template(draw: &mut Draw, mut document: Table) -> Table {
    let applied = document.entries.iter().any(|entry| {
        let Value::List(items) = &entry.value else {
            return false;
        };
        items.iter().any(
            |(_, item)| matches!(item, Value::Table(table) if table.entry("template").is_some()),
        )
    });
    if !applied {
        return document;
    }
    let mut entries: Vec<Entry> = Vec::new();
    if draw.below(2) == 0 {
        entries.push(texts("layers", 91, &["web", "top"]));
    }
    let forms = (0..=draw.below(2)).map(|at| {
        let line = 92 + 4 * u32::try_from(at).unwrap_or(0);
        let id = draw.pick(&["web", "top", "a", "levels-of"]);
        let given = Table {
            line,
            entries: vec![
                text("id", line + 1, id),
                text("from", line + 2, "."),
                text("to", line + 3, ".."),
            ],
        };
        (line, Value::Table(given))
    });
    let forms: Vec<(u32, Value)> = forms.collect();
    let mut seen: Vec<&Value> = Vec::new();
    let mut ids = forms.iter().filter_map(|(_, form)| match form {
        Value::Table(table) => table.entry("id").map(|entry| &entry.value),
        Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::List(_) | Value::Other(_) => {
            None
        }
    });
    if ids.any(|id| {
        let twice = seen.contains(&id);
        seen.push(id);
        twice
    }) {
        return document;
    }
    entries.push(Entry {
        key: "forbid".to_owned(),
        line: 92,
        value: Value::List(forms),
    });
    document.entries.push(Entry {
        key: "templates".to_owned(),
        line: 89,
        value: Value::Table(Table {
            line: 89,
            entries: vec![Entry {
                key: "t".to_owned(),
                line: 90,
                value: Value::Table(Table { line: 90, entries }),
            }],
        }),
    });
    document
}

/// Every record that a check writes names each rule's id once, whatever units the configuration declares: a configuration that would make one id twice is refused `invalid_configuration`.
///
/// Scenario: over the seeds 1 to 400, one to three `[[units]]` are drawn over the tree of `FILES`, with names that hold `/`, layers that are paths or the words `reads` and `levels`, levels, and a template once in two whose layers and rules' ids may spell another unit's rule, and the check is asked.
///
/// Expected behavior:
/// - each check that answers names each rule's id once among its rules;
/// - each that does not is refused `invalid_configuration`;
/// - both are drawn, and answers with rules of units, and templates in many.
#[test]
fn every_record_names_each_rule_s_id_once() {
    let files = FILES;
    let (mut answered, mut refused, mut given) = (0, 0, 0);
    for seed in 1..=400_u64 {
        let mut draw = Draw(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let tables = (0..=draw.below(3))
            .map(|at| units(&mut draw, 1 + 10 * u32::try_from(at).unwrap_or(0)))
            .collect();
        let document = template(&mut draw, declaring(tables));
        given += usize::from(document.entry("templates").is_some());

        let judged = judged(&asked((&files, &files), document));

        match judged {
            Ok(judged) => {
                let ids: Vec<&str> = judged.rules.iter().map(|rule| rule.id.as_str()).collect();
                let once: BTreeSet<&str> = ids.iter().copied().collect();
                assert_eq!(ids.len(), once.len(), "seed {seed}: {ids:?}");
                answered += usize::from(
                    ids.iter()
                        .any(|id| id.contains('/') && !id.starts_with("ordy/")),
                );
            }
            Err(Unjudged::InvalidConfiguration { .. }) => refused += 1,
            Err(other) => panic!("seed {seed}: {other:?}"),
        }
    }
    assert!(answered > 50 && refused > 20, "{answered}, {refused}");
    assert!(given > 100, "{given}");
}

/// Returns the local file at `line` 1 of a folder of `FILES`, drawn: one or two forbids, each from its folder to its parent, whose ids are a template's rule's, a layer's word or one of their own.
fn local(draw: &mut Draw) -> (&'static str, Table) {
    let folders = [
        "x/web/ordy.toml",
        "x/ordy.toml",
        "p/top/ordy.toml",
        "a/x/ordy.toml",
        "shop/sales/ordy.toml",
        "y/ordy.toml",
    ];
    let path = draw.pick(&folders);
    let count = 1 + draw.below(2);
    let ids: Vec<&str> = (0..count)
        .map(|_| draw.pick(&["web", "top", "a", "levels-of", "own"]))
        .collect();
    let forms = ids.iter().enumerate().map(|(at, id)| {
        let line = 1 + 4 * u32::try_from(at).unwrap_or(0);
        let entries = vec![
            text("id", line + 1, id),
            text("from", line + 2, "."),
            text("to", line + 3, ".."),
        ];
        rule("forbid", line, entries)
    });
    (path, declaring(forms.collect()))
}

/// Every record that a check writes names each rule's id once beside local files too: a local file's rule, `<unit>/<id>`, that spells a rule of its unit's template, or another unit's rule, refuses the check `invalid_configuration`, as two rules of one id of the root do.
///
/// Scenario: over the seeds 1 to 400, the configurations of `every_record_names_each_rule_s_id_once` are drawn, each beside a local file in a folder of `FILES` that may be a unit's, whose rules' ids may be a template's, a layer's word, or their own; the check is asked.
///
/// Expected behavior:
/// - each check that answers names each rule's id once among its rules;
/// - each that does not is refused `invalid_configuration`, at a file and a line;
/// - both are drawn, and answers with a local file's rule.
#[test]
fn every_record_names_each_rule_s_id_once_beside_local_files() {
    let (mut answered, mut refused) = (0, 0);
    for seed in 1..=400_u64 {
        let mut draw = Draw(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let tables = (0..=draw.below(3))
            .map(|at| units(&mut draw, 1 + 10 * u32::try_from(at).unwrap_or(0)))
            .collect();
        let document = template(&mut draw, declaring(tables));
        let (path, local) = local(&mut draw);
        let mut files: Vec<(&str, &str)> = FILES.to_vec();
        files.extend([("ordy.toml", OWN), (path, "# local\n")]);
        let projects = MemoryProjects::new()
            .with_document(OWN.as_bytes(), &[], Ok(Some(document)))
            .with_document(b"# local\n", &[], Ok(Some(local)));

        let judged = judged(&engine(&files, history(&files, &files), projects));

        match judged {
            Ok(judged) => {
                let ids: Vec<&str> = judged.rules.iter().map(|rule| rule.id.as_str()).collect();
                let once: BTreeSet<&str> = ids.iter().copied().collect();
                assert_eq!(ids.len(), once.len(), "seed {seed}: {ids:?}");
                let made = judged.local_files.iter().flat_map(|file| &file.rules);
                answered += usize::from(made.count() > 0);
            }
            Err(Unjudged::InvalidConfiguration { line, .. }) => {
                assert!(line.is_some(), "seed {seed}");
                refused += 1;
            }
            Err(other) => panic!("seed {seed}: {other:?}"),
        }
    }
    assert!(answered > 30 && refused > 20, "{answered}, {refused}");
}
