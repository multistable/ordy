// SPDX-License-Identifier: MIT OR Apache-2.0
//! The draft of a codebase that declares nothing, held equal to the reference model's on drawn codebases, every rule of it kept, and one broken once a grant is taken out.

use graph::{Graph, Head};
use model::declarations::{Entry, Table, Value};
use model::draft as reference;
use model::laws::Random;
use model::rules::Verdict;
use ordy_declarations::{drafted, held};
use rules::draft;

use self::drawn::{Codebase, codebase};
use super::held::table;

mod drawn;

/// The seeds of the codebases that are drafted whole.
const SEEDS: std::ops::Range<u64> = 0..3000;

/// The seeds of the codebases whose drafts lose each of their grants, fewer, since each grant is judged by itself.
const LOSING: std::ops::Range<u64> = 0..1000;

/// Returns the document of the engine's draft of `codebase`.
fn engine(codebase: &Codebase) -> ordy_declarations::Table {
    drafted(&draft(&Graph::<Head>::of(&codebase.frozen)))
}

/// Returns whether the engine holds that a check of `codebase` keeps every
/// rule of `document`.
fn holds(codebase: &Codebase, document: &Table) -> bool {
    held(&Graph::<Head>::of(&codebase.frozen), &table(document)).is_ok()
}

/// Returns the entries of the `[[units]]` of `document`.
fn units(document: &Table) -> Vec<&[Entry]> {
    let Some(Value::List(units)) = document.entry("units").map(|entry| &entry.value) else {
        return Vec::new();
    };
    let entries = units.iter().filter_map(|(_, unit)| {
        let Value::Table(unit) = unit else {
            return None;
        };
        Some(unit.entries.as_slice())
    });
    entries.collect()
}

/// Returns the document whose `[[units]]` hold `units`, the one at `place` with `entries` in place of its own.
fn instead(units: &[&[Entry]], place: usize, entries: &[Entry]) -> Table {
    let tables = units.iter().enumerate().map(|(at, unit)| {
        let entries = if at == place { entries } else { unit };
        let entries = entries.to_vec();
        (0, Value::Table(Table { line: 0, entries }))
    });
    let units = Entry {
        key: "units".to_owned(),
        line: 0,
        value: Value::List(tables.collect()),
    };
    Table {
        line: 0,
        entries: vec![units],
    }
}

/// Returns `document` once for each grant that it holds, without that grant, and without the key that held it alone, since a list of none is refused.
fn each_without_a_grant(document: &Table) -> Vec<Table> {
    let units = units(document);
    let mut without = Vec::new();
    for (place, unit) in units.iter().enumerate() {
        for (key, entry) in unit.iter().enumerate() {
            let Value::List(grants) = &entry.value else {
                continue;
            };
            for grant in 0..grants.len() {
                let mut grants = grants.clone();
                grants.remove(grant);
                let mut entries = unit.to_vec();
                entries.remove(key);
                if !grants.is_empty() {
                    let value = Value::List(grants);
                    entries.insert(
                        key,
                        Entry {
                            value,
                            ..entry.clone()
                        },
                    );
                }
                without.push(instead(&units, place, &entries));
            }
        }
    }
    without
}

/// Returns whether a unit of `document` stands in another's folder.
fn nests(document: &Table) -> bool {
    let matches = units(document).into_iter().filter_map(|unit| {
        let Value::Text(path) = &unit.first()?.value else {
            return None;
        };
        Some(path.as_str())
    });
    let matches: Vec<&str> = matches.collect();
    matches.iter().any(|outer| {
        let folder = format!("{outer}/");
        matches.iter().any(|inner| inner.starts_with(&folder))
    })
}

/// The draft of a codebase is the one that its page states, and a check of that codebase keeps every rule of it, with no possible breach.
///
/// Scenario: on 3000 drawn codebases, of one to three roots that may nest, with packages, modules, stubs, test files and files that no import names, and edges of every certainty, hop word and mechanism between them, the engine and the reference model each draft, and each judges the model's draft.
///
/// Expected behavior:
/// - the engine's document is the model's;
/// - the model finds every rule of it kept, and the engine holds it;
/// - more than 1000 of the codebases draft two units or more, more than 100 no unit, and more than 20 units that nest, so that each kind is judged.
#[test]
fn every_drafted_rule_is_kept_by_the_codebase_that_it_is_drafted_from() {
    let (mut several, mut none, mut nested) = (0, 0, 0);
    for seed in SEEDS {
        let codebase = codebase(&mut Random::new(seed)).unwrap();
        let document = reference::draft(&codebase.graph, &codebase.modules);

        assert_eq!(engine(&codebase), table(&document), "seed {seed}");
        let verdicts = reference::verdicts(&document, &codebase.graph);
        let verdicts = verdicts.unwrap_or_else(|| panic!("seed {seed}: {document:?}"));
        for (rule, verdict) in verdicts {
            assert_eq!(verdict, Verdict::Kept, "seed {seed}: {rule}");
        }
        assert!(holds(&codebase, &document), "seed {seed}");

        match units(&document).len() {
            0 => none += 1,
            _ => several += 1,
        }
        nested += usize::from(nests(&document));
    }
    assert!(several > 1000, "{several}");
    assert!(none > 100, "{none}");
    assert!(nested > 20, "{nested}");
}

/// A draft grants no more than the code needs: without any one of its grants, a rule of it is no longer kept, and the engine does not hold it.
///
/// Scenario: each grant of the draft of each of 1000 drawn codebases, save those whose units nest, is taken out in turn, the fault that a draft could have, and both the model and the engine judge what is left.
///
/// Expected behavior:
/// - the model finds a rule broken, or possibly broken;
/// - the engine refuses to hold it;
/// - more than 500 grants are taken out.
#[test]
fn a_draft_without_one_of_its_grants_is_not_held() {
    let mut taken = 0;
    for seed in LOSING {
        let codebase = codebase(&mut Random::new(seed)).unwrap();
        let document = reference::draft(&codebase.graph, &codebase.modules);
        if nests(&document) {
            continue;
        }
        for less in each_without_a_grant(&document) {
            let verdicts = reference::verdicts(&less, &codebase.graph);
            let verdicts = verdicts.unwrap_or_else(|| panic!("seed {seed}: {less:?}"));
            let broken = verdicts.values().any(|verdict| *verdict != Verdict::Kept);
            assert!(broken, "seed {seed}: {less:?}");
            assert!(!holds(&codebase, &less), "seed {seed}: {less:?}");
            taken += 1;
        }
    }
    assert!(taken > 500, "{taken}");
}
