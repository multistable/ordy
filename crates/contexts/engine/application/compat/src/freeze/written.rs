// SPDX-License-Identifier: MIT OR Apache-2.0
//! The contracts drafted written as one flat file: the session's root packages those that the contracts ask, `include_external_packages` where one names an external package, and `exclude_type_checking_imports` where the larger group of contracts follows the imports up to `loaded`, which import-linter decides once for the whole run; then each contract in the order of its first rule's place, its id made unique among the file's, `name = <id>`, why as the comment above it and what to do with a breach as its `broken_contract_guidance`.

use std::collections::BTreeSet;

use graph::Point;

use super::frozen::{Contract, Flat};
use crate::ini::{Section, Text, written};

/// The session's section, and the prefix of a contract's.
const SECTION: &str = "importlinter";

/// Returns the point that the larger group of `contracts` follows the
/// imports up to, `mentioned` where they are as many, as import-linter's
/// default is.
fn point(contracts: &[Contract]) -> Point {
    let loaded = contracts
        .iter()
        .filter(|contract| contract.point == Point::Loaded)
        .count();
    if loaded * 2 > contracts.len() {
        Point::Loaded
    } else {
        Point::Mentioned
    }
}

/// Returns `contracts` parted by the point that the file follows: those
/// that follow it, and those that follow another, with that point.
pub(super) fn parted(contracts: Vec<Contract>) -> (Point, Vec<Contract>, Vec<Contract>) {
    let point = point(&contracts);
    let (kept, left) = contracts
        .into_iter()
        .partition(|contract| contract.point == point);
    (point, kept, left)
}

/// Returns `id` made unique among `given`, with `-2`, `-3` and so on where
/// it is there, and gives it.
fn unique(given: &mut BTreeSet<String>, id: &str) -> String {
    let mut made = id.to_owned();
    let mut count = 1_usize;
    while given.contains(&made) {
        count += 1;
        made = format!("{id}-{count}");
    }
    given.insert(made.clone());
    made
}

/// Returns the section of `contract`, under `id`.
fn section(contract: &Contract, id: &str) -> Section {
    let mut keys = vec![
        ("name".to_owned(), Text::One(id.to_owned())),
        (
            "type".to_owned(),
            Text::One(contract.kind.name().to_owned()),
        ),
    ];
    for (key, value) in &contract.options {
        if !matches!(value, Text::Lines(items) if items.is_empty()) {
            keys.push(((*key).to_owned(), value.clone()));
        }
    }
    if !contract.ignores.is_empty() {
        keys.push((
            "ignore_imports".to_owned(),
            Text::Lines(contract.ignores.clone()),
        ));
    }
    let (why, fix) = &contract.words;
    if let Some(fix) = fix {
        keys.push((
            "broken_contract_guidance".to_owned(),
            Text::One(fix.clone()),
        ));
    }
    Section {
        name: format!("{SECTION}:contract:{id}"),
        above: why.iter().cloned().collect(),
        keys,
    }
}

/// Returns `contracts`, which follow the imports up to `point`, written as
/// one file, with each contract written.
pub(super) fn file(point: Point, mut contracts: Vec<Contract>) -> (String, Vec<Flat>) {
    contracts.sort_by(|one, other| one.place.cmp(&other.place));
    let roots: BTreeSet<String> = contracts
        .iter()
        .flat_map(|contract| contract.roots.iter().cloned())
        .collect();
    let mut session = vec![("root_packages".to_owned(), super::frozen::lines(roots))];
    if contracts.iter().any(|contract| contract.external) {
        session.push((
            "include_external_packages".to_owned(),
            Text::One("True".to_owned()),
        ));
    }
    if point == Point::Loaded {
        session.push((
            "exclude_type_checking_imports".to_owned(),
            Text::One("True".to_owned()),
        ));
    }
    let mut sections = vec![Section {
        name: SECTION.to_owned(),
        above: Vec::new(),
        keys: session,
    }];
    let mut given = BTreeSet::new();
    let mut flat = Vec::new();
    for contract in &contracts {
        let id = unique(&mut given, &contract.id);
        sections.push(section(contract, &id));
        flat.push(Flat {
            id,
            kind: contract.kind.name().to_owned(),
            rules: contract.rules.clone(),
            units: contract.units.clone(),
        });
    }
    (written(&sections), flat)
}
