// SPDX-License-Identifier: MIT OR Apache-2.0
//! The root packages of a frozen file: each top-level package that the rules ask, or that a unit's files reach, so that a route through it is judged as the rules judge it, and what a contract allows or lists of them (7.3 and 7.5 of `docs/spec/migrate.md`).

use declarations::{Table, Value};
use graph::{Graph, Head};

use super::declared::{document, forbid_of, listed, table, text, texts, tree};
use super::judged::{alone, frozen, held, refrozen, verdicts};

/// A top-level package that a unit's source files reach by their imports is a root package of the frozen file, so that a route through it is judged as the rules judge it; one that they do not reach is not, nor is a folder that holds another package.
///
/// Scenario: on the packages `app` and `lib`, where `app.a.db` imports `lib.x` and `outer.m`, and `lib.x` imports `app.a.web`; beside them `tools`, whose `run` imports `app.a.web`, and the package `outer`, of `outer.m`, whose folder holds the package `pkg`. The `layers` contract `it` of the container `app.a`, `web` above `db`, under the root packages `app` and `lib`, migrated and frozen back.
///
/// Expected behavior:
/// - the frozen file's root packages are `app` and `lib`, and it is judged as the file was: broken.
#[test]
fn a_package_that_a_unit_s_files_reach_is_a_root_package_and_no_other_is() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/a/__init__.py", "app.a"),
        ("app/a/web.py", "app.a.web"),
        ("app/a/db.py", "app.a.db"),
        ("lib/__init__.py", "lib"),
        ("lib/x.py", "lib.x"),
        ("tools/__init__.py", "tools"),
        ("tools/run.py", "tools.run"),
        ("outer/__init__.py", "outer"),
        ("outer/m.py", "outer.m"),
        ("outer/vendored/pkg/__init__.py", "pkg"),
    ];
    let imports = [
        ("app/a/db.py", "lib/x.py"),
        ("app/a/db.py", "outer/m.py"),
        ("lib/x.py", "app/a/web.py"),
        ("tools/run.py", "app/a/web.py"),
    ];
    let snapshot = tree(&files, &imports);
    let graph = Graph::<Head>::of(&snapshot);
    let file = "[importlinter]\nroot_packages =\n    app\n    lib\n\n[importlinter:contract:it]\nname = it\ntype = layers\ncontainers =\n    app.a\nlayers =\n    web\n    db\n";

    let frozen = refrozen(&graph, file);

    assert!(
        frozen
            .text
            .contains("root_packages =\n    app\n    lib\n\n"),
        "{}",
        frozen.text
    );
    assert_eq!(
        alone(&verdicts(&graph, &frozen.text)),
        alone(&verdicts(&graph, file)),
        "{}",
        frozen.text
    );
}

/// A package in the folder of another, whose files are imported by its own name, is named by it, as the files that no import statement names are.
///
/// Scenario: on the package `outer`, whose folder `vendored` holds the package `pkg`, of `pkg.m` and `0001_initial.py`, the forbid `it` from the folder of `pkg` to `m.py`, with the universe `pkg`.
///
/// Expected behavior:
/// - the contract names `pkg`, `pkg.0001_initial` and `pkg.m`, under the root package `pkg`.
#[test]
fn a_package_in_the_folder_of_another_is_named_as_it_is_imported() {
    let files = [
        ("outer/__init__.py", "outer"),
        ("outer/vendored/__init__.py", "outer.vendored"),
        ("outer/vendored/pkg/0001_initial.py", ""),
        ("outer/vendored/pkg/__init__.py", "pkg"),
        ("outer/vendored/pkg/m.py", "pkg.m"),
    ];
    let snapshot = tree(&files, &[]);
    let graph = Graph::<Head>::of(&snapshot);
    let mut settings = held();
    settings.retain(|(key, _)| *key != "universe");
    settings.push(("universe", text("//outer/vendored/pkg")));
    let sets = ("//outer/vendored/pkg", "//outer/vendored/pkg/m.py");

    let frozen = frozen(
        &graph,
        &document(&[forbid_of("it", 1, sets, &settings)], &[]),
    );

    for written in [
        "root_packages =\n    pkg\n\n",
        "source_modules =\n    pkg\n    pkg.0001_initial\n    pkg.m\nforbidden_modules =\n    pkg.m\n",
    ] {
        assert!(frozen.text.contains(written), "{}", frozen.text);
    }
}

/// Beside a unit whose files reach another package, a `protected` contract allows that package, which its rule does not judge, and a `forbidden` one whose universe imports it is listed widened.
///
/// Scenario: on the packages `app` and `lib`, where `app.a.db` imports `lib.x`, and `lib.x` imports `app.a.web` and `app.core`: the open unit `//app/a`, `web` above `db`; the forbid `guard`, from `//app` less `app/core.py` and `app/a/db.py` to `app/core.py`, direct, of the universe `app`; and the forbid `far`, from `app/a/web.py` to `app/core.py`, of the universe `app`.
///
/// Expected behavior:
/// - the file's root packages are `app` and `lib`, and `guard`'s allowed importers hold `lib`;
/// - the unit's contract is broken, `guard` and `far` are kept;
/// - `far` is listed widened, naming `lib`, and nothing else is listed but the unit's mechanisms.
#[test]
fn a_protected_contract_allows_a_root_that_its_rule_does_not_judge_and_a_forbid_that_reaches_one_is_widened()
 {
    let files = [
        ("app/__init__.py", "app"),
        ("app/core.py", "app.core"),
        ("app/a/__init__.py", "app.a"),
        ("app/a/web.py", "app.a.web"),
        ("app/a/db.py", "app.a.db"),
        ("lib/__init__.py", "lib"),
        ("lib/x.py", "lib.x"),
    ];
    let imports = [
        ("app/a/db.py", "lib/x.py"),
        ("lib/x.py", "app/a/web.py"),
        ("lib/x.py", "app/core.py"),
    ];
    let snapshot = tree(&files, &imports);
    let graph = Graph::<Head>::of(&snapshot);

    let frozen = frozen(&graph, &guarded());

    assert!(
        frozen
            .text
            .contains("root_packages =\n    app\n    lib\n\n"),
        "{}",
        frozen.text
    );
    let guard = frozen.text.split("[importlinter:contract:guard]").nth(1);
    assert!(
        guard.is_some_and(|guard| guard.contains("allowed_importers =\n    app.a.db\n    lib\n")),
        "{}",
        frozen.text
    );
    let mut judged = verdicts(&graph, &frozen.text);
    judged.sort();
    let kept = |id: &str| (id.to_owned(), "kept".to_owned());
    assert_eq!(
        judged,
        [
            ("a".to_owned(), "broken".to_owned()),
            kept("far"),
            kept("guard")
        ],
        "{}",
        frozen.text
    );
    let widened: Vec<&str> = frozen
        .listed
        .iter()
        .filter(|listed| listed.id == "far")
        .map(|listed| listed.why.as_str())
        .collect();
    assert!(
        matches!(widened.as_slice(), [why] if why.contains("`lib`")),
        "{:?}",
        frozen.listed
    );
    assert_eq!(
        listed(&frozen).iter().filter(|(id, _)| id == "far").count(),
        1
    );
}

/// Returns the declarations of a unit of `//app/a`, `web` above `db`,
/// and of the forbids `guard`, protected, and `far`, each of the universe
/// `app`.
fn guarded() -> Table {
    let mut direct = held();
    direct.push(("direct", Value::Boolean(true)));
    direct.retain(|(key, _)| *key != "universe");
    direct.push(("universe", text("app")));
    let mut far = held();
    far.retain(|(key, _)| *key != "universe");
    far.push(("universe", text("app")));
    let unit = table(
        1,
        &[
            ("match", text("//app/a")),
            ("open", Value::Boolean(true)),
            ("layers", texts(&["web", "db"])),
            ("possible", text("hold")),
            (
                "when",
                Value::Table(table(1, &[("layers", text("mentioned"))])),
            ),
        ],
    );
    document(
        &[
            ("units", unit),
            forbid_of(
                "guard",
                2,
                (
                    "//app except (//app/core.py union //app/a/db.py)",
                    "//app/core.py",
                ),
                &direct,
            ),
            forbid_of("far", 3, ("//app/a/web.py", "//app/core.py"), &far),
        ],
        &[],
    )
}
