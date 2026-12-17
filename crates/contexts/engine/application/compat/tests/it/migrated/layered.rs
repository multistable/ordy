// SPDX-License-Identifier: MIT OR Apache-2.0
//! The containers of a `layers` contract that the two readings judge apart, as 2.4 and 3.5 of `docs/spec/migrate.md` state: a folder with no `__init__.py` in an exhaustive set's `except`, such a folder made a unit by an exhaustive match, and a container added later without a required layer.

use super::grown::grown;
use super::{File, judged, tree, written};

/// A container `app.a` of the layers `web` and `db`, below the root.
const FIRST: [File; 4] = [
    ("app/__init__.py", Some("app")),
    ("app/a/__init__.py", Some("app.a")),
    ("app/a/web.py", Some("app.a.web")),
    ("app/a/db.py", Some("app.a.db")),
];

/// A second container `app.b`, of the same layers.
const SECOND: [File; 3] = [
    ("app/b/__init__.py", Some("app.b")),
    ("app/b/web.py", Some("app.b.web")),
    ("app/b/db.py", Some("app.b.db")),
];

/// Returns [`FIRST`], `second` and `more`.
fn app(second: &[File], more: &[File]) -> Vec<File> {
    FIRST.iter().chain(second).chain(more).copied().collect()
}

/// Returns the contract file of one `layers` contract on `containers`, of
/// the layers `web` above `db`, with `more` of its options.
fn layered(containers: &str, more: &str) -> String {
    format!(
        "[importlinter]\nroot_package = app\n\n[importlinter:contract:it]\nname = It\ntype = layers\ncontainers =\n    {containers}\nlayers =\n    web\n    db\n{more}"
    )
}

/// A folder with no `__init__.py` inside a container stands in its exhaustive set's `except`, and stays there once it gains one, for every container of a match.
///
/// Scenario: the container `app.a`, exhaustive, holding the folder `scripts` with no `__init__.py`; then that folder gains one. And the containers `app.*`, exhaustive, of which `app.a` holds that folder; then `app.b` gains a module `scripts`.
///
/// Expected behavior:
/// - each migration excepts `scripts`;
/// - each change leaves `scripts` undeclared in compat, which breaks the contract, and the native rules kept.
#[test]
fn a_folder_without_init_excepted_stays_excepted_once_it_is_a_child() {
    let bare: [File; 1] = [("app/a/scripts/x.py", None)];
    let package: [File; 2] = [
        ("app/a/scripts/__init__.py", Some("app.a.scripts")),
        ("app/a/scripts/x.py", Some("app.a.scripts.x")),
    ];
    let module: [File; 2] = [bare[0], ("app/b/scripts.py", Some("app.b.scripts"))];
    let cases = [
        (
            layered("app.a", "exhaustive = True\n"),
            [].as_slice(),
            package.as_slice(),
        ),
        (
            layered("app.*", "exhaustive = True\n"),
            SECOND.as_slice(),
            module.as_slice(),
        ),
    ];

    for (file, second, grows) in cases {
        let before = tree(&app(second, &bare), &[]);
        let after = tree(&app(second, grows), &[]);
        let (_, _, migration) = judged(&before, &["."], &file);
        let grown = grown(&before, &after, &["."], &file);

        let root = written(&migration, "ordy.toml");
        assert!(root.contains("Text(\"scripts\")"), "{root}");
        assert_eq!(grown, (vec![Some(true)], vec![Some(false)]), "{file}");
    }
}

/// An exhaustive match makes a unit of a folder with no `__init__.py` beside its containers, which the check refuses where the contract is kept.
///
/// Scenario: the containers `app.*`, exhaustive, with the folder `bare` beside them, holding a file and no `__init__.py`; then the same tree without it, to which it is added later.
///
/// Expected behavior:
/// - the migration writes the match `//app/*` and lists nothing;
/// - on the tree as it stands, compat keeps the contract and the native rules refuse it; and the same once the folder is added.
#[test]
fn an_exhaustive_match_makes_a_unit_of_a_folder_without_init() {
    let bare: [File; 1] = [("app/bare/x.py", None)];
    let file = layered("app.*", "exhaustive = True\n");
    let standing = tree(&app(&SECOND, &bare), &[]);
    let before = tree(&app(&SECOND, &[]), &[]);

    let (compat, native, migration) = judged(&standing, &["."], &file);
    let grown = grown(&before, &standing, &["."], &file);

    let root = written(&migration, "ordy.toml");
    assert!(root.contains("Text(\"//app/*\")"), "{root}");
    assert_eq!(migration.left, []);
    assert_eq!((compat, native), (vec![Some(false)], vec![Some(true)]));
    assert_eq!(grown, (vec![Some(false)], vec![Some(true)]));
}

/// A container added later without a layer that is not optional is judged on the layers that it holds, where compat does not judge the contract; and so is a module beside the containers.
///
/// Scenario: the containers `app.*`, of the layers `web` and `db`, neither optional; then a container `app.c` is added with its web alone; and, apart, a module `app.tools`.
///
/// Expected behavior:
/// - compat does not judge the contract on either grown tree, and the native rules keep it.
#[test]
fn a_container_added_without_a_required_layer_is_judged_on_those_it_holds() {
    let file = layered("app.*", "");
    let before = tree(&app(&SECOND, &[]), &[]);
    let third: [File; 2] = [
        ("app/c/__init__.py", Some("app.c")),
        ("app/c/web.py", Some("app.c.web")),
    ];
    let tools: [File; 1] = [("app/tools.py", Some("app.tools"))];

    for grows in [third.as_slice(), tools.as_slice()] {
        let after = tree(&app(&SECOND, grows), &[]);
        let grown = grown(&before, &after, &["."], &file);

        assert_eq!(grown, (vec![None], vec![Some(false)]), "{grows:?}");
    }
}
