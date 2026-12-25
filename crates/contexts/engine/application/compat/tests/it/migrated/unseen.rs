// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbidden module of a root package whose files import-linter does not see, in a folder with no `__init__.py`: the contract forbids nothing by it, and its rule names it by its path, so that an import of it is refused, and is listed as stricter than the contract (2.2 of `docs/spec/migrate.md`).

use graph::Loads::AtImport;
use graph::Snapshot;
use ordy_compat::{Cause, Migration, State};

use super::grown::grown;
use super::{File, Import, judged, tree, written};

/// The package `app`, whose folder `bare` has no `__init__.py`: its module `x`, `kit`, a package of it, and `my-kit`, whose file no import names; and the module `b` beside the folder `b`, in place of which Python loads it.
const APP: [File; 9] = [
    ("app/__init__.py", Some("app")),
    ("app/a.py", Some("app.a")),
    ("app/b.py", Some("app.b")),
    ("app/bare/x.py", Some("app.bare.x")),
    ("app/bare/y.py", Some("app.bare.y")),
    ("app/bare/kit/__init__.py", Some("app.bare.kit")),
    ("app/bare/kit/z.py", Some("app.bare.kit.z")),
    ("app/bare/my-kit/cut.py", None),
    ("app/b/c.py", None),
];

/// The import of `app.b` by `app.bare.y`.
const ON: Import = ("app/bare/y.py", "app/b.py", AtImport);

/// Returns the tree of [`APP`] with `imports`.
fn app(imports: &[Import]) -> Snapshot {
    tree(&APP, imports)
}

/// Returns the import of `to` by `app.a`.
const fn by_a(to: &'static str) -> Import {
    ("app/a.py", to, AtImport)
}

/// Returns the contract file that keeps `app.a` from `forbidden`, with `more` in its contract.
fn forbids(forbidden: &[&str], more: &str) -> String {
    let forbidden = forbidden.join("\n    ");
    format!(
        "[importlinter]\nroot_package = app\n\n[importlinter:contract:one]\nname = One\ntype = forbidden\nsource_modules = app.a\nforbidden_modules =\n    {forbidden}\n{more}"
    )
}

/// Returns each cause and what it lists of `migration`.
fn left(migration: &Migration) -> Vec<(Cause, &str)> {
    let left = migration.left.iter();
    left.map(|left| (left.cause, left.what.as_str())).collect()
}

/// A contract that names nothing but a folder that import-linter does not enter becomes a rule on its path, which an import of it breaks, though the contract stays kept, and the name is listed.
///
/// Scenario: `app.a` kept from `app.bare` on reaching and on direct imports, from `app.bare.x`, a module of it, and from `app.bare.kit` with `as_packages = False`; each migrated on the tree where nothing imports them, and judged there and on the one where `app.a` imports the file that each names.
///
/// Expected behavior:
/// - each is migrated, with the name listed `unseen_module` and nothing else, and its rule names the folder, the module's file, or the package's own file, over the root package's folder, which holds it already;
/// - its rule is kept on the first tree and broken on the second, and the contract is kept on both.
#[test]
fn a_forbidden_folder_that_import_linter_does_not_enter_is_forbidden_by_its_path() {
    let direct = "allow_indirect_imports = True\n";
    let own = "as_packages = False\n";
    let cases = [
        ("app.bare", "", "app/bare", "app/bare/x.py"),
        ("app.bare", direct, "app/bare", "app/bare/x.py"),
        ("app.bare.x", "", "app/bare/x.py", "app/bare/x.py"),
        (
            "app.bare.kit",
            own,
            "app/bare/kit/__init__.py",
            "app/bare/kit/__init__.py",
        ),
    ];
    for (name, more, path, imported) in cases {
        let file = forbids(&[name], more);
        let (still, with) = (app(&[]), app(&[by_a(imported)]));

        let (_, _, migration) = judged(&still, &["."], &file);

        let states = migration.contracts.iter().map(|contract| &contract.state);
        assert_eq!(states.collect::<Vec<_>>(), [&State::Migrated], "{name}");
        assert_eq!(left(&migration), [(Cause::UnseenModule, name)]);
        let rules = written(&migration, "app/ordy.toml");
        assert!(rules.contains(&format!("//{path}\"")), "{name}: {rules}");
        assert!(!rules.contains(" union "), "{name}: {rules}");
        let kept = (vec![Some(false)], vec![Some(false)]);
        assert_eq!(grown(&still, &still, &["."], &file), kept, "{name}");
        let stricter = (vec![Some(false)], vec![Some(true)]);
        assert_eq!(grown(&still, &with, &["."], &file), stricter, "{name}");
    }
}

/// A rule names a module that import-linter does not see once, where two root packages, one inside the other, hold it.
///
/// Scenario: the package `app`, whose folder `ns` has no `__init__.py`, with the package `ns/deep` and the module `ns/deep/bare/x`, in a folder with none; `app.a` kept from `app.ns.deep.bare`, with the root packages `app` and `app.ns`.
///
/// Expected behavior:
/// - the contract is migrated, with the name listed `unseen_module` once;
/// - its rule names the folder once.
#[test]
fn a_rule_names_once_what_two_root_packages_hold() {
    let files = [
        ("app/__init__.py", Some("app")),
        ("app/a.py", Some("app.a")),
        ("app/ns/deep/__init__.py", Some("app.ns.deep")),
        ("app/ns/deep/bare/x.py", Some("app.ns.deep.bare.x")),
    ];
    let name = "app.ns.deep.bare";
    let file = forbids(&[name], "");
    let file = file.replace("root_package = app", "root_packages =\n    app\n    app.ns");

    let (_, native, migration) = judged(&tree(&files, &[]), &["."], &file);

    assert_eq!(native, [Some(false)]);
    assert_eq!(left(&migration), [(Cause::UnseenModule, name)]);
    let rules = written(&migration, "app/ordy.toml");
    assert_eq!(rules.matches("//app/ns/deep/bare").count(), 1, "{rules}");
}

/// A rule keeps in its universe the files that it names by their path, whatever else it leaves out there, and does not avoid them: so a breach by them that stands is one that the rule finds.
///
/// Scenario: `app.a` kept from `app.bare` and `app.b`, where `app.a` imports `app.bare.y`, which imports `app.b`; and kept from `app.bare.x` and `app.b`, with the same imports, so that the contract, which sees neither `app.bare.y` nor its import, is kept, and judging that file finds a breach on `app.b`; then with an import of `app.bare.x` too.
///
/// Expected behavior:
/// - the first rule is broken where its contract is kept, leaves nothing out, and lists the name alone;
/// - the second leaves `app/bare` out, but for the file that it names, and is kept as its contract is, and broken once `app.a` imports that file.
#[test]
fn a_rule_judges_the_file_that_it_names_beside_those_that_it_leaves_out() {
    let through = app(&[by_a("app/bare/y.py"), ON]);
    let both = app(&[by_a("app/bare/y.py"), ON, by_a("app/bare/x.py")]);
    let whole = forbids(&["app.bare", "app.b"], "");
    let one = forbids(&["app.bare.x", "app.b"], "");

    let (compat, native, first) = judged(&through, &["."], &whole);
    let (_, _, second) = judged(&through, &["."], &one);

    assert_eq!((compat, native), (vec![Some(false)], vec![Some(true)]));
    assert_eq!(left(&first), [(Cause::UnseenModule, "app.bare")]);
    let rules = written(&first, "app/ordy.toml");
    assert!(!rules.contains("avoiding"), "{rules}");
    assert_eq!(
        left(&second),
        [
            (Cause::UnseenModule, "app.bare.x"),
            (Cause::LeftOut, "app/bare")
        ]
    );
    let kept = (vec![Some(false)], vec![Some(false)]);
    assert_eq!(grown(&through, &through, &["."], &one), kept);
    let stricter = (vec![Some(false)], vec![Some(true)]);
    assert_eq!(grown(&through, &both, &["."], &one), stricter);
}

/// A forbidden name by which an import loads no file is left out of the rule, whatever stands at its place, and listed as one that forbids nothing: a rule on such a file alone is one that the check refuses, since nothing can break it.
///
/// Scenario: `app.a` kept from `app.b` and, in turn, `app.gone`, of which nothing stands, `app.bare.my-kit` and `app.b.c`; from `app.bare`, with `as_packages = False`, whose folder has no file of its own, and `app.b`; and from each of the first three alone.
///
/// Expected behavior:
/// - each with `app.b` is migrated without the name, which is listed `forbids_nothing`;
/// - each of the others is not migrated.
#[test]
fn a_forbidden_name_by_which_an_import_loads_nothing_is_left() {
    let still = app(&[]);

    for name in ["app.gone", "app.bare.my-kit", "app.b.c"] {
        let (_, _, with) = judged(&still, &["."], &forbids(&[name, "app.b"], ""));
        let (_, native, alone) = judged(&still, &["."], &forbids(&[name], ""));

        assert_eq!(left(&with), [(Cause::ForbidsNothing, name)]);
        assert_eq!(native, [None], "{name}");
        assert!(matches!(
            alone.contracts.as_slice(),
            [contract] if matches!(contract.state, State::NotMigrated(_))
        ));
    }
    let bare = forbids(&["app.bare", "app.b"], "as_packages = False\n");
    let (_, _, bare) = judged(&still, &["."], &bare);
    assert_eq!(left(&bare), [(Cause::ForbidsNothing, "app.bare")]);
    let rules = written(&bare, "app/ordy.toml");
    assert!(!rules.contains("//app/bare"), "{rules}");
}
