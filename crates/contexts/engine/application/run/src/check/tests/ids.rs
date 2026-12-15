// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record carries each rule's id once, whatever units a configuration declares: a property over drawn configurations of `[[units]]` whose names hold `/` and whose layers are paths (6.1 of `docs/spec/record.md`).

use std::collections::BTreeSet;

use declarations::Entry;

use super::declared::{asked, declaring, rule, set, text};
use super::judged;
use super::units::texts;
use crate::check::Unjudged;

/// The files of the drawn trees, each the `__init__.py` of a package.
const FILES: [(&str, &str); 17] = [
    ("x/__init__.py", ""),
    ("x/web/__init__.py", ""),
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
/// levels, open or closed.
fn units(draw: &mut Draw, line: u32) -> (&'static str, declarations::Table) {
    let matches = ["x", "y", "p/*", "a/x", "x/**", "shop/*", "x/*"];
    let names = ["x/layers", "x/layers/a", "x/*", "*", "x/top"];
    let layers: [&[&str]; 3] = [&["web", "reads"], &["web", "a/reads"], &["web", "levels"]];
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
    rule("units", line, entries)
}

/// Every record that a check writes names each rule's id once, whatever units the configuration declares: a configuration that would make one id twice is refused `invalid_configuration`.
///
/// Scenario: over the seeds 1 to 400, one to three `[[units]]` are drawn over the tree of `FILES`, with names that hold `/`, layers that are paths or the words `reads` and `levels`, and levels, and the check is asked.
///
/// Expected behavior:
/// - each check that answers names each rule's id once among its rules;
/// - each that does not is refused `invalid_configuration`;
/// - both are drawn, and answers with rules of units.
#[test]
fn every_record_names_each_rule_s_id_once() {
    let files = FILES;
    let (mut answered, mut refused) = (0, 0);
    for seed in 1..=400_u64 {
        let mut draw = Draw(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let tables = (0..=draw.below(3))
            .map(|at| units(&mut draw, 1 + 10 * u32::try_from(at).unwrap_or(0)))
            .collect();

        let judged = judged(&asked((&files, &files), declaring(tables)));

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
}
