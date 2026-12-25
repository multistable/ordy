// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each contract file of import-linter's own tests and of four projects, migrated to native declarations and frozen back to a flat file, reads in its normal form as it did, but for what the migration lists and the ten differences of 8.2 of `docs/spec/migrate.md`; declarations written by hand, frozen (`declared.rs`); the smallest inputs of each shape, each frozen file judged as its rules are (`judged.rs`); its root packages (`rooted.rs`); what a set or a universe leaves out (`less.rs`); contracts of levels that name external packages (`outside.rs`); what import-linter skips of a forbid's pairs, or reads beyond a unit's files (`overlapping.rs`); the files that it reads and no import statement names (`unnamed.rs`); what a file may name so that it is read whole (`whole.rs`); and the accepts of a contract that keeps siblings acyclic (`cycles.rs`).

use std::collections::{BTreeMap, BTreeSet};

use declarations::{Declarations, read as read_top, read_local};
use graph::{Graph, Head};
use ordy_compat::{
    Cause, Flat, Given, Migration, Normal, Normalized, State, freeze, migrate_modules, normalized,
};

use super::cases::{built, ini, read};

mod cycles;
mod declared;
mod judged;
mod less;
mod outside;
mod overlapping;
mod rooted;
mod standing;
mod unnamed;
mod whole;

/// The top's configuration, as a migration writes it.
const ROOT: &str = "ordy.toml";

/// Returns the declarations of `migration`'s files, read as a check reads
/// them.
#[expect(
    clippy::unwrap_used,
    reason = "a migration whose files do not read back fails the test, as an assertion does"
)]
pub(super) fn declared(migration: &Migration) -> Declarations {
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
/// key, with a line that names it with both values.
fn differing(normal: &Normal, other: &Normal) -> Vec<(String, String)> {
    let keys: BTreeSet<&String> = normal.fields.keys().chain(other.fields.keys()).collect();
    let mut differing = Vec::new();
    if normal.kind != other.kind {
        let line = format!("type {} / {}", normal.kind, other.kind);
        differing.push(("type".to_owned(), line));
    }
    for key in keys {
        let (one, two) = (normal.fields.get(key), other.fields.get(key));
        if one != two {
            differing.push((key.clone(), format!("{key} {one:?} / {two:?}")));
        }
    }
    differing
}

/// The fields that name modules, which a pattern or a module that the
/// migration lists is written in.
const NAMED: [&str; 10] = [
    "source_modules",
    "forbidden_modules",
    "protected_modules",
    "allowed_importers",
    "modules",
    "containers",
    "layers",
    "exhaustive_ignores",
    "ignore_imports",
    "as_packages",
];

/// The difference of 8.2 of `docs/spec/migrate.md` of a `forbidden`
/// contract of a pair of which one module holds the other, which is
/// written with its modules alone.
const NESTED: &str = "a pair of which one module holds the other";

/// The fields that such a contract is written otherwise in.
const NESTED_FIELDS: [&str; 3] = ["source_modules", "forbidden_modules", "as_packages"];

/// Returns whether `normal` is a `forbidden` contract read as packages that
/// gives a source module and a forbidden module of which one holds the
/// other.
fn nests(normal: &Normal) -> bool {
    let field = |key: &str| normal.fields.get(key).cloned().unwrap_or_default();
    let holds = |outer: &String, inner: &String| inner.starts_with(&format!("{outer}."));
    let (sources, targets) = (field("source_modules"), field("forbidden_modules"));
    normal.kind == "forbidden"
        && field("as_packages") != ["False"]
        && sources.iter().any(|source| {
            targets
                .iter()
                .any(|target| holds(source, target) || holds(target, source))
        })
}

/// Returns whether `cause`, which a migration lists of a contract, is the
/// cause of a difference of its field `key`: what it says is written
/// otherwise is there (8.2 of `docs/spec/migrate.md`).
fn explains(cause: Cause, key: &str) -> bool {
    match cause {
        Cause::NotMigrated => false,
        Cause::MasksNoBreach => key == "ignore_imports",
        Cause::MatchesNoImport => {
            matches!(key, "ignore_imports" | "unmatched_ignore_imports_alerting")
        }
        Cause::Expanded => NAMED.contains(&key) || key == "contract",
        Cause::OneKind | Cause::MatchesNoModule | Cause::LeftOut => NAMED.contains(&key),
        Cause::EmptyGeneration => matches!(key, "ancestors" | "depth" | "skip_descendants"),
        Cause::OptionalAbsent => matches!(key, "layers" | "exhaustive_ignores"),
        Cause::ForbidsNothing | Cause::UnseenModule => key == "forbidden_modules",
        Cause::TestsNotJudged => matches!(key, "containers" | "layers"),
    }
}

/// Returns why `held`, the root packages of a frozen file, differ from
/// `roots`, those of the file that it was migrated from, on `graph`: each
/// that it lacks a package of one file, which no folder holds, and each
/// that it adds a folder that a file of `roots` imports a file of, which a
/// unit's files reach; none where another differs.
fn rooted(graph: &Graph<'_, Head>, roots: &[String], held: &[String]) -> Option<Vec<&'static str>> {
    let files: BTreeSet<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    let under = |path: &str, root: &str| path.starts_with(&format!("{root}/"));
    let reached = |root: &String| {
        graph.files().any(|file| {
            graph
                .path(file)
                .is_some_and(|path| roots.iter().any(|from| under(path, from)))
                && graph
                    .edges_from(file)
                    .any(|edge| graph.path(edge.to).is_some_and(|to| under(to, root)))
        })
    };
    let mut causes = Vec::new();
    for root in roots.iter().filter(|root| !held.contains(root)) {
        if !files.contains(format!("{root}.py").as_str()) {
            return None;
        }
        causes.push("a root package of one file");
    }
    for root in held.iter().filter(|root| !roots.contains(root)) {
        if !reached(root) {
            return None;
        }
        causes.push("a package that a unit's files reach");
    }
    Some(causes)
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
            "root_packages" => {
                if let Some(causes) = rooted(graph, value, &held) {
                    for cause in causes {
                        *listed.entry(cause.to_owned()).or_default() += 1;
                    }
                } else {
                    unlisted.push(format!("{label} session {key}: {value:?} / {held:?}"));
                }
                continue;
            }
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
/// written from; each by its key, with a line; and whether they differ in
/// those marks alone.
fn compared(
    (normal, frozen): (&Normal, &Normal),
    flat: &Flat,
    rules: &BTreeSet<&String>,
) -> (Vec<(String, String)>, bool) {
    let marked = optional(normal, frozen);
    let mut differs = if marked {
        Vec::new()
    } else {
        differing(normal, frozen)
    };
    if normal.id != frozen.id && flat.units.is_empty() {
        let line = format!("id {} / {}", normal.id, frozen.id);
        differs.push(("id".to_owned(), line));
    }
    let written: BTreeSet<&String> = flat.rules.iter().collect();
    if written != *rules {
        let line = format!("rules {rules:?} / {written:?}");
        differs.push(("rules".to_owned(), line));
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
    let migrated = migration
        .contracts
        .iter()
        .any(|contract| matches!(contract.state, State::Migrated));
    if !migrated {
        let frozen = (!frozen.contracts.is_empty())
            .then(|| format!("{label}: frozen though none is migrated"));
        return (frozen.into_iter().collect(), BTreeMap::new());
    }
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
    let tallies = (&mut unlisted, &mut listed);
    session((graph, &migration), (&before, &after), label, tallies);
    for (at, contract) in migration.contracts.iter().enumerate() {
        let causes: BTreeSet<Cause> = migration
            .left
            .iter()
            .filter(|left| left.contract == contract.id)
            .map(|left| left.cause)
            .collect();
        let rules: BTreeSet<&String> = contract.rules.iter().collect();
        let written = written_in(&frozen.contracts, &rules, &contract.units);
        let nested = matches!(contract.state, State::Migrated) && nests(&before.contracts[at]);
        let whole = |line: String| vec![("contract".to_owned(), line)];
        let differs = match (&contract.state, written.as_slice()) {
            (State::NotMigrated(_), []) => Vec::new(),
            (State::NotMigrated(_), _) => whole("frozen though not migrated".to_owned()),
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
            (State::Migrated, _) => whole(format!("frozen to {} contracts", written.len())),
        };
        if differs.is_empty() {
            *listed.entry("same".to_owned()).or_default() +=
                usize::from(matches!(contract.state, State::Migrated));
            continue;
        }
        let mut unexplained = Vec::new();
        for (key, line) in differs {
            match causes.iter().find(|cause| explains(**cause, &key)) {
                Some(cause) => *listed.entry(format!("{cause:?}")).or_default() += 1,
                None if nested && NESTED_FIELDS.contains(&key.as_str()) => {
                    *listed.entry(NESTED.to_owned()).or_default() += 1;
                }
                None => unexplained.push(line),
            }
        }
        if !unexplained.is_empty() {
            unlisted.push(format!(
                "{label} {}: {}",
                contract.id,
                unexplained.join("; ")
            ));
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
/// - what differs else is of a contract that the migration lists, by the migration's cause, or one of 8.2's six, of which its cases hold five: a root package of one file, which the frozen `root_packages` lack; `include_external_packages`, set where an external package is named; an optional layer that the graph holds, written as no optional one; the id of a `layers` contract that became a unit, which the unit's name replaces; and a `forbidden` contract of a pair of which one module holds the other, written with its modules alone;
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
