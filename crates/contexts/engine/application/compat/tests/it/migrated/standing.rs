// SPDX-License-Identifier: MIT OR Apache-2.0
//! An external package that the tree itself holds, outside the root packages: import-linter reads it by its name, and a rule sees an import of its files at their path, so a migration names it by that path, by the tree's files and not by the imports that stand today, and each contract is judged in both readings before an import of it is added and after.

use graph::Loads::AtImport;
use graph::{Graph, Head, Snapshot};
use ordy_compat::{Cause, State, folded};

use super::grown::grown;
use super::{File, Import, judged, tree, written};

/// The root package of each tree here.
const PKG: [File; 3] = [
    ("pkg/__init__.py", Some("pkg")),
    ("pkg/a.py", Some("pkg.a")),
    ("pkg/b.py", Some("pkg.b")),
];

/// Returns the tree of [`PKG`] and `more`, with `imports`.
fn beside(more: &[File], imports: &[Import]) -> Snapshot {
    let files: Vec<File> = PKG.iter().chain(more).copied().collect();
    tree(&files, imports)
}

/// Returns a contract file of the root package `pkg` whose one contract, `one`, says `body`.
fn file(body: &str) -> String {
    format!(
        "[importlinter]\nroot_package = pkg\ninclude_external_packages = True\n\n[importlinter:contract:one]\nname = One\n{body}"
    )
}

/// Returns the contract file that forbids `forbidden` to `source`.
fn forbids(source: &str, forbidden: &[&str]) -> String {
    let forbidden: Vec<String> = forbidden
        .iter()
        .map(|name| format!("    {name}\n"))
        .collect();
    file(&format!(
        "type = forbidden\nsource_modules = {source}\nforbidden_modules =\n{}",
        forbidden.concat()
    ))
}

/// Returns a contract of each type that can keep `pkg.a` from `tests`.
fn each_type() -> [String; 5] {
    [
        forbids("pkg.a", &["tests"]),
        forbids("pkg.a", &["tests"]) + "allow_indirect_imports = True\n",
        file("type = layers\nlayers =\n    tests\n    pkg.a\n"),
        file("type = independence\nmodules =\n    pkg.a\n    tests\n"),
        file("type = protected\nprotected_modules = tests\nallowed_importers = pkg.b\n"),
    ]
}

/// Each way in which a tree holds `tests`: the file that stands for it, and
/// what more the tree holds of it.
const HELD: [(&str, &[File]); 3] = [
    (
        "tests/helpers.py",
        &[
            ("tests/__init__.py", Some("tests")),
            ("tests/helpers.py", Some("tests.helpers")),
        ],
    ),
    (
        "tests/helpers.py",
        &[("tests/helpers.py", Some("tests.helpers"))],
    ),
    ("tests.py", &[("tests.py", Some("tests"))]),
];

/// A contract that keeps the root package from a folder or a module of the tree outside it becomes a rule that an import of that folder breaks, whether the import stands at the migration or is added later.
///
/// Scenario: `tests` a package with an `__init__.py`, a folder without one, and a module, and a contract of each of the five kinds that can name it, `forbidden` with indirect imports allowed among them; `pkg.b` imports it, which each allows, since import-linter judges no contract but a `forbidden` one on an external package that nothing imports; each migrated on the tree where `pkg.a` imports it too, and on the one where it does not, to which that import is then added.
///
/// Expected behavior:
/// - each contract is broken where the import stands, and its rule is;
/// - each is kept where it does not, and its rule is, and both are broken once it is added.
#[test]
fn an_import_of_a_folder_of_the_tree_breaks_the_rule_of_each_contract_that_forbids_it() {
    let mut answers = Vec::new();
    for (imported, more) in HELD {
        let allowed: Import = ("pkg/b.py", imported, AtImport);
        let forbidden: Import = ("pkg/a.py", imported, AtImport);
        let without = beside(more, &[allowed]);
        let with = beside(more, &[allowed, forbidden]);
        for given in each_type() {
            answers.push((
                grown(&with, &with, &["."], &given),
                grown(&without, &without, &["."], &given),
                grown(&without, &with, &["."], &given),
            ));
        }
    }

    let both = |broken: bool| (vec![Some(broken)], vec![Some(broken)]);
    assert_eq!(answers, vec![(both(true), both(false), both(true)); 15]);
}

/// A contract that forbids a folder of the tree and an external package is one rule, in the file and under the id that it had, which names the folder by its path, joins it to its universe, and avoids it.
///
/// Scenario: `pkg` forbidden `tests`, a package of the tree, and `httpx`; `pkg.a` imports `tests.helpers`, which imports `httpx`; then the same with indirect imports allowed; and then `pkg` forbidden `httpx` alone.
///
/// Expected behavior:
/// - the first contract is one rule, `pkg/one`, of `pkg/ordy.toml`, whose second set is the path of `tests` and `ext:httpx`, whose universe is the two folders and whose set to avoid is `tests`, and it is broken as the contract is;
/// - the second is broken as its contract is, and its rule, which follows no route, avoids nothing;
/// - the third is kept, as its contract is, since import-linter follows no route through an external package, and its rule names no folder but `pkg`.
#[test]
fn a_folder_of_the_tree_and_an_external_package_are_forbidden_by_one_rule() {
    let more: [File; 2] = [
        ("tests/__init__.py", Some("tests")),
        ("tests/helpers.py", Some("tests.helpers")),
    ];
    let imports: [Import; 2] = [
        ("pkg/a.py", "tests/helpers.py", AtImport),
        ("tests/helpers.py", "httpx", AtImport),
    ];
    let snapshot = beside(&more, &imports);

    let (compat, native, migration) =
        judged(&snapshot, &["."], &forbids("pkg", &["tests", "httpx"]));
    let direct = forbids("pkg", &["tests", "httpx"]) + "allow_indirect_imports = True\n";
    let direct = judged(&snapshot, &["."], &direct);
    let alone = judged(&snapshot, &["."], &forbids("pkg", &["httpx"]));

    assert_eq!((compat, native), (vec![Some(true)], vec![Some(true)]));
    let rules: Vec<&String> = migration
        .contracts
        .iter()
        .flat_map(|it| &it.rules)
        .collect();
    assert_eq!(rules, ["pkg/one"]);
    let local = written(&migration, "pkg/ordy.toml");
    for said in [
        "key: \"to\", line: 4, value: List([(0, Text(\"//tests\")), (0, Text(\"ext:httpx\"))])",
        "key: \"avoiding\", line: 5, value: Text(\"//tests\")",
        "key: \"universe\", line: 8, value: Text(\"\\\"//pkg\\\" union \\\"//tests\\\"\")",
    ] {
        assert!(local.contains(said), "{said}\n{local}");
    }
    assert_eq!((direct.0, direct.1), (vec![Some(true)], vec![Some(true)]));
    let local = written(&direct.2, "pkg/ordy.toml");
    assert!(
        local.contains("key: \"direct\"") && !local.contains("avoiding"),
        "{local}"
    );
    assert_eq!((alone.0, alone.1), (vec![Some(false)], vec![Some(false)]));
    let local = written(&alone.2, "pkg/ordy.toml");
    assert!(!local.contains("tests"), "{local}");
}

/// A folder with no `__init__.py` is forbidden by its path and by its name both, since what it does not hold is looked for past it, and a package with one by its path alone.
///
/// Scenario: `google` forbidden to `pkg`, on a tree whose folder `google` holds `local.py`, with no `__init__.py` and with one; then `pkg.a` imports `google.local`, and, where there is none, `google.cloud`, which an installed package gives.
///
/// Expected behavior:
/// - each contract is kept before and broken after, and so is its rule;
/// - `ext:google` stands in the first rule and not in the second.
#[test]
fn a_folder_with_no_init_is_forbidden_by_its_path_and_by_its_name() {
    let local: File = ("google/local.py", Some("google.local"));
    let own: File = ("google/__init__.py", Some("google"));
    let given = forbids("pkg", &["google"]);
    let inside: [Import; 1] = [("pkg/a.py", "google/local.py", AtImport)];
    let past: [Import; 1] = [("pkg/a.py", "google.cloud", AtImport)];
    let open = beside(&[local], &[]);
    let closed = beside(&[local, own], &[]);

    let answers = [
        grown(&open, &open, &["."], &given),
        grown(&open, &beside(&[local], &inside), &["."], &given),
        grown(&open, &beside(&[local], &past), &["."], &given),
        grown(&closed, &closed, &["."], &given),
        grown(&closed, &beside(&[local, own], &inside), &["."], &given),
    ];

    let both = |broken: bool| (vec![Some(broken)], vec![Some(broken)]);
    assert_eq!(
        answers,
        [both(false), both(true), both(true), both(false), both(true)]
    );
    let named = |snapshot: &Snapshot| {
        let migration = judged(snapshot, &["."], &given).2;
        written(&migration, "pkg/ordy.toml").contains("ext:google")
    };
    assert_eq!((named(&open), named(&closed)), (true, false));
}

/// What of a folder goes by another name is no part of the package that the folder's name names, and its rule leaves it out.
///
/// Scenario: `tools` forbidden to `pkg`, where `tools/gen` is on Python's path itself and holds the module `g` and the package `tools/gen/deep`; and `tools/a.py` is `tools.a`. `pkg.a` imports `g`, then `deep.x`, then `tools.a`, each added to the tree migrated.
///
/// Expected behavior:
/// - an import of `g` or of `deep.x` keeps the contract and its rule;
/// - one of `tools.a` breaks both.
#[test]
fn a_folder_on_the_path_inside_a_forbidden_folder_is_left_out_of_its_rule() {
    let more: [File; 4] = [
        ("tools/a.py", Some("tools.a")),
        ("tools/gen/deep/__init__.py", Some("deep")),
        ("tools/gen/deep/x.py", Some("deep.x")),
        ("tools/gen/g.py", Some("g")),
    ];
    let before = beside(&more, &[]);
    let after = |imported: &'static str| {
        let imports: [Import; 1] = [("pkg/a.py", imported, AtImport)];
        let folders = [".", "tools/gen"];
        grown(
            &before,
            &beside(&more, &imports),
            &folders,
            &forbids("pkg", &["tools"]),
        )
    };

    let answers = [
        after("tools/gen/g.py"),
        after("tools/gen/deep/x.py"),
        after("tools/a.py"),
    ];

    let both = |broken: bool| (vec![Some(broken)], vec![Some(broken)]);
    assert_eq!(answers, [both(false), both(false), both(true)]);
}

/// A contract that forbids a package which stands inside a root package's folder, under a name of its own, is not migrated, and its why names the path.
///
/// Scenario: `pkg/vendor` is on Python's path itself and holds the package `yaml`; `pkg` is forbidden `yaml`, and `httpx`, with an import of `yaml` and without.
///
/// Expected behavior:
/// - the contract is broken where `pkg.a` imports `yaml` and kept where nothing does;
/// - it is not migrated either way, and is listed so, with the path of `yaml` in its why;
/// - the contract that forbids `httpx` alone is migrated.
#[test]
fn a_contract_on_a_package_inside_a_root_package_s_folder_is_not_migrated() {
    let more: [File; 1] = [("pkg/vendor/yaml/__init__.py", Some("yaml"))];
    let imports: [Import; 1] = [("pkg/a.py", "pkg/vendor/yaml/__init__.py", AtImport)];
    let folders = [".", "pkg/vendor"];
    let why = "No rule says it: it forbids an external package that is `pkg/vendor/yaml` on this tree, where a root package's own files stand too, and a rule tells the two apart by no path.";

    for (imports, broken) in [(&imports[..], true), (&[], false)] {
        let snapshot = beside(&more, imports);
        let (compat, native, migration) =
            judged(&snapshot, &folders, &forbids("pkg", &["yaml", "httpx"]));

        assert_eq!((compat, native), (vec![Some(broken)], vec![None]));
        let states = migration.contracts.iter().map(|contract| &contract.state);
        assert!(states.eq([&State::NotMigrated(why.to_owned())]));
        let causes: Vec<Cause> = migration.left.iter().map(|left| left.cause).collect();
        assert_eq!(causes, [Cause::NotMigrated]);
        let (compat, native, _) = judged(&snapshot, &folders, &forbids("pkg", &["httpx"]));
        assert_eq!((compat, native), (vec![Some(false)], vec![Some(false)]));
    }
}

/// An ignored import of a folder of the tree is an exception, or a debt's accepts, that names the folder's files by their paths.
///
/// Scenario: `tests` forbidden to `pkg`, and `pkg.a -> tests` ignored, with no label and as a debt; `pkg.a` imports `tests.helpers`; then `pkg.b` imports it too.
///
/// Expected behavior:
/// - both contracts and both rules are kept where `pkg.a` alone imports it, and broken where `pkg.b` does too;
/// - the first gives one exception and the second one accept, and nothing is dropped.
#[test]
fn an_ignored_import_of_a_folder_of_the_tree_is_set_aside() {
    let more = HELD[0].1;
    let first: Import = ("pkg/a.py", "tests/helpers.py", AtImport);
    let second: Import = ("pkg/b.py", "tests/helpers.py", AtImport);
    let (one, two) = (beside(more, &[first]), beside(more, &[first, second]));

    for (label, wanted) in [("", (1, 0, 0)), ("    # debt: later\n", (0, 1, 0))] {
        let given = format!(
            "{}ignore_imports =\n{label}    pkg.a -> tests\n",
            forbids("pkg", &["tests"])
        );
        let kept = judged(&one, &["."], &given);

        assert_eq!((kept.0, kept.1), (vec![Some(false)], vec![Some(false)]));
        let ignores = kept.2.ignores;
        assert_eq!(
            (ignores.exceptions, ignores.accepts, ignores.dropped),
            wanted
        );
        assert_eq!(
            grown(&one, &two, &["."], &given),
            (vec![Some(true)], vec![Some(true)])
        );
    }
}

/// A debt's accept names the folder of the tree that its ignored import names, one for all that it hides there, but where another breach of the same file into the folder stands, which that accept would hide too.
///
/// Scenario: `tests` forbidden to `pkg.a`, and `pkg.a -> tests` ignored as a debt, where `tests` has an `__init__.py` and where it has none; `pkg.a` imports two files of it, and, where it has none, a name that an installed package gives; and then imports one of them alone, and `pkg.b`, which imports the other.
///
/// Expected behavior:
/// - of the first, one accept, to the folder, with `ext:tests` beside it where it has no `__init__.py`, and both the contract and the rule are kept;
/// - of the second, one accept, to the file that `pkg.a` imports, and both are broken.
#[test]
fn a_debt_s_accept_names_the_folder_where_it_hides_every_import_of_it() {
    let given = format!(
        "{}ignore_imports =\n    # debt: later\n    pkg.a -> tests\n",
        forbids("pkg.a", &["tests"])
    );
    let imports: [Import; 3] = [
        ("pkg/a.py", "tests/helpers.py", AtImport),
        ("pkg/a.py", "tests/other.py", AtImport),
        ("pkg/a.py", "tests.installed", AtImport),
    ];
    let around: [Import; 3] = [
        imports[0],
        ("pkg/a.py", "pkg/b.py", AtImport),
        ("pkg/b.py", "tests/other.py", AtImport),
    ];
    let folder = [
        "Text(\"//tests\")",
        "List([(0, Text(\"//tests\")), (0, Text(\"ext:tests\"))])",
    ];
    for (((_, more), folder), named) in HELD.into_iter().zip(folder).zip([2, 3]) {
        let mut more = more.to_vec();
        more.push(("tests/other.py", Some("tests.other")));
        for (imports, broken, to) in [
            (&imports[..named], false, folder),
            (&around[..], true, "Text(\"//tests/helpers.py\")"),
        ] {
            let (compat, native, migration) = judged(&beside(&more, imports), &["."], &given);

            assert_eq!((compat, native), (vec![Some(broken)], vec![Some(broken)]));
            assert_eq!(migration.ignores.accepts, 1, "{to}");
            let local = written(&migration, "pkg/ordy.toml") + &written(&migration, "ordy.toml");
            let accept = local.split("key: \"accept\"").nth(1).unwrap_or_default();
            assert!(accept.contains(&format!("value: {to}")), "{to}: {local}");
        }
    }
}

/// A debt's accept of a folder names nothing of a subfolder whose files go by another name, which another accept names.
///
/// Scenario: `tests`, whose subfolder `unit` is on Python's path itself, so that `tests/unit/checks.py` is `unit.checks`; both names forbidden to `pkg.a`, which imports a file of each, and both imports ignored as debts.
///
/// Expected behavior:
/// - the contract and the rule are kept, by two accepts, of which one is to `//tests/unit`.
#[test]
fn a_debt_s_accept_names_no_subfolder_that_goes_by_another_name() {
    let more: [File; 2] = [
        ("tests/helpers.py", Some("tests.helpers")),
        ("tests/unit/checks.py", Some("unit.checks")),
    ];
    let imports: [Import; 2] = [
        ("pkg/a.py", "tests/helpers.py", AtImport),
        ("pkg/a.py", "tests/unit/checks.py", AtImport),
    ];
    let given = format!(
        "{}ignore_imports =\n    # debt: later\n    pkg.a -> tests\n    # debt: later\n    pkg.a -> unit\n",
        forbids("pkg.a", &["tests", "unit"])
    );

    let (compat, native, migration) = judged(&beside(&more, &imports), &["."], &given);

    assert_eq!((compat, native), (vec![Some(false)], vec![Some(false)]));
    assert_eq!(migration.ignores.accepts, 2);
    let local = written(&migration, "pkg/ordy.toml") + &written(&migration, "ordy.toml");
    let accepts = local.split("key: \"accept\"").nth(1).unwrap_or_default();
    let to = "(0, Text(\"//tests/unit\")), (0, Text(\"ext:unit\"))";
    assert!(accepts.contains(to), "{local}");
}

/// A file that import-linter's walk does not read and that imports a forbidden folder of the tree is left out of the rule, as one that imports an external package is.
///
/// Scenario: `pkg/scripts`, a folder with no `__init__.py`, holds a file that imports `tests.helpers`; `tests` is forbidden to `pkg`; then `pkg.a` imports it too.
///
/// Expected behavior:
/// - the contract and the rule are kept, and `pkg/scripts` is listed `left_out`;
/// - both are broken where `pkg.a` imports it, under the rules migrated before.
#[test]
fn a_folder_that_the_walk_does_not_read_is_left_out_of_a_universe_that_joins_another() {
    let mut more = HELD[0].1.to_vec();
    more.push(("pkg/scripts/run.py", None));
    let unread: Import = ("pkg/scripts/run.py", "tests/helpers.py", AtImport);
    let read: Import = ("pkg/a.py", "tests/helpers.py", AtImport);
    let (one, two) = (beside(&more, &[unread]), beside(&more, &[unread, read]));
    let given = forbids("pkg", &["tests"]);

    let (compat, native, migration) = judged(&one, &["."], &given);

    assert_eq!((compat, native), (vec![Some(false)], vec![Some(false)]));
    let left: Vec<(Cause, &str)> = migration
        .left
        .iter()
        .map(|left| (left.cause, left.what.as_str()))
        .collect();
    assert_eq!(left, [(Cause::LeftOut, "pkg/scripts")]);
    let after = folded(&Graph::<Head>::of(&two), &migration);
    let broken = after.map(|each| each.iter().map(|one| one.broken).collect::<Vec<_>>());
    assert_eq!(broken, Ok(vec![Some(true)]));
}

/// A folder that the walk does not read stays in a rule whose breach the walk finds by another route, since judging it finds no breach that the contract does not have.
///
/// Scenario: `tests` forbidden to `pkg.a`, which imports `pkg/scripts/run.py`, of a folder with no `__init__.py`, which imports `tests.helpers`; and `pkg.b`, which imports `pkg.c`, which imports it too, a longer route.
///
/// Expected behavior:
/// - the contract and the rule are broken, and nothing is listed.
#[test]
fn a_folder_that_the_walk_does_not_read_stays_where_a_route_that_it_reads_breaks_the_contract() {
    let mut more = HELD[0].1.to_vec();
    more.extend([("pkg/scripts/run.py", None), ("pkg/c.py", Some("pkg.c"))]);
    let snapshot = beside(
        &more,
        &[
            ("pkg/a.py", "pkg/scripts/run.py", AtImport),
            ("pkg/scripts/run.py", "tests/helpers.py", AtImport),
            ("pkg/a.py", "pkg/b.py", AtImport),
            ("pkg/b.py", "pkg/c.py", AtImport),
            ("pkg/c.py", "tests/helpers.py", AtImport),
        ],
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &forbids("pkg.a", &["tests"]));

    assert_eq!((compat, native), (vec![Some(true)], vec![Some(true)]));
    assert_eq!(migration.left, []);
}
