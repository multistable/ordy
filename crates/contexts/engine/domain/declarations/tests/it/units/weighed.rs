// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the grants of many units are on a head, where each reads its siblings by a glob alike: each glob matched once, and each unit's grant that glob less the unit (13.12 and 13.13 of `docs/spec/rules.md`).

use graph::{Atoms, Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};
use ordy_declarations::{read, resolve, weighed};

use super::{table, text, texts, top};

/// How many units the head holds.
const UNITS: usize = 1_000;

/// The grants of 1,000 units, each reading the `const.py` and the `__init__.py` of every unit by a glob, are weighed with each glob matched once on the head, so that weighing them costs their files and not a match of every file for each grant.
///
/// Scenario: `*` matches 1,000 units, each a folder of `__init__.py`, `const.py` and `api.py`, its `api.py` loading the next unit's `const.py`; its `reads` are `../*/const.py` and `../*/__init__.py`, and its `publishes` is `.`. Weighing that matched the two globs for each grant and for each rule would match each of the head's 3,000 paths 8,000 times, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - the units make 3,000 grants, two of `reads` and one of `publishes` for each unit;
/// - none is overridden, since no other rule forbids what it grants, so weighing finds nothing.
#[test]
fn the_grants_that_many_units_read_alike_by_a_glob_are_weighed_with_it_matched_once() {
    let names: Vec<String> = (0..UNITS).map(|at| format!("u{at:04}")).collect();
    let paths: Vec<String> = names
        .iter()
        .flat_map(|name| ["__init__.py", "const.py", "api.py"].map(|file| format!("{name}/{file}")))
        .collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let document = top(vec![table(
        2,
        &[
            ("match", text("*")),
            ("reads", texts(4, &["../*/const.py", "../*/__init__.py"])),
            ("publishes", texts(5, &["."])),
        ],
    )]);
    let made = resolve(&read(&document, "ordy.toml").unwrap(), &paths);
    let mut builder = Builder::default();
    for path in &paths {
        builder.file(path, Kind::Source);
    }
    for unit in &made.units {
        let held: Vec<&str> = unit
            .files
            .iter()
            .filter_map(|at| paths.get(*at).copied())
            .collect();
        builder.unit(&unit.name, &held);
    }
    for (at, name) in names.iter().enumerate() {
        let next = &names[(at + 1) % UNITS];
        builder.edge(
            &format!("{name}/api.py"),
            &format!("{next}/const.py"),
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    let snapshot = Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap();
    let head: Graph<'_, Head> = Graph::of(&snapshot);

    let found = weighed(&Atoms::of(&head), &made.grants, &made.rules);

    assert_eq!((made.units.len(), made.grants.len()), (UNITS, 3 * UNITS));
    assert_eq!(found, []);
}
