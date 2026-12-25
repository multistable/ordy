// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forbidden modules that forbid nothing, since import-linter sees no module of their name: each told in the warnings of its contract, whose verdict stays (4.2 of `docs/spec/compat.md`).

use graph::Loads::AtImport;
use graph::{Graph, Head, InTurn, Snapshot};
use ordy_compat::{Given, Verdict, check, options};

use super::migrated::tree;

/// A file of a tree: its path and, where an import statement can name it, its module.
type File = (&'static str, Option<&'static str>);

/// Returns the verdict and the warnings of a contract, with `more` in it, that keeps `source` from `forbidden`, of the root package `root` on the tree of `snapshot`, whose roots stand in `folders`.
#[expect(
    clippy::unwrap_used,
    reason = "a contract that a test writes and that does not read fails the test, as an assertion does"
)]
fn told(
    snapshot: &Snapshot,
    folders: &[&str],
    (root, source, forbidden): (&str, &str, &[&str]),
    more: &str,
) -> (Verdict, Vec<String>) {
    let forbidden = forbidden.join("\n    ");
    let file = format!(
        "[importlinter]\nroot_package = {root}\ninclude_external_packages = True\n\n[importlinter:contract:one]\nname = One\ntype = forbidden\nsource_modules = {source}\nforbidden_modules =\n    {forbidden}\n{more}"
    );
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
    let read = options(&Given::Ini(file)).unwrap().unwrap();
    let mut report = check(&graph, &folders, &read, &InTurn).unwrap();
    let checked = report.contracts.remove(0);
    (checked.verdict, checked.warnings)
}

/// Returns the tree of the package `api/app`, whose modules `a` and `b` stand beside `more`, where `a` imports each of `imported`.
fn app(more: &[File], imported: &[&str]) -> Snapshot {
    let own = [
        ("api/app/__init__.py", Some("app")),
        ("api/app/a.py", Some("app.a")),
        ("api/app/b.py", Some("app.b")),
    ];
    let files: Vec<File> = own.iter().chain(more).copied().collect();
    let imports: Vec<_> = imported
        .iter()
        .map(|to| ("api/app/a.py", *to, AtImport))
        .collect();
    tree(&files, &imports)
}

/// Returns the verdict and the warnings of a contract that keeps `app.a` from `forbidden` on the tree of `snapshot`, which [`app`] makes.
fn of_a(snapshot: &Snapshot, forbidden: &[&str]) -> (Verdict, Vec<String>) {
    told(snapshot, &["api"], ("app", "app.a", forbidden), "")
}

/// The files of `app.plugin`, a folder with no `__init__.py` that holds one with it, `models`, three without, `impl`, `tools` and `tools/web`, and one whose files no import names, `my-kit`; and `app.rag.notion`, a module's file in a folder with none.
const BARE: [File; 8] = [
    ("api/app/plugin/base.py", Some("app.plugin.base")),
    ("api/app/plugin/impl/base.py", Some("app.plugin.impl.base")),
    ("api/app/plugin/impl/http.py", Some("app.plugin.impl.http")),
    (
        "api/app/plugin/models/__init__.py",
        Some("app.plugin.models"),
    ),
    ("api/app/plugin/my-kit/cut.py", None),
    (
        "api/app/plugin/tools/web/page.py",
        Some("app.plugin.tools.web.page"),
    ),
    ("api/app/rag/notion.py", Some("app.rag.notion")),
    ("api/app/rag/other.py", Some("app.rag.other")),
];

/// Returns the warning of `name`, which import-linter does not see since `folders` lack an `__init__.py`, to add as `add` says.
fn unseen(name: &str, folders: &str, add: &str) -> String {
    format!(
        "`{name}` forbids nothing: import-linter does not see it, since {folders} no `__init__.py`. Add {add}: import-linter 2.16 and later refuse the whole file for this name, and judge none of its contracts."
    )
}

/// Returns the warning of `name`, by which an import loads nothing.
fn gone(name: &str) -> String {
    format!(
        "`{name}` forbids nothing here: an import of it loads no file that git lists, and ordy reads no other. If it is gone, take it out, or name what took its place."
    )
}

/// A forbidden name that an import loads from a folder that import-linter does not enter is told with every folder that lacks an `__init__.py`, above the name and below it, and its contract keeps 2.15's verdict, whether or not an import of the name stands.
///
/// Scenario: on [`BARE`], each of `app.plugin`, `app.plugin.impl`, `app.plugin.models` and `app.rag.notion` forbidden to `app.a`, which imports nothing; then `app.plugin` and `app.rag.notion` with an import of each by `app.a`; and with one of `app.b`, forbidden too.
///
/// Expected behavior:
/// - `app.plugin` is told with its own folder and the three below it, `my-kit` not among them; `app.plugin.impl` with the two folders; `app.plugin.models`, which has an `__init__.py`, and `app.rag.notion` with the folder above;
/// - each contract is kept, and so it is once `app.a` imports what it forbids, with the same warnings;
/// - the one that also forbids `app.b` is broken by that import alone, with its warning.
#[test]
fn a_forbidden_name_in_a_folder_with_no_init_is_told_with_each_folder_that_lacks_one() {
    let still = app(&BARE, &[]);
    let plugin = unseen(
        "app.plugin",
        "`api/app/plugin` and 3 folders below it have",
        "one to each",
    );
    let implementation = unseen(
        "app.plugin.impl",
        "`api/app/plugin` and `api/app/plugin/impl` have",
        "one to each",
    );
    let models = unseen("app.plugin.models", "`api/app/plugin` has", "one there");
    let notion = unseen("app.rag.notion", "`api/app/rag` has", "one there");

    let cases = [
        ("app.plugin", &plugin),
        ("app.plugin.impl", &implementation),
        ("app.plugin.models", &models),
        ("app.rag.notion", &notion),
    ];
    for (name, warning) in cases {
        let kept = (Verdict::Kept, vec![warning.clone()]);
        assert_eq!(of_a(&still, &[name]), kept);
    }

    let imported = [BARE[0].0, BARE[6].0];
    assert_eq!(
        of_a(&app(&BARE, &imported), &["app.plugin", "app.rag.notion"]),
        (Verdict::Kept, vec![plugin, notion.clone()])
    );
    assert_eq!(
        of_a(&app(&BARE, &["api/app/b.py"]), &["app.b", "app.rag.notion"]),
        (Verdict::Broken, vec![notion])
    );
}

/// A forbidden name by which an import loads no file is told as one that may be gone, whatever stands at its place, and a name that import-linter sees, that is outside the root packages or that is a pattern is told nothing of.
///
/// Scenario: on [`BARE`], `app.a` kept from `app.gone`, from `app.plugin.gone`, below a folder that import-linter does not enter, from `app.a.gone`, below a module, and from `app.plugin.my-kit`, whose file no import names; from `app.x.y`, of the file `app/x/y.py` beside the module `app/x.py`, which Python loads in place of the folder; and from `app.b`, `requests`, which nothing imports, and `app.gone.*`.
///
/// Expected behavior:
/// - each of the first five is told so, and none is told to add an `__init__.py`;
/// - the last contract gives no warning, and each is kept.
#[test]
fn a_forbidden_name_by_which_an_import_loads_nothing_is_told_as_one_that_may_be_gone() {
    let beside = [("api/app/x.py", Some("app.x")), ("api/app/x/y.py", None)];
    let files: Vec<File> = BARE.iter().chain(&beside).copied().collect();
    let still = app(&files, &[]);

    let names = [
        "app.gone",
        "app.plugin.gone",
        "app.a.gone",
        "app.plugin.my-kit",
        "app.x.y",
    ];
    assert_eq!(
        of_a(&still, &names),
        (Verdict::Kept, names.map(gone).to_vec())
    );
    assert_eq!(
        of_a(&still, &["app.b", "requests", "app.gone.*"]),
        (Verdict::Kept, Vec::new())
    );
}

/// A contract that does not read its modules as packages means a package's own file alone, and so does its warning.
///
/// Scenario: on [`BARE`], `app.a` kept with `as_packages = False` from `app.plugin`, a folder with no file of its own, and from `app.plugin.models` and `app.rag.notion`, which each have one.
///
/// Expected behavior:
/// - `app.plugin` is told as a name by which an import loads no file;
/// - each other is told with the folder above, as where the contract reads packages.
#[test]
fn a_contract_on_modules_alone_is_warned_of_their_own_files_alone() {
    let names = ["app.plugin", "app.plugin.models", "app.rag.notion"];

    let (_, warnings) = told(
        &app(&BARE, &[]),
        &["api"],
        ("app", "app.a", &names),
        "as_packages = False\n",
    );

    assert_eq!(
        warnings,
        [
            gone("app.plugin"),
            unseen("app.plugin.models", "`api/app/plugin` has", "one there"),
            unseen("app.rag.notion", "`api/app/rag` has", "one there"),
        ]
    );
}

/// A root package that stands in two folders is looked for in each, a folder of it that is a namespace package itself needs no `__init__.py`, and a contract that is not judged, whose reason is its answer, gives no warning.
///
/// Scenario: `ns`, a namespace package in `one` and in `two`, each with `ns/mid/deep/__init__.py` and a module in `ns/mid/deep/bare`, where `ns/mid` has no `__init__.py`; `ns.top` kept from `ns.mid.deep.bare`; and, on [`BARE`], a contract whose source `app.away` is not there and that forbids `app.gone`.
///
/// Expected behavior:
/// - the first gives a warning for each of the two folders, which names `bare` alone;
/// - the second is not judged, for its source, and gives none.
#[test]
fn a_dead_name_is_told_in_each_folder_of_its_root_package_and_of_a_judged_contract_alone() {
    let files = [
        ("one/ns/top.py", Some("ns.top")),
        ("one/ns/mid/deep/__init__.py", Some("ns.mid.deep")),
        ("one/ns/mid/deep/bare/x.py", Some("ns.mid.deep.bare.x")),
        ("two/ns/mid/deep/__init__.py", None),
        ("two/ns/mid/deep/bare/y.py", Some("ns.mid.deep.bare.y")),
    ];
    let name = "ns.mid.deep.bare";

    let (_, warnings) = told(
        &tree(&files, &[]),
        &["one", "two"],
        ("ns", "ns.top", &[name]),
        "",
    );
    let unjudged = told(
        &app(&BARE, &[]),
        &["api"],
        ("app", "app.away", &["app.gone"]),
        "",
    );

    let folder = |at: &str| unseen(name, &format!("`{at}/ns/mid/deep/bare` has"), "one there");
    assert_eq!(warnings, [folder("one"), folder("two")]);
    assert_eq!(
        unjudged,
        (
            Verdict::NotJudged("Module 'app.away' does not exist.".to_owned()),
            Vec::new()
        )
    );
}
