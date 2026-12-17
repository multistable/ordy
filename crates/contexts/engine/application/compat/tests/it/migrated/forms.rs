// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each form in which a contract's pattern is written, held to compat as the tree grows: the contracts of one store migrated, and then a module, a package or a folder with no `__init__.py` added under their patterns, clean and then with an import that breaks them, each judged in both readings.

use graph::Loads;
use ordy_compat::Cause;

use super::grown::grown;
use super::{File, Import, tree};

/// The store: two packages, each of a web module, a core and a database, the
/// second with no web module yet, and a library.
const STORE: [File; 10] = [
    ("shop/__init__.py", Some("shop")),
    ("shop/a/__init__.py", Some("shop.a")),
    ("shop/a/web.py", Some("shop.a.web")),
    ("shop/a/core.py", Some("shop.a.core")),
    ("shop/a/db.py", Some("shop.a.db")),
    ("shop/b/__init__.py", Some("shop.b")),
    ("shop/b/core.py", Some("shop.b.core")),
    ("shop/b/db.py", Some("shop.b.db")),
    ("lib/__init__.py", Some("lib")),
    ("lib/y.py", Some("lib.y")),
];

/// The module that a tree grows by: the second package's web module.
const MODULE: [File; 1] = [("shop/b/web.py", Some("shop.b.web"))];

/// The package that a tree grows by.
const PACKAGE: [File; 4] = [
    ("shop/c/__init__.py", Some("shop.c")),
    ("shop/c/web.py", Some("shop.c.web")),
    ("shop/c/core.py", Some("shop.c.core")),
    ("shop/c/db.py", Some("shop.c.db")),
];

/// The folder that a tree grows by that holds no `__init__.py`, which
/// compat's walk does not enter.
const BARE: [File; 2] = [("shop/d/web.py", None), ("shop/d/db.py", None)];

/// The imports that a tree gains, each by its two ends.
type Pairs = &'static [(&'static str, &'static str)];

/// The imports by which a module and a package break a contract, each in a
/// tree that holds the one alone.
struct Breaking {
    /// Those of the tree that grows by [`MODULE`].
    module: Pairs,
    /// Those of the tree that grows by [`PACKAGE`].
    package: Pairs,
}

/// Each form: its contract, its type and its options, and what breaks it.
const FORMS: [(&str, Breaking); 10] = [
    (
        "type = forbidden\nsource_modules =\n    shop.*.web\nforbidden_modules =\n    shop.*.db\n",
        Breaking {
            module: &[("shop/b/web.py", "shop/a/db.py")],
            package: &[("shop/c/web.py", "shop/c/db.py")],
        },
    ),
    (
        "type = forbidden\nsource_modules =\n    shop.*.core\n    shop.*.web\nforbidden_modules =\n    shop.a\n",
        Breaking {
            module: &[("shop/b/web.py", "shop/a/core.py")],
            package: &[("shop/c/web.py", "shop/a/core.py")],
        },
    ),
    (
        "type = forbidden\nsource_modules =\n    shop.b\nforbidden_modules =\n    shop.*\n",
        Breaking {
            module: &[("shop/b/web.py", "shop/a/core.py")],
            package: &[("shop/b/core.py", "shop/c/core.py")],
        },
    ),
    (
        "type = forbidden\nsource_modules =\n    shop.*\n    shop.*.*\nforbidden_modules =\n    lib.y\nas_packages = False\n",
        Breaking {
            module: &[("shop/b/web.py", "lib/y.py")],
            package: &[("shop/c/__init__.py", "lib/y.py")],
        },
    ),
    (
        "type = forbidden\nsource_modules =\n    shop.**.web\nforbidden_modules =\n    mccabe\n",
        Breaking {
            module: &[("shop/b/web.py", "mccabe")],
            package: &[("shop/c/web.py", "mccabe")],
        },
    ),
    (
        "type = protected\nprotected_modules =\n    shop.*.db\nallowed_importers =\n    shop.*.core\n    shop.*.db\n",
        Breaking {
            module: &[("shop/b/web.py", "shop/b/db.py")],
            package: &[("shop/c/web.py", "shop/c/db.py")],
        },
    ),
    (
        "type = independence\nmodules =\n    shop.*\n",
        Breaking {
            module: &[("shop/b/web.py", "shop/a/core.py")],
            package: &[("shop/a/core.py", "shop/c/core.py")],
        },
    ),
    (
        "type = layers\ncontainers =\n    shop.*\nlayers =\n    (web)\n    core\n    db\n",
        Breaking {
            module: &[("shop/b/db.py", "shop/b/web.py")],
            package: &[("shop/c/db.py", "shop/c/core.py")],
        },
    ),
    (
        "type = acyclic_siblings\nancestors =\n    shop\ndepth = 0\n",
        Breaking {
            module: &[
                ("shop/b/web.py", "shop/a/core.py"),
                ("shop/a/db.py", "shop/b/core.py"),
            ],
            package: &[
                ("shop/c/web.py", "shop/a/core.py"),
                ("shop/a/db.py", "shop/c/core.py"),
            ],
        },
    ),
    (
        "type = acyclic_siblings\nancestors =\n    shop\n",
        Breaking {
            module: &[
                ("shop/b/web.py", "shop/b/core.py"),
                ("shop/b/core.py", "shop/b/web.py"),
            ],
            package: &[
                ("shop/c/web.py", "shop/c/core.py"),
                ("shop/c/core.py", "shop/c/web.py"),
            ],
        },
    ),
];

/// Returns the contract file of the one contract whose type and options are
/// `form`, over the store and the library.
fn contract(form: &str) -> String {
    format!(
        "[importlinter]\nroot_packages =\n    shop\n    lib\ninclude_external_packages = True\n\n[importlinter:contract:it]\nname = It\n{form}"
    )
}

/// Returns the store with `more`.
fn store(more: &[File]) -> Vec<File> {
    STORE.iter().chain(more).copied().collect()
}

/// Returns `pairs` as imports that load at import.
fn imports(pairs: &[(&'static str, &'static str)]) -> Vec<Import> {
    let pairs = pairs.iter();
    pairs
        .map(|(from, to)| (*from, *to, Loads::AtImport))
        .collect()
}

/// Each form of a contract, as written before its tree grows, judges a module and a package added later as compat does: it keeps a clean one, and an import that breaks the contract breaks its rules.
///
/// Scenario: each contract of [`FORMS`] migrated on the store, which keeps it; then the store with a module added, and with a package, each with no import and then with the imports that break the contract there.
///
/// Expected behavior:
/// - in both readings each contract is kept with the clean module and the clean package, and broken by each import.
#[test]
fn each_form_judges_what_is_added_later_as_compat_does() {
    let before = tree(&STORE, &[]);
    let mut wrong = Vec::new();

    for (form, breaking) in &FORMS {
        let added: [(&str, &[File], Pairs); 2] = [
            ("module", &MODULE, breaking.module),
            ("package", &PACKAGE, breaking.package),
        ];
        for (added, files, pairs) in added {
            let files = store(files);
            let clean = grown(&before, &tree(&files, &[]), &["."], &contract(form));
            let pairs = imports(pairs);
            let broken = grown(&before, &tree(&files, &pairs), &["."], &contract(form));
            for (mode, grown, expected) in [("clean", clean, false), ("broken", broken, true)] {
                if grown != (vec![Some(expected)], vec![Some(expected)]) {
                    wrong.push(format!("{added}, {mode}: {grown:?} of\n{form}"));
                }
            }
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A last `**` names a module directly below its folder too, read as modules, so that one added there is judged though the folder held packages alone.
///
/// Scenario: on the store, whose shop holds packages alone, a contract that the modules `shop.**`, as modules, never reach the library; then a module is added directly in the shop, and imports it.
///
/// Expected behavior:
/// - the migration lists nothing, and the import breaks the contract in both readings.
#[test]
fn a_last_globstar_names_a_module_directly_below_its_folder() {
    let before = tree(&STORE, &[]);
    let files = store(&[("shop/c.py", Some("shop.c"))]);
    let after = tree(&files, &[("shop/c.py", "lib/y.py", Loads::AtImport)]);
    let file = contract(
        "type = forbidden\nsource_modules =\n    shop.**\nforbidden_modules =\n    lib.y\nas_packages = False\n",
    );

    let (_, _, migration) = super::judged(&before, &["."], &file);
    let grown = grown(&before, &after, &["."], &file);

    assert_eq!(migration.left, []);
    assert_eq!(grown, (vec![Some(true)], vec![Some(true)]));
}

/// The file of a package added later is no module below the package, read as modules, though a glob's `*` names it there.
///
/// Scenario: on the store, a contract that the modules `shop.*.*`, as modules, never reach the library; then a package is added in the shop, whose own `__init__.py` imports it, with a module that does not, and then one that does.
///
/// Expected behavior:
/// - the migration lists the pattern `one_kind` alone, since it names no package today;
/// - the package's own import is kept in both readings, and its module's breaks the contract in both.
#[test]
fn the_file_of_a_package_added_later_is_no_module_below_it() {
    let before = tree(&STORE, &[]);
    let files = store(&[
        ("shop/c/__init__.py", Some("shop.c")),
        ("shop/c/x.py", Some("shop.c.x")),
    ]);
    let file = contract(
        "type = forbidden\nsource_modules =\n    shop.*.*\nforbidden_modules =\n    lib.y\nas_packages = False\n",
    );
    let (_, _, migration) = super::judged(&before, &["."], &file);
    let causes: Vec<Cause> = migration.left.iter().map(|left| left.cause).collect();
    assert_eq!(causes, [Cause::OneKind]);

    for (importer, broken) in [("shop/c/__init__.py", false), ("shop/c/x.py", true)] {
        let after = tree(&files, &[(importer, "lib/y.py", Loads::AtImport)]);
        let grown = grown(&before, &after, &["."], &file);
        assert_eq!(
            grown,
            (vec![Some(broken)], vec![Some(broken)]),
            "{importer}"
        );
    }
}

/// What a listed pattern of allowed importers, or of ignored imports, does not name later is not let through: the native rule is the stricter one, where the entry says it.
///
/// Scenario: on the store, a contract that the library is imported by the web modules alone, and one that the shop never reaches the library, with the imports by its web modules ignored, the first package's being one; then the second package's `web` is added, a package, and imports the library.
///
/// Expected behavior:
/// - each migration lists the pattern `one_kind`, at its line;
/// - the second package's import is kept by each contract in compat, and breaks each native rule.
#[test]
fn what_a_listed_pattern_lets_through_does_not_grow() {
    let held: [Import; 1] = [("shop/a/web.py", "lib/y.py", Loads::AtImport)];
    let before = tree(&STORE, &held);
    let files = store(&[
        ("shop/b/web/__init__.py", Some("shop.b.web")),
        ("shop/b/web/x.py", Some("shop.b.web.x")),
    ]);
    let second: Import = ("shop/b/web/__init__.py", "lib/y.py", Loads::AtImport);
    let after = tree(&files, &[held[0], second]);
    let allows =
        "type = protected\nprotected_modules =\n    lib.y\nallowed_importers =\n    shop.*.web\n";
    let ignores = "type = forbidden\nsource_modules =\n    shop\nforbidden_modules =\n    lib.y\nignore_imports =\n    shop.*.web -> lib.y\n";

    for (form, what, line) in [
        (allows, "shop.*.web", 13),
        (ignores, "shop.*.web -> lib.y", 15),
    ] {
        let file = contract(form);
        let (_, _, migration) = super::judged(&before, &["."], &file);
        let grown = grown(&before, &after, &["."], &file);

        let left = migration.left.iter();
        let left: Vec<_> = left
            .map(|left| (left.cause, left.what.as_str(), left.line))
            .collect();
        assert_eq!(left, [(Cause::OneKind, what, Some(line))]);
        assert_eq!(grown, (vec![Some(false)], vec![Some(true)]), "{form}");
    }
}

/// A folder with no `__init__.py` added later is judged natively wherever a rule names a folder above it, where compat's walk never enters it: kept clean, and broken by an import that compat does not read.
///
/// Scenario: on the store, a contract whose sources are the pattern `shop.*.web`, and one whose source is the package `shop`, each forbidding the library; then a folder with no `__init__.py` added below `shop`, clean, and then with an import of the library.
///
/// Expected behavior:
/// - clean, each contract is kept in both readings;
/// - with the import, compat keeps each and the native rules break each.
#[test]
fn a_folder_with_no_init_is_judged_natively_under_any_folder_that_a_rule_names() {
    let before = tree(&STORE, &[]);
    let files = store(&BARE);
    let into: [Import; 1] = [("shop/d/web.py", "lib/y.py", Loads::AtImport)];

    for source in ["shop.*.web", "shop"] {
        let file = contract(&format!(
            "type = forbidden\nsource_modules =\n    {source}\nforbidden_modules =\n    lib\n"
        ));
        let clean = grown(&before, &tree(&files, &[]), &["."], &file);
        let broken = grown(&before, &tree(&files, &into), &["."], &file);

        assert_eq!(clean, (vec![Some(false)], vec![Some(false)]), "{source}");
        assert_eq!(broken, (vec![Some(false)], vec![Some(true)]), "{source}");
    }
}

/// A folder that compat's walk leaves out can be deleted later, and no rule refuses for it: a rule's universe names it only where judging it finds a breach that compat does not.
///
/// Scenario: the store with a folder of scripts with no `__init__.py`, which imports nothing that a contract forbids, each contract of [`FORMS`] migrated there; then the store with the folder gone.
///
/// Expected behavior:
/// - each contract is kept in both readings once the folder is gone.
#[test]
fn a_left_out_folder_that_breaks_nothing_can_be_deleted() {
    let scripts = store(&[("shop/a/scripts/seed.py", None)]);
    let before = tree(
        &scripts,
        &[("shop/a/scripts/seed.py", "lib/y.py", Loads::AtImport)],
    );
    let after = tree(&STORE, &[]);
    let mut wrong = Vec::new();

    for (form, _) in &FORMS[4..] {
        let gone = grown(&before, &after, &["."], &contract(form));
        if gone != (vec![Some(false)], vec![Some(false)]) {
            wrong.push(format!("{gone:?} of\n{form}"));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An ignored import with no label sets that import aside and no other, as compat leaves it out: a second import of what it names is a breach, and a route through it that a file gains is none.
///
/// Scenario: on the store, a contract that the shop never reaches the package `httpx`, with `shop.a.db -> httpx` ignored under no label, where the web imports the core and the core the database; then the web imports `httpx` itself; and then, on another tree, the second package's core imports the database, and so gains the route that the ignored import ends.
///
/// Expected behavior:
/// - the contract is written with no accept;
/// - the first is broken in both readings, and the second kept in both.
#[test]
fn an_unlabelled_ignored_import_hides_its_own_import_alone() {
    let file = contract(
        "type = forbidden\nsource_modules =\n    shop\nforbidden_modules =\n    httpx\nignore_imports =\n    shop.a.db -> httpx\n",
    );
    let held: [(&'static str, &'static str); 3] = [
        ("shop/a/web.py", "shop/a/core.py"),
        ("shop/a/core.py", "shop/a/db.py"),
        ("shop/a/db.py", "httpx"),
    ];
    let with = |pair: (&'static str, &'static str)| {
        let pairs: Vec<_> = held.into_iter().chain([pair]).collect();
        tree(&STORE, &imports(&pairs))
    };
    let before = tree(&STORE, &imports(&held));

    let (_, _, migration) = super::judged(&before, &["."], &file);
    let second = grown(&before, &with(("shop/a/web.py", "httpx")), &["."], &file);
    let route = grown(
        &before,
        &with(("shop/b/core.py", "shop/a/db.py")),
        &["."],
        &file,
    );

    assert_eq!(
        (migration.ignores.exceptions, migration.ignores.accepts),
        (1, 0)
    );
    assert_eq!(second, (vec![Some(true)], vec![Some(true)]));
    assert_eq!(route, (vec![Some(false)], vec![Some(false)]));
}

/// A package of the store that holds a test.
const TESTED: [File; 3] = [
    ("shop/a/api/__init__.py", Some("shop.a.api")),
    ("shop/a/api/v1.py", Some("shop.a.api.v1")),
    ("shop/a/api/test_v1.py", Some("shop.a.api.test_v1")),
];

/// A contract whose rules judge less than it once its tree grows.
struct Less {
    /// Its type and its options.
    form: &'static str,
    /// The files that the tree grows by.
    files: &'static [File],
    /// The imports there that break the contract.
    pairs: Pairs,
    /// What the migration lists of it, at the line after its first option.
    what: &'static str,
    /// Why.
    cause: Cause,
}

/// A pattern that names no module yet, one that names modules alone, one of ancestors, an ancestor with nothing four parts below it, and containers of which one holds a test inside a layer.
const LESS: [Less; 5] = [
    Less {
        form: "type = forbidden\nsource_modules =\n    shop.*.jobs\n    shop.*.web\nforbidden_modules =\n    lib\n",
        files: &[("shop/b/jobs.py", Some("shop.b.jobs"))],
        pairs: &[("shop/b/jobs.py", "lib/y.py")],
        what: "shop.*.jobs",
        cause: Cause::MatchesNoModule,
    },
    Less {
        form: "type = forbidden\nsource_modules =\n    shop.*.web\nforbidden_modules =\n    lib\n",
        files: &[
            ("shop/b/web/__init__.py", Some("shop.b.web")),
            ("shop/b/web/x.py", Some("shop.b.web.x")),
        ],
        pairs: &[("shop/b/web/x.py", "lib/y.py")],
        what: "shop.*.web",
        cause: Cause::OneKind,
    },
    Less {
        form: "type = acyclic_siblings\nancestors =\n    shop.*\ndepth = 0\n",
        files: &PACKAGE,
        pairs: &[
            ("shop/c/web.py", "shop/c/core.py"),
            ("shop/c/core.py", "shop/c/web.py"),
        ],
        what: "shop.*",
        cause: Cause::Expanded,
    },
    Less {
        form: "type = acyclic_siblings\nancestors =\n    shop\n",
        files: &[
            ("shop/b/web/__init__.py", Some("shop.b.web")),
            ("shop/b/web/z/__init__.py", Some("shop.b.web.z")),
            ("shop/b/web/z/x.py", Some("shop.b.web.z.x")),
            ("shop/b/web/z/y.py", Some("shop.b.web.z.y")),
        ],
        pairs: &[
            ("shop/b/web/z/x.py", "shop/b/web/z/y.py"),
            ("shop/b/web/z/y.py", "shop/b/web/z/x.py"),
        ],
        what: "shop",
        cause: Cause::EmptyGeneration,
    },
    Less {
        form: "type = layers\ncontainers =\n    shop.*\nlayers =\n    core\n    db\n    (api)\n",
        files: &[],
        pairs: &[("shop/a/api/test_v1.py", "shop/a/core.py")],
        what: "shop.*",
        cause: Cause::TestsNotJudged,
    },
];

/// What the native rules cannot say is listed, each by its cause at its line, and is what they judge less: a module that they do not judge when it is added, as compat does.
///
/// Scenario: on the store with a package that holds a test, each contract of [`LESS`] migrated; then the tree grows by what the contract names and its rules do not, with an import that breaks the contract.
///
/// Expected behavior:
/// - each migration lists the pattern or the container by its cause, at the line that holds it;
/// - each growth breaks the contract in compat and no native rule.
#[test]
fn what_the_rules_judge_less_is_listed_by_its_cause() {
    let before = store(&TESTED);
    let head = tree(&before, &[]);

    for less in LESS {
        let file = contract(less.form);
        let after: Vec<File> = before.iter().chain(less.files).copied().collect();
        let after = tree(&after, &imports(less.pairs));

        let (_, _, migration) = super::judged(&head, &["."], &file);
        let grown = grown(&head, &after, &["."], &file);

        let listed = migration.left.iter().find(|left| left.cause == less.cause);
        let told = listed.map(|left| (left.what.as_str(), left.line));
        assert_eq!(told, Some((less.what, Some(11))), "{:?}", migration.left);
        assert_eq!(
            grown,
            (vec![Some(true)], vec![Some(false)]),
            "{}",
            less.form
        );
    }
}
