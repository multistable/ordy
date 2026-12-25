// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each contract of import-linter's own tests and of four projects' contract files, migrated to native declarations, read back as a check reads them and judged on the same graph, keeps the verdict that the compatible reading gives it, or differs by a cause that the migration states.

use graph::{Builder, Certainty, Graph, Head, InTurn, Kind, Loads, Snapshot};
use ordy_compat::{
    Given, Migration, State, Verdict, check, check_modules, folded, migrate, migrate_modules,
    options,
};

use super::cases::{built, ini, read};

mod containers;
mod folds;
mod forms;
mod grown;
mod layered;
mod listed;
mod nested;
mod outside;
mod placed;
mod rows;
mod standing;
mod unseen;

/// A file of a tree: its path, and its module where it has one.
type File = (&'static str, Option<&'static str>);

/// An import of a tree: the importing file, the imported file or
/// external package, and when it loads.
type Import = (&'static str, &'static str, Loads);

/// Returns the graph of `files` and `imports`, each import into a path that
/// is no file an import of that external package; a file whose name opens
/// with `test_` a test.
#[expect(
    clippy::unwrap_used,
    reason = "a tree that a test draws and that does not build fails the test, as an assertion does"
)]
pub(super) fn tree(files: &[(&str, Option<&str>)], imports: &[(&str, &str, Loads)]) -> Snapshot {
    let mut builder = Builder::default();
    for (path, module) in files {
        let test = path
            .rsplit('/')
            .next()
            .is_some_and(|name| name.starts_with("test_"));
        builder.file(path, if test { Kind::Test } else { Kind::Source });
        if let Some(module) = module {
            builder.module(path, module);
            let mut below = *module;
            while let Some((package, _)) = below.rsplit_once('.') {
                builder.package(package);
                below = package;
            }
        }
    }
    for (from, to, loads) in imports {
        if files.iter().any(|(path, _)| path == to) {
            builder.edge(
                from,
                to,
                Certainty::Certain,
                *loads,
                "import statement",
                None,
            );
        } else {
            builder.external(from, to, *loads, None);
        }
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// What a contract file gives on a tree: each contract's verdict in the
/// compatible reading, broken or not and none where it is not judged; the
/// same folded from its native rules; and the migration.
type Judged = (Vec<Option<bool>>, Vec<Option<bool>>, Migration);

/// Returns what `file` gives on the tree of `snapshot`, whose roots stand
/// in `folders`.
#[expect(
    clippy::unwrap_used,
    reason = "a contract file that a test writes and that does not read fails the test, as an assertion does"
)]
fn judged(snapshot: &Snapshot, folders: &[&str], file: &str) -> Judged {
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
    let given = Given::Ini(file.to_owned());
    let read = options(&given).unwrap().unwrap();
    let report = check(&graph, &folders, &read, &InTurn).unwrap();
    let compat = report
        .contracts
        .iter()
        .map(|checked| match checked.verdict {
            Verdict::Kept => Some(false),
            Verdict::Broken => Some(true),
            Verdict::NotJudged(_) => None,
        })
        .collect();
    let migration = migrate(&graph, &folders, &given).unwrap();
    let native = folded(&graph, &migration).unwrap();
    let native = native.iter().map(|folded| folded.broken).collect();
    (compat, native, migration)
}

/// Returns the document of `file` in `migration` as its debugging text, for
/// what a test looks for in it; empty where it writes no such file.
fn written(migration: &Migration, file: &str) -> String {
    migration
        .files
        .iter()
        .find(|written| written.file == file)
        .map_or_else(String::new, |written| format!("{:?}", written.document))
}

/// Returns each contract of `file` whose native verdict on `graph`, folded
/// from the rules that it migrates to, differs from the compatible
/// reading's, as a line that names both; but one that compat keeps since it
/// judges no pair of it, which no rule says and which is not migrated.
#[expect(
    clippy::unwrap_used,
    reason = "a file that a case gives and that does not read fails the test, as an assertion does"
)]
fn differing(graph: &Graph<'_, Head>, file: &str, label: &str) -> (Vec<String>, usize) {
    let given = Given::Ini(file.to_owned());
    let read = options(&given).unwrap().unwrap();
    let Ok(report) = check_modules(graph, &read, &InTurn) else {
        return (Vec::new(), 0);
    };
    let migration = migrate_modules(graph, &given).unwrap();
    let folded = folded(graph, &migration).unwrap();
    let mut differing = Vec::new();
    let mut broken = 0;
    assert_eq!(folded.len(), report.contracts.len(), "{label}");
    for (checked, native) in report.contracts.iter().zip(&folded) {
        broken += usize::from(native.broken == Some(true));
        let compat = match checked.verdict {
            Verdict::Kept => Some(false),
            Verdict::Broken => Some(true),
            Verdict::NotJudged(_) => None,
        };
        let unsaid = migration.contracts.iter().any(|contract| {
            let why = match &contract.state {
                State::Migrated => None,
                State::NotMigrated(why) => Some(why),
            };
            contract.id == checked.id && why.is_some_and(|why| why.starts_with("No rule says it"))
        });
        if compat != native.broken && !(unsaid && compat == Some(false)) {
            differing.push(format!(
                "{label} {}: compat {compat:?}, native {:?}",
                checked.id, native.broken
            ));
        }
    }
    (differing, broken)
}

/// Each contract of import-linter's own tests keeps its verdict once migrated.
///
/// Scenario: each case recorded from import-linter 2.15's tests, its contract file and its graph, checked in the compatible reading and migrated, the migration read back and judged on the same graph.
///
/// Expected behavior:
/// - each contract that the reading judges is broken natively where it breaks it, and kept where it keeps it, an ignored import of a route among them, which a debt's accepts take on by the ends of the breaches that it hides;
/// - each that it does not judge is not migrated, and nor is one that it keeps since it judges no pair of it, which no rule says;
/// - more than fifty contracts are broken, so that the verdicts are held both ways.
#[test]
fn each_contract_of_import_linter_s_tests_keeps_its_verdict_once_migrated() {
    let recorded = read(include_str!("../upstream/contracts.cases"));
    let mut differing_all = Vec::new();
    let mut broken = 0;
    for case in &recorded.cases {
        let Some(name) = &case.graph else {
            continue;
        };
        let Some(modules) = recorded.graphs.get(name) else {
            continue;
        };
        let snapshot = built(modules);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let (differs, breaks) = differing(&graph, &ini(case, modules), &case.name);
        differing_all.extend(differs);
        broken += breaks;
    }

    assert_eq!(differing_all, Vec::<String>::new());
    assert!(broken > 50, "{broken} contracts broken natively");
}

/// Each contract of four projects' contract files keeps its verdict once migrated.
///
/// Scenario: the contract files of kopf, kedro, usethis and wemake, each run of their cases, as written, without their ignored imports and turned around, checked in the compatible reading on the graph that import-linter built of the project, and migrated, the migration read back and judged on the same graph.
///
/// Expected behavior:
/// - each contract that the reading judges is broken natively where it breaks it, and kept where it keeps it;
/// - each that it does not judge, kopf's custom contract among them, is not migrated, and nor is one that it keeps since it judges no pair of it, which no rule says;
/// - more than ten are broken, so that the verdicts are held both ways.
#[test]
fn each_contract_of_the_corpus_keeps_its_verdict_once_migrated() {
    let files = [
        include_str!("../corpus/kopf.cases"),
        include_str!("../corpus/kedro.cases"),
        include_str!("../corpus/usethis.cases"),
        include_str!("../corpus/wemake.cases"),
    ];
    let mut differing_all = Vec::new();
    let mut broken = 0;
    for text in files {
        let (modules, runs) = super::corpus::read(text);
        let snapshot = built(&modules);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for run in runs {
            let (differs, breaks) = differing(&graph, &run.file, &run.label);
            differing_all.extend(differs);
            broken += breaks;
        }
    }

    assert_eq!(differing_all, Vec::<String>::new());
    assert!(broken > 10, "{broken} contracts broken natively");
}
