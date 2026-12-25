// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files under the root packages that import-linter does not see for want of an `__init__.py`: how many a check counts, the folders that it names, and that what it says to do has import-linter see them all, and refuse no root package (3.5 and 4.2 of `docs/spec/compat.md`).

use graph::{Graph, Head, InTurn, Snapshot};
use ordy_compat::{Given, Report, Unseen, check, options};

use super::migrated::tree;

/// Returns the tree of `files`, and of an `__init__.py` in each of `folders`, where no file imports another. Each file has the module that an import statement can name it by, below its first folder: none beside the package of its name, which Python loads in its place.
fn files(files: &[&str], folders: &[String]) -> Snapshot {
    let added = folders.iter().map(|folder| format!("{folder}/__init__.py"));
    let every: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
    let every: Vec<String> = every.into_iter().chain(added).collect();
    let module = |path: &str| {
        let own = path.strip_suffix(".py")?;
        let name = own.split_once('/')?.1;
        if every.contains(&format!("{own}/__init__.py")) {
            return None;
        }
        let name = name.strip_suffix("/__init__").unwrap_or(name);
        let named = |part: &str| facts::identifier(part);
        name.split('/').all(named).then(|| name.replace('/', "."))
    };
    let named: Vec<(&str, Option<String>)> = every
        .iter()
        .map(|path| (path.as_str(), module(path)))
        .collect();
    let named: Vec<(&str, Option<&str>)> = named
        .iter()
        .map(|(path, module)| (*path, module.as_deref()))
        .collect();
    tree(&named, &[])
}

/// Returns the check, on the tree of `snapshot`, whose roots stand in `folders`, of a contract on the root packages `roots` that keeps `app.a` from `forbidden`.
///
/// # Errors
///
/// Why import-linter refuses the file.
#[expect(
    clippy::unwrap_used,
    reason = "a contract that a test writes and that does not read fails the test, as an assertion does"
)]
fn checked(
    snapshot: &Snapshot,
    folders: &[&str],
    roots: &[&str],
    forbidden: &str,
) -> Result<Report, String> {
    let roots = roots.join("\n    ");
    let file = format!(
        "[importlinter]\nroot_packages =\n    {roots}\n\n[importlinter:contract:one]\nname = One\ntype = forbidden\nsource_modules = app.a\nforbidden_modules = {forbidden}\n"
    );
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
    let read = options(&Given::Ini(file)).unwrap().unwrap();
    check(&graph, &folders, &read, &InTurn)
}

/// Returns `files` files that import-linter does not see, for want of an `__init__.py` in each of `folders`.
fn unseen(files: usize, folders: &[&str]) -> Unseen {
    let folders = folders.iter().map(|folder| (*folder).to_owned()).collect();
    Unseen { files, folders }
}

/// The package `src/app`, with two folders that lack an `__init__.py`, `api`, which holds one that has it, and `jobs`, which holds `jobs/old`, that lacks one too.
const APP: [&str; 9] = [
    "src/app/__init__.py",
    "src/app/a.py",
    "src/app/api/v1.py",
    "src/app/api/v2/__init__.py",
    "src/app/api/v2/users.py",
    "src/app/jobs/old/0001_first.py",
    "src/app/jobs/old/second.py",
    "src/app/jobs/run.py",
    "src/app/kit/__init__.py",
];

/// A check counts each file that import-linter leaves out for want of an `__init__.py`, whatever its name, and names each folder that lacks one; with one in each, import-linter reads every file counted.
///
/// Scenario: the tree of [`APP`], whose root package is `app`; then the same with an empty `__init__.py` in each folder named.
///
/// Expected behavior:
/// - the first counts the six files of `api` and `jobs`, `0001_first.py` among them, which no import statement names, and names `api`, `jobs` and `jobs/old`, in the order of their paths, but not `api/v2`, which has its own;
/// - the second counts none, and its graph holds the six files and the three added more than the first's.
#[test]
fn a_check_counts_the_files_that_an_init_in_each_folder_named_has_import_linter_read() {
    let before = checked(&files(&APP, &[]), &["src"], &["app"], "app.kit").unwrap();
    let after = files(&APP, &before.unseen.folders);
    let after = checked(&after, &["src"], &["app"], "app.kit").unwrap();

    let folders = ["src/app/api", "src/app/jobs", "src/app/jobs/old"];
    assert_eq!(before.unseen, unseen(6, &folders));
    assert_eq!(after.unseen, Unseen::default());
    assert_eq!((before.files, after.files), (3, 12));
}

/// A file that an `__init__.py` would not have import-linter read, or that it reads already, is not counted.
///
/// Scenario: the root package `app` with, beside its module `a`: `my-kit`, whose name no import can hold; `b`, a folder beside the module `b.py`, which Python loads in its place, and which one more file would hide; and `data`, that holds no Python. Then `ns`, a folder with no `__init__.py` that is a root package itself and needs none, below which only `ns/deep/bare` lacks one, inside `ns/deep`, a package. The path has a file `loose.py` outside the packages. Then `app/bare`, a folder with none that holds the module `kit.py` and the package `kit` beside it, whose `__init__.py` import-linter passes over for that module; with `app` alone a root package, and with `app.bare` one too, which `app.bare.kit` is forbidden in.
///
/// Expected behavior:
/// - the first counts nothing;
/// - the second counts the one file of `ns/deep/bare`;
/// - the third counts `kit.py` alone, and warns of `app.bare.kit`, which an import loads; with `app.bare` a root package it counts nothing.
#[test]
fn a_file_that_no_init_would_have_read_or_that_is_read_already_is_not_counted() {
    let whole = [
        "src/app/__init__.py",
        "src/app/a.py",
        "src/app/b.py",
        "src/app/b/c.py",
        "src/app/b/d/e.py",
        "src/app/my-kit/cut.py",
        "src/app/data/notes.txt",
        "src/loose.py",
    ];
    let space = [
        "src/app/__init__.py",
        "src/app/a.py",
        "src/ns/top.py",
        "src/ns/mid/m.py",
        "src/ns/deep/__init__.py",
        "src/ns/deep/bare/x.py",
    ];

    let twin = [
        "src/app/__init__.py",
        "src/app/a.py",
        "src/app/bare/kit.py",
        "src/app/bare/kit/__init__.py",
    ];
    let twin = files(&twin, &[]);

    let whole = checked(&files(&whole, &[]), &["src"], &["app"], "app.b").unwrap();
    let space = checked(&files(&space, &[]), &["src"], &["app", "ns"], "ns.top").unwrap();

    assert_eq!(whole.unseen, Unseen::default());
    assert_eq!(space.unseen, unseen(1, &["src/ns/deep/bare"]));
    let kit = "app.bare.kit";
    let alone = checked(&twin, &["src"], &["app"], kit).unwrap();
    let both = checked(&twin, &["src"], &["app.bare", "app"], kit).unwrap();
    assert_eq!(alone.unseen, unseen(1, &["src/app/bare"]));
    let warning = &alone.contracts[0].warnings[0];
    assert!(warning.contains("since `src/app/bare` has"), "{warning}");
    assert_eq!(both.unseen, Unseen::default());
}

/// The package `src/app` whose folder `ns` has no `__init__.py`, with the package `ns/deep`, that holds `bare`, which has none either, and `ns/x.py`, a module beside it.
const NESTED: [&str; 6] = [
    "src/app/__init__.py",
    "src/app/a.py",
    "src/app/ns/deep/__init__.py",
    "src/app/ns/deep/m.py",
    "src/app/ns/deep/bare/y.py",
    "src/app/ns/x.py",
];

/// The package `src/app` whose folder `ns` has no `__init__.py`, with the folder `ns/kit`, that has none either, and `ns/x.py`, a module beside it.
const SPACES: [&str; 4] = [
    "src/app/__init__.py",
    "src/app/a.py",
    "src/app/ns/kit/y.py",
    "src/app/ns/x.py",
];

/// Where a root package stands inside another, a check never names a folder to which an `__init__.py` would make import-linter refuse one, and warns once of a forbidden module, by the innermost root package that holds it.
///
/// Scenario: the tree of [`NESTED`], with `app.ns.deep.bare` forbidden: with the root packages `app` and `app.ns`, in either order, then `app` alone; and with `app.ns.x` forbidden and the root packages `app` and `app.ns.deep`, where an `__init__.py` in `ns` would put the second inside a package. Then the tree of [`SPACES`], with `app.ns.x` forbidden and the root packages `app` and `app.ns.kit`, which has no `__init__.py` and may stand inside a package. Each is checked again as what it says is done.
///
/// Expected behavior:
/// - with `app.ns`, one file is counted, in `ns/deep/bare`, and the one warning names that folder, in either order;
/// - with `app` alone, the four files of `ns` are counted, in `ns` and in `ns/deep/bare`, and both are named;
/// - with `app.ns.deep`, `ns` is not named and its file `x` not counted, and the warning says to make `app.ns` a root package and to give `ns` no file;
/// - with `app.ns.kit`, `x` is counted and `ns` named;
/// - as each says is done, import-linter takes the file, and nothing is left to count or to warn of.
#[test]
fn what_a_check_says_of_a_root_package_inside_another_never_has_it_refused() {
    let end = "import-linter 2.16 and later refuse the whole file for this name, and judge none of its contracts.";
    let told = |name: &str, lack: &str, mend: &str| {
        format!(
            "`{name}` forbids nothing: import-linter does not see it, since {lack} no `__init__.py`. {mend}: {end}"
        )
    };
    let (name, x) = ("app.ns.deep.bare", "app.ns.x");
    let one = told(name, "`src/app/ns/deep/bare` has", "Add one there");
    let two = told(
        name,
        "`src/app/ns` and `src/app/ns/deep/bare` have",
        "Add one to each",
    );
    let barred = told(
        x,
        "`src/app/ns` has",
        "Make `app.ns` a root package, and add no `__init__.py` to `src/app/ns`, which would put the root package `app.ns.deep` inside a package",
    );
    let there = told(x, "`src/app/ns` has", "Add one there");
    let within = unseen(1, &["src/app/ns/deep/bare"]);
    let both = unseen(4, &["src/app/ns", "src/app/ns/deep/bare"]);
    let above = unseen(1, &["src/app/ns"]);

    let cases = [
        (&NESTED[..], "app app.ns", name, &within, one.clone(), ""),
        (&NESTED, "app.ns app", name, &within, one, ""),
        (&NESTED, "app", name, &both, two, ""),
        (&NESTED, "app app.ns.deep", x, &within, barred, " app.ns"),
        (&SPACES, "app app.ns.kit", x, &above, there, ""),
    ];
    for (paths, roots, forbidden, counted, warning, more) in cases {
        let of = |folders: &[String], roots: &str| {
            let roots: Vec<&str> = roots.split(' ').collect();
            let report = checked(&files(paths, folders), &["src"], &roots, forbidden).unwrap();
            (report.unseen, report.contracts[0].warnings.clone())
        };

        assert_eq!(of(&[], roots), (counted.clone(), vec![warning]));
        let done = of(&counted.folders, &format!("{roots}{more}"));
        assert_eq!(done, (Unseen::default(), Vec::new()));
    }
}
