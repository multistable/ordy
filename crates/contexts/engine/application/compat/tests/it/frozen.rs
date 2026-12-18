// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each contract file of import-linter's own tests and of four projects, migrated to native declarations and frozen back to a flat file, reads in its normal form as it did, but for what the migration lists and the four differences of 8.2 of `docs/spec/migrate.md`; and declarations written by hand, frozen (`declared.rs`).

use std::collections::{BTreeMap, BTreeSet};

use declarations::{Declarations, read as read_top, read_local};
use graph::{Graph, Head};
use ordy_compat::{
    Cause, Flat, Given, Migration, Normal, Normalized, State, freeze, migrate_modules, normalized,
};

use super::cases::{built, ini, read};

mod declared;

/// The top's configuration, as a migration writes it.
const ROOT: &str = "ordy.toml";

/// Returns the declarations of `migration`'s files, read as a check reads
/// them.
#[expect(
    clippy::unwrap_used,
    reason = "a migration whose files do not read back fails the test, as an assertion does"
)]
fn declared(migration: &Migration) -> Declarations {
    let mut declarations = Declarations::default();
    let mut locals = Vec::new();
    for written in &migration.files {
        if written.file == ROOT {
            declarations = read_top(&written.document, ROOT).unwrap();
        } else {
            locals.push(read_local(&written.document, &written.file).unwrap());
        }
    }
    declarations.locals = locals;
    declarations
}

/// Returns the fields of `normal` that differ from `other`'s, each by its
/// key with both values.
fn differing(normal: &Normal, other: &Normal) -> Vec<String> {
    let keys: BTreeSet<&String> = normal.fields.keys().chain(other.fields.keys()).collect();
    let mut differing = Vec::new();
    if normal.kind != other.kind {
        differing.push(format!("type {} / {}", normal.kind, other.kind));
    }
    for key in keys {
        let (one, two) = (normal.fields.get(key), other.fields.get(key));
        if one != two {
            differing.push(format!("{key} {one:?} / {two:?}"));
        }
    }
    differing
}

/// Returns whether `held`, the root packages of a frozen file, lacks of
/// `roots`, those of the file that it was migrated from, only packages of
/// one file on `graph`, which no folder holds.
fn lone(graph: &Graph<'_, Head>, roots: &[String], held: &[String]) -> bool {
    let files: BTreeSet<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    roots
        .iter()
        .filter(|root| !held.contains(root))
        .all(|root| files.contains(format!("{root}.py").as_str()))
        && held.iter().all(|root| roots.contains(root))
}

/// Returns whether `normal` and `frozen` differ only in their layers, and
/// there only in the parentheses of a layer that is optional.
fn optional(normal: &Normal, frozen: &Normal) -> bool {
    let plain = |normal: &Normal| {
        let mut fields = normal.fields.clone();
        if let Some(layers) = fields.get_mut("layers") {
            for layer in layers.iter_mut() {
                *layer = layer.replace(['(', ')'], "");
            }
        }
        fields
    };
    normal.fields != frozen.fields && plain(normal) == plain(frozen)
}

/// Adds to `unlisted` each option of the session of `before`, the file
/// that a case gives, that `after`, its `migration` frozen on `graph`,
/// holds otherwise and that no cause explains, by `label`; and to `listed`
/// the cause of each other that differs, among them a contract that the
/// migration lists.
fn session(
    (graph, migration): (&Graph<'_, Head>, &Migration),
    (before, after): (&Normalized, &Normalized),
    label: &str,
    (unlisted, listed): (&mut Vec<String>, &mut BTreeMap<String, usize>),
) {
    let left = migration.contracts.iter().any(|contract| {
        matches!(contract.state, State::NotMigrated(_))
            || migration
                .left
                .iter()
                .any(|left| left.contract == contract.id)
    });
    for (key, value) in &before.session {
        let held = after.session.get(key).cloned().unwrap_or_default();
        let cause = match key.as_str() {
            _ if held == *value => continue,
            "root_packages" if lone(graph, value, &held) => "a root package of one file",
            "include_external_packages" if held == ["True"] => "an external package named",
            "include_external_packages" if left => "a contract listed",
            _ => {
                unlisted.push(format!("{label} session {key}: {value:?} / {held:?}"));
                continue;
            }
        };
        *listed.entry(cause.to_owned()).or_default() += 1;
    }
}

/// Returns how `normal`, a contract of a case, and `frozen`, the one that
/// its migration froze to, `flat`, differ, the contract having become
/// `rules`: field by field, but in the marks of optional layers alone; by
/// id, where the flat contract is no unit's; and by the rules that it was
/// written from; and whether they differ in those marks alone.
fn compared(
    (normal, frozen): (&Normal, &Normal),
    flat: &Flat,
    rules: &BTreeSet<&String>,
) -> (Vec<String>, bool) {
    let marked = optional(normal, frozen);
    let mut differs = if marked {
        Vec::new()
    } else {
        differing(normal, frozen)
    };
    if normal.id != frozen.id && flat.units.is_empty() {
        differs.push(format!("id {} / {}", normal.id, frozen.id));
    }
    let written: BTreeSet<&String> = flat.rules.iter().collect();
    if written != *rules {
        differs.push(format!("rules {rules:?} / {written:?}"));
    }
    (differs, marked)
}

/// Returns the places among `flat` of the contracts written from a rule of
/// `rules` or a unit of `units`.
fn written_in(flat: &[Flat], rules: &BTreeSet<&String>, units: &[String]) -> Vec<usize> {
    flat.iter()
        .enumerate()
        .filter(|(_, flat)| {
            flat.rules.iter().any(|rule| rules.contains(rule))
                || flat.units.iter().any(|unit| units.contains(unit))
        })
        .map(|(at, _)| at)
        .collect()
}

/// Returns each difference between `file` and the file that its migration
/// on `graph` freezes to, in their normal forms, that the migration does
/// not list: of the session, a line that names its key; of a contract, a
/// line that names it and its fields; and the causes of those it lists.
#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a file that a case gives and that does not read fails the test, as an assertion does"
)]
fn round_trip(
    graph: &Graph<'_, Head>,
    file: &str,
    label: &str,
) -> (Vec<String>, BTreeMap<String, usize>) {
    let given = Given::Ini(file.to_owned());
    let Ok(migration) = migrate_modules(graph, &given) else {
        return (Vec::new(), BTreeMap::new());
    };
    let frozen = freeze(graph, &declared(&migration));
    let before = normalized(&given).unwrap();
    let Ok(after) = normalized(&Given::Ini(frozen.text.clone())) else {
        return (
            vec![format!(
                "{label}: the frozen file does not read\n{}",
                frozen.text
            )],
            BTreeMap::new(),
        );
    };
    let mut unlisted = Vec::new();
    let mut listed: BTreeMap<String, usize> = BTreeMap::new();
    let migrated = migration
        .contracts
        .iter()
        .any(|contract| matches!(contract.state, State::Migrated));
    if migrated {
        let tallies = (&mut unlisted, &mut listed);
        session((graph, &migration), (&before, &after), label, tallies);
    }
    for (at, contract) in migration.contracts.iter().enumerate() {
        let causes: BTreeSet<Cause> = migration
            .left
            .iter()
            .filter(|left| left.contract == contract.id)
            .map(|left| left.cause)
            .collect();
        let rules: BTreeSet<&String> = contract.rules.iter().collect();
        let written = written_in(&frozen.contracts, &rules, &contract.units);
        let differs = match (&contract.state, written.as_slice()) {
            (State::NotMigrated(_), []) => Vec::new(),
            (State::NotMigrated(_), _) => vec!["frozen though not migrated".to_owned()],
            (State::Migrated, [one]) => {
                let normals = (&before.contracts[at], &after.contracts[*one]);
                let (differs, marked) = compared(normals, &frozen.contracts[*one], &rules);
                if marked {
                    *listed
                        .entry("an optional layer that the head holds".to_owned())
                        .or_default() += 1;
                }
                differs
            }
            (State::Migrated, _) => vec![format!("frozen to {} contracts", written.len())],
        };
        if differs.is_empty() {
            *listed.entry("same".to_owned()).or_default() +=
                usize::from(matches!(contract.state, State::Migrated));
            continue;
        }
        if causes.is_empty() {
            unlisted.push(format!("{label} {}: {}", contract.id, differs.join("; ")));
        } else {
            for cause in causes {
                *listed.entry(format!("{cause:?}")).or_default() += 1;
            }
        }
    }
    (unlisted, listed)
}

/// Each contract of import-linter's own tests, migrated and frozen back, reads as it did but for what the migration lists.
///
/// Scenario: each case recorded from import-linter 2.15's tests, its contract file and its graph, migrated, the migration read back as a check reads it, frozen on the same graph, and both files read in their normal form.
///
/// Expected behavior:
/// - the session and each contract that the migration lists nothing of read the same, field by field, under the same id, and the frozen contract is written from the rules that the contract became;
/// - what differs else is of a contract that the migration lists, by the migration's cause, or one of 8.2's four: a root package of one file, which the frozen `root_packages` lack; `include_external_packages`, set where an external package is named; an optional layer that the graph holds, written as no optional one; and the id of a `layers` contract that became a unit, which the unit's name replaces;
/// - a contract that is not migrated is not frozen, and more than a hundred contracts read the same.
#[test]
fn each_contract_of_import_linter_s_tests_freezes_back_to_itself() {
    let recorded = read(include_str!("../upstream/contracts.cases"));
    let mut unlisted = Vec::new();
    let mut listed: BTreeMap<String, usize> = BTreeMap::new();
    for case in &recorded.cases {
        let Some(name) = &case.graph else {
            continue;
        };
        let Some(modules) = recorded.graphs.get(name) else {
            continue;
        };
        let snapshot = built(modules);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let (differs, causes) = round_trip(&graph, &ini(case, modules), &case.name);
        unlisted.extend(differs);
        for (cause, count) in causes {
            *listed.entry(cause).or_default() += count;
        }
    }

    assert!(
        unlisted.is_empty(),
        "{}\nlisted: {listed:?}",
        unlisted.join("\n")
    );
    let same = listed.get("same").copied().unwrap_or_default();
    assert!(same > 100, "{same} contracts the same; listed: {listed:?}");
}

/// Each contract of four projects' contract files, migrated and frozen back, reads as it did but for what the migration lists.
///
/// Scenario: the contract files of kopf, kedro, usethis and wemake, each run of their cases, migrated on the graph that import-linter built of the project, the migration read back as a check reads it, frozen on the same graph, and both files read in their normal form.
///
/// Expected behavior:
/// - the session and each contract that the migration lists nothing of read the same, field by field, under the same id but where it became a unit, and the frozen contract is written from the rules that the contract became;
/// - what differs else is of a contract that the migration lists, by the migration's cause, or `include_external_packages` where the one contract that names an external package is not migrated;
/// - kopf's custom contract, which is not migrated, is not frozen, and more than ninety contracts read the same.
#[test]
fn each_contract_of_the_corpus_freezes_back_to_itself() {
    let files = [
        include_str!("../corpus/kopf.cases"),
        include_str!("../corpus/kedro.cases"),
        include_str!("../corpus/usethis.cases"),
        include_str!("../corpus/wemake.cases"),
    ];
    let mut unlisted = Vec::new();
    let mut listed: BTreeMap<String, usize> = BTreeMap::new();
    for text in files {
        let (modules, runs) = super::corpus::read(text);
        let snapshot = built(&modules);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for run in runs {
            let (differs, causes) = round_trip(&graph, &run.file, &run.label);
            unlisted.extend(differs);
            for (cause, count) in causes {
                *listed.entry(cause).or_default() += count;
            }
        }
    }

    assert!(
        unlisted.is_empty(),
        "{}\nlisted: {listed:?}",
        unlisted.join("\n")
    );
    let same = listed.get("same").copied().unwrap_or_default();
    assert!(same > 90, "{same} contracts the same; listed: {listed:?}");
}
