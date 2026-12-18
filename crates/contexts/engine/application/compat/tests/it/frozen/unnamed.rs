// SPDX-License-Identifier: MIT OR Apache-2.0
//! Files that import-linter reads and no import statement names, since a part of their module is no identifier, as of a migration of Django's, or a keyword; and the folders with no file that its wildcards match: each in a set of a rule frozen, and judged by compat on the modules that it reads of the tree (7.2 and 7.3 of `docs/spec/migrate.md`).

use declarations::Value;
use graph::{Graph, Head};

use super::declared::{document, forbid_of, listed, text, tree};
use super::judged::{aside, frozen, held, read_from_the_top};

/// The files of `app`, of a module and two packages, one of which holds a migration and a module named by a keyword, which the graph names by no module; and of `space`, two folders with no file of their own, one in the other.
const FILES: [(&str, &str); 11] = [
    ("app/__init__.py", "app"),
    ("app/m.py", "app.m"),
    ("app/legacy/__init__.py", "app.legacy"),
    ("app/legacy/old.py", "app.legacy.old"),
    ("app/migrations/__init__.py", "app.migrations"),
    ("app/migrations/0001_initial.py", ""),
    ("app/migrations/class.py", ""),
    ("app/migrations/run.py", "app.migrations.run"),
    ("space/m.py", "space.m"),
    ("space/old/x.py", "space.old.x"),
    ("space/old/y.py", "space.old.y"),
];

/// Asserts that the one contract of the forbid `it` from `from` to `to`, direct where `direct` says so, with an exception between the ends of `excepted` where it gives them, has the verdict `verdict` on the tree of `imports`, and that the freezing lists nothing.
fn assert_judged(
    imports: &[(&str, &str)],
    (from, to): (&str, &str),
    (direct, excepted): (Option<Value>, Option<(&str, &str)>),
    verdict: &str,
) {
    let snapshot = tree(&FILES, imports);
    let graph = Graph::<Head>::of(&snapshot);
    let mut settings = held();
    settings.retain(|(key, _)| *key != "universe");
    settings.push(("universe", text("//app union //space")));
    settings.extend(direct.map(|direct| ("direct", direct)));
    let mut tables = vec![forbid_of("it", 1, (from, to), &settings)];
    let why = [("why", text("By design."))];
    tables.extend(excepted.map(|ends| aside(("exceptions", 2), "it", ends, &why)));
    let frozen = frozen(&graph, &document(&tables, &[]));

    assert_eq!(
        read_from_the_top(&graph, &frozen.text),
        [("it".to_owned(), verdict.to_owned())],
        "{from} to {to} on {imports:?}: {}",
        frozen.text
    );
    assert_eq!(listed(&frozen), [], "{from} to {to} on {imports:?}");
}

/// A forbid over a folder of migrations is frozen to a contract that judges each of its files, whatever their names, and an exception over one to ignored imports that mask theirs.
///
/// Scenario: where `0001_initial.py`, or `class.py`, of `app/migrations` imports `legacy.old`: from `migrations` to the rest of `app` and from the rest to `legacy`, each reaching and direct, and the first with an exception from `migrations` to `legacy`; and from `migrations` to `legacy`'s own file, direct, where the same file imports that one, and where it imports `legacy.old`.
///
/// Expected behavior:
/// - the first two are broken, and kept with the exception;
/// - the last is broken by the import of `legacy`'s own file alone;
/// - none is listed.
#[test]
fn a_file_that_no_statement_names_is_judged_in_the_sets_that_hold_it() {
    let rest = ("//app/migrations", "//app except //app/migrations");
    let legacy = ("//app except //app/legacy", "//app/legacy");
    let own = ("//app/migrations", "//app/legacy/__init__.py");
    let direct = || Some(Value::Boolean(true));
    for file in ["app/migrations/0001_initial.py", "app/migrations/class.py"] {
        let old = [(file, "app/legacy/old.py")];
        for sets in [rest, legacy] {
            assert_judged(&old, sets, (None, None), "broken");
            assert_judged(&old, sets, (direct(), None), "broken");
        }
        let masked = Some(("//app/migrations", "//app/legacy"));
        assert_judged(&old, rest, (None, masked), "kept");
        assert_judged(
            &[(file, "app/legacy/__init__.py")],
            own,
            (direct(), None),
            "broken",
        );
        assert_judged(&old, own, (direct(), None), "kept");
    }
}

/// A forbid from a glob that import-linter's wildcard would read as a folder with no file too, which holds what the forbid keeps the glob's files from, judges each pair of its files.
///
/// Scenario: from `//space/*` to `//space/old/x.py`, direct, on the folders `space` and `space/old`, neither with an `__init__.py`, where `old.y` imports `old.x`.
///
/// Expected behavior:
/// - the contract is broken, and nothing is listed.
#[test]
fn a_glob_over_a_folder_with_no_file_is_judged_on_each_pair_of_its_files() {
    let imports = [("space/old/y.py", "space/old/x.py")];
    let sets = ("//space/*", "//space/old/x.py");

    assert_judged(&imports, sets, (Some(Value::Boolean(true)), None), "broken");
}
