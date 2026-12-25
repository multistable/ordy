// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forbidden modules that forbid nothing, since import-linter sees no module of their name: each told in the warnings of its contract, whose verdict stays (4.2 of `docs/spec/compat.md`).

use graph::Loads::AtImport;
use graph::{Graph, Head, InTurn, Snapshot};
use ordy_compat::{Given, Verdict, check, options};

use super::migrated::tree;

/// Returns the verdict and the warnings of a contract that keeps `source` from `forbidden`, below a session of the root package `root` on the tree of `snapshot`, whose roots stand in `folders`.
#[expect(
    clippy::unwrap_used,
    reason = "a contract that a test writes and that does not read fails the test, as an assertion does"
)]
fn told(
    snapshot: &Snapshot,
    folders: &[&str],
    (root, source, forbidden): (&str, &str, &[&str]),
) -> (Verdict, Vec<String>) {
    let forbidden = forbidden.join("\n    ");
    let file = format!(
        "[importlinter]\nroot_package = {root}\ninclude_external_packages = True\n\n[importlinter:contract:one]\nname = One\ntype = forbidden\nsource_modules = {source}\nforbidden_modules =\n    {forbidden}\n"
    );
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
    let read = options(&Given::Ini(file)).unwrap().unwrap();
    let mut report = check(&graph, &folders, &read, &InTurn).unwrap();
    let checked = report.contracts.remove(0);
    (checked.verdict, checked.warnings)
}

/// Returns the tree of the package `api/app`, whose modules `a` and `b` stand beside `more`, each a path below `api` and its module, where `a` imports each of `imported`.
fn app(more: &[(&str, &str)], imported: &[&str]) -> Snapshot {
    let own = [
        ("app/__init__.py", "app"),
        ("app/a.py", "app.a"),
        ("app/b.py", "app.b"),
    ];
    let files: Vec<(String, &str)> = own
        .iter()
        .chain(more)
        .map(|(path, module)| (format!("api/{path}"), *module))
        .collect();
    let files: Vec<(&str, Option<&str>)> = files
        .iter()
        .map(|(path, module)| (path.as_str(), Some(*module)))
        .collect();
    let imports: Vec<_> = imported
        .iter()
        .map(|to| ("api/app/a.py", *to, AtImport))
        .collect();
    tree(&files, &imports)
}

/// The files of `app.plugin`, a folder with no `__init__.py` that holds one with it, `models`, and three without, `impl`, `tools` and `tools/web`; and `app.rag.notion`, a module's file in a folder with none.
const BARE: [(&str, &str); 7] = [
    ("app/plugin/base.py", "app.plugin.base"),
    ("app/plugin/impl/base.py", "app.plugin.impl.base"),
    ("app/plugin/impl/http.py", "app.plugin.impl.http"),
    ("app/plugin/models/__init__.py", "app.plugin.models"),
    ("app/plugin/tools/web/page.py", "app.plugin.tools.web.page"),
    ("app/rag/notion.py", "app.rag.notion"),
    ("app/rag/other.py", "app.rag.other"),
];

/// What each warning ends with.
const REFUSED: &str = "import-linter 2.16 and later refuse this contract.";

/// A forbidden name whose files stand in a folder that import-linter does not enter is told with every folder that lacks an `__init__.py`, above the name and below it, and its contract keeps 2.15's verdict, whether or not an import of the name stands.
///
/// Scenario: on [`BARE`], each of `app.plugin`, `app.plugin.impl`, `app.plugin.models` and `app.rag.notion` forbidden to `app.a`, which imports nothing; then `app.plugin` and `app.rag.notion` with an import of each by `app.a`; and with one of `app.b`, forbidden too.
///
/// Expected behavior:
/// - `app.plugin` is told with its five files, its own folder and the three below it; `app.plugin.impl` with its two files and the two folders; `app.plugin.models`, which has an `__init__.py`, and `app.rag.notion` with their one file and the folder above;
/// - each contract is kept, and so it is once `app.a` imports what it forbids, with the same warnings;
/// - the one that also forbids `app.b` is broken by that import alone, with its warning.
#[test]
fn a_forbidden_name_in_a_folder_with_no_init_is_told_with_each_folder_that_lacks_one() {
    let still = app(&BARE, &[]);
    let one = |snapshot: &Snapshot, forbidden: &[&str]| {
        told(snapshot, &["api"], ("app", "app.a", forbidden))
    };
    let plugin = format!(
        "`app.plugin` forbids nothing: import-linter does not see its 5 files, since `api/app/plugin` and 3 folders below it have no `__init__.py`. Add one to each: {REFUSED}"
    );
    let notion = format!(
        "`app.rag.notion` forbids nothing: import-linter does not see its file, since `api/app/rag` has no `__init__.py`. Add one there: {REFUSED}"
    );

    assert_eq!(
        one(&still, &["app.plugin"]),
        (Verdict::Kept, vec![plugin.clone()])
    );
    assert_eq!(
        one(&still, &["app.plugin.impl"]),
        (
            Verdict::Kept,
            vec![format!(
                "`app.plugin.impl` forbids nothing: import-linter does not see its 2 files, since `api/app/plugin` and `api/app/plugin/impl` have no `__init__.py`. Add one to each: {REFUSED}"
            )]
        )
    );
    assert_eq!(
        one(&still, &["app.plugin.models"]),
        (
            Verdict::Kept,
            vec![format!(
                "`app.plugin.models` forbids nothing: import-linter does not see its file, since `api/app/plugin` has no `__init__.py`. Add one there: {REFUSED}"
            )]
        )
    );
    assert_eq!(
        one(&still, &["app.rag.notion"]),
        (Verdict::Kept, vec![notion.clone()])
    );

    let imported = app(&BARE, &["api/app/plugin/base.py", "api/app/rag/notion.py"]);
    assert_eq!(
        one(&imported, &["app.plugin", "app.rag.notion"]),
        (Verdict::Kept, vec![plugin, notion.clone()])
    );
    let broken = app(&BARE, &["api/app/b.py"]);
    assert_eq!(
        one(&broken, &["app.b", "app.rag.notion"]),
        (Verdict::Broken, vec![notion])
    );
}

/// A forbidden name that nothing of the tree goes by is told as one to take out, and a name that import-linter sees, that is outside the root packages or that is a pattern is told nothing of.
///
/// Scenario: on [`BARE`], `app.a` kept from `app.gone`, from `app.plugin.gone`, below a folder that import-linter does not enter, and from `app.a.gone`, below a module; from `app.my-kit`, a folder whose name is no identifier; and from `app.b`, `requests`, which nothing imports, and `app.gone.*`.
///
/// Expected behavior:
/// - each of the first three is told as a name that no file goes by, and the fourth as a folder in which import-linter reads no file;
/// - the last contract gives no warning, and each is kept.
#[test]
fn a_forbidden_name_that_nothing_goes_by_is_told_as_one_to_take_out() {
    let kit = [("app/my-kit/cut.py", "app.my-kit.cut")];
    let files: Vec<(&str, &str)> = BARE.iter().chain(&kit).copied().collect();
    let still = app(&files, &[]);
    let one = |forbidden: &[&str]| told(&still, &["api"], ("app", "app.a", forbidden));
    let gone = |name: &str| {
        format!(
            "`{name}` forbids nothing: no `.py` file that git lists goes by that name. Take it out, or name what took its place: {REFUSED}"
        )
    };

    let names = ["app.gone", "app.plugin.gone", "app.a.gone"];
    let told = names.map(gone);
    assert_eq!(one(&names), (Verdict::Kept, told.to_vec()));
    assert_eq!(
        one(&["app.my-kit"]),
        (
            Verdict::Kept,
            vec![format!(
                "`app.my-kit` forbids nothing: import-linter reads no file in `api/app/my-kit`. Take it out: {REFUSED}"
            )]
        )
    );
    assert_eq!(
        one(&["app.b", "requests", "app.gone.*"]),
        (Verdict::Kept, Vec::new())
    );
}

/// Where a file and a folder go by one forbidden name, what Python loads by it is told: the file, unless the folder has an `__init__.py`.
///
/// Scenario: in `app/both`, which has no `__init__.py`, `m.py` beside the folder `m` with none, which holds two files, and `p.py` beside the package `p`, which holds two with its own; `app.a` kept from each.
///
/// Expected behavior:
/// - `app.both.m` is told with its one file, and `app.both.p` with the two of its folder, each with the folder `app/both` alone.
#[test]
fn of_a_file_and_a_folder_of_one_dead_name_the_one_that_python_loads_is_told() {
    let files = [
        ("app/both/m.py", "app.both.m"),
        ("app/both/m/n.py", "app.both.m.n"),
        ("app/both/m/o.py", "app.both.m.o"),
        ("app/both/p.py", "app.both.p"),
        ("app/both/p/__init__.py", "app.both.p"),
        ("app/both/p/q.py", "app.both.p.q"),
    ];

    let (_, warnings) = told(
        &app(&files, &[]),
        &["api"],
        ("app", "app.a", &["app.both.m", "app.both.p"]),
    );

    let one = |name: &str, files: &str| {
        format!(
            "`{name}` forbids nothing: import-linter does not see its {files}, since `api/app/both` has no `__init__.py`. Add one there: {REFUSED}"
        )
    };
    assert_eq!(
        warnings,
        [one("app.both.m", "file"), one("app.both.p", "2 files")]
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

    let (_, warnings) = told(
        &tree(&files, &[]),
        &["one", "two"],
        ("ns", "ns.top", &["ns.mid.deep.bare"]),
    );
    let unjudged = told(
        &app(&BARE, &[]),
        &["api"],
        ("app", "app.away", &["app.gone"]),
    );

    let folder = |at: &str| {
        format!(
            "`ns.mid.deep.bare` forbids nothing: import-linter does not see its file, since `{at}/ns/mid/deep/bare` has no `__init__.py`. Add one there: {REFUSED}"
        )
    };
    assert_eq!(warnings, [folder("one"), folder("two")]);
    assert_eq!(
        unjudged,
        (
            Verdict::NotJudged("Module 'app.away' does not exist.".to_owned()),
            Vec::new()
        )
    );
}
