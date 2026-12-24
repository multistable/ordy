// SPDX-License-Identifier: MIT OR Apache-2.0
//! Contracts of levels that name external packages, each migrated and frozen back: an external package imports nothing, so the rules say of it only which modules may not reach it, and the frozen contract is judged as the one that it came from (7.2 and 8.2 of `docs/spec/migrate.md`).

use declarations::{Table, Value};
use graph::{Graph, Head};
use ordy_compat::{Given, freeze, migrate_modules};

use super::declared::{document, listed, table, text, texts, tree};
use super::judged::{alone, frozen, held, refrozen, verdicts};

/// The files of `app`, of five modules, and of `tools`, of one.
const FILES: [(&str, &str); 8] = [
    ("app/__init__.py", "app"),
    ("app/a.py", "app.a"),
    ("app/b.py", "app.b"),
    ("app/jobs.py", "app.jobs"),
    ("app/store.py", "app.store"),
    ("app/web.py", "app.web"),
    ("tools/__init__.py", "tools"),
    ("tools/c.py", "tools.c"),
];

/// The imports of `app`'s modules: `store` imports `httpx`, `jobs` imports `fastapi`, and `web` imports `store`.
const IMPORTS: [(&str, &str); 3] = [
    ("app/store.py", "ext:httpx"),
    ("app/jobs.py", "ext:fastapi"),
    ("app/web.py", "app/store.py"),
];

/// Returns the contract file whose one contract is of the type `kind`, over the root package `app`, with `items` in its one list.
fn file(kind: &str, items: &[&str]) -> String {
    let key = if kind == "layers" {
        "layers"
    } else {
        "modules"
    };
    let items = items.join("\n    ");
    format!(
        "[importlinter]\nroot_packages =\n    app\ninclude_external_packages = True\n\n[importlinter:contract:it]\nname = it\ntype = {kind}\n{key} =\n    {items}\n"
    )
}

/// A contract of levels that names external packages is written back with each where the rules put it, and judged as it was.
///
/// Scenario: on `app`, where `store` imports `httpx`, `jobs` imports `fastapi` and `web` imports `store`, an `independence` contract of peers and external packages, and `layers` contracts with one at the top, between two layers, beside a peer, two on one layer, and at the bottom; each migrated and frozen back.
///
/// Expected behavior:
/// - nothing is listed, and each frozen contract has the verdict of the one that it came from, as each row states;
/// - peers with external packages that none may reach are `independence` again; each other is `layers`, with an external package on a layer of its own above the first that may not reach it, and at the bottom where each may.
#[test]
fn an_external_package_stands_above_the_first_level_that_may_not_reach_it() {
    let snapshot = tree(&FILES, &IMPORTS);
    let graph = Graph::<Head>::of(&snapshot);
    let rows: [(&str, &[&str], &str, &str); 9] = [
        (
            "independence",
            &["app.a", "app.store", "httpx"],
            "broken",
            "type = independence\nmodules =\n    app.a\n    app.store\n    httpx\n",
        ),
        (
            "independence",
            &["app.a", "app.b", "fastapi", "httpx"],
            "kept",
            "type = independence\nmodules =\n    app.a\n    app.b\n    fastapi\n    httpx\n",
        ),
        (
            "independence",
            &["app.web", "httpx"],
            "broken",
            "type = layers\nlayers =\n    httpx\n    app.web\n",
        ),
        (
            "layers",
            &["httpx", "app.a"],
            "kept",
            "layers =\n    httpx\n    app.a\n",
        ),
        (
            "layers",
            &["app.b", "httpx", "app.web"],
            "broken",
            "layers =\n    app.b\n    httpx\n    app.web\n",
        ),
        (
            "layers",
            &["app.b", "httpx | app.jobs", "app.a"],
            "kept",
            "layers =\n    app.b\n    httpx\n    app.jobs\n    app.a\n",
        ),
        (
            "layers",
            &["app.b", "httpx : fastapi", "app.a | app.jobs"],
            "broken",
            "layers =\n    app.b\n    fastapi\n    httpx\n    app.a | app.jobs\n",
        ),
        (
            "layers",
            &["app.web", "app.store", "httpx"],
            "kept",
            "layers =\n    app.web\n    app.store\n    httpx\n",
        ),
        (
            "layers",
            &["app.web", "app.store", "httpx", "app.b"],
            "kept",
            "layers =\n    app.web\n    app.store\n    httpx\n    app.b\n",
        ),
    ];

    for (kind, items, verdict, written) in rows {
        let given = file(kind, items);
        let frozen = refrozen(&graph, &given);

        assert_eq!(alone(&verdicts(&graph, &given)), [verdict], "{given}");
        assert_eq!(
            alone(&verdicts(&graph, &frozen.text)),
            [verdict],
            "{}",
            frozen.text
        );
        assert!(frozen.text.contains(written), "{}", frozen.text);
        assert_eq!(frozen.listed, []);
    }
}

/// An external package that no module of the root packages imports any more by a statement is not written in a contract of levels, since import-linter refuses the whole file for one.
///
/// Scenario: an `independence` contract of `app.a`, `app.store` and `httpx`, and a `layers` contract of `httpx` above `app.store`, each migrated where `store` imports `httpx`, and then frozen where no file does, where only `tools`, which is no root package, does, and where `store` loads `httpx` by a call alone.
///
/// Expected behavior:
/// - each frozen file names `app.store` and not `httpx`, and its contract is kept;
/// - a rule of each contract is listed narrowed.
#[test]
fn an_external_package_that_no_root_package_imports_is_not_written() {
    let before = tree(&FILES, &IMPORTS);
    let before = Graph::<Head>::of(&before);
    let gone = tree(&FILES, &[]);
    let elsewhere = tree(&FILES, &[("tools/c.py", "ext:httpx")]);
    let called = tree(&FILES, &[("app/store.py", "call:httpx")]);
    let contracts = [
        file("independence", &["app.a", "app.store", "httpx"]),
        file("layers", &["httpx", "app.store"]),
    ];

    for given in contracts {
        let migration = migrate_modules(&before, &Given::Ini(given)).unwrap();
        let declarations = super::declared(&migration);
        for snapshot in [&gone, &elsewhere, &called] {
            let graph = Graph::<Head>::of(snapshot);
            let frozen = freeze(&graph, &declarations);
            let text = &frozen.text;

            assert!(text.contains("    app.store\n"), "{text}");
            assert!(!text.contains("httpx"), "{text}");
            assert_eq!(alone(&verdicts(&graph, text)), ["kept"], "{text}");
            let narrowed = listed(&frozen);
            assert!(!narrowed.is_empty() && narrowed.iter().all(|(_, how)| *how == "narrowed"));
        }
    }
}

/// Returns the forbid `id`, at `line`, from `from` to `to`, avoiding `avoiding`, with `more` keys.
fn forbid(
    (id, line): (&'static str, u32),
    from: &str,
    to: &[&str],
    avoiding: &[&str],
    more: &[(&'static str, Value)],
) -> (&'static str, Table) {
    let mut entries = held();
    entries.retain(|(key, _)| *key != "universe");
    entries.extend([
        ("id", text(id)),
        ("from", text(from)),
        ("to", texts(to)),
        ("avoiding", texts(avoiding)),
    ]);
    entries.extend(more.iter().cloned());
    ("forbid", table(line, &entries))
}

/// The root packages of a contract of levels whose rules name no universe are those of its modules, and an external package is none of them.
///
/// Scenario: on `app`, the forbid from `a` to `httpx`, avoiding it, and no universe.
///
/// Expected behavior:
/// - the contract is `layers`, of `httpx` above `a`, and the file's one root package is `app`.
#[test]
fn an_external_package_of_a_contract_of_levels_is_no_root_package() {
    let snapshot = tree(&FILES, &IMPORTS);
    let graph = Graph::<Head>::of(&snapshot);
    let alone = forbid(
        ("one", 1),
        "//app/a.py",
        &["ext:httpx"],
        &["ext:httpx"],
        &[],
    );

    let text = frozen(&graph, &document(&[alone], &[])).text;

    let top = "root_packages =\n    app\ninclude_external_packages = True\n";
    assert!(text.contains(top), "{text}");
    let layers = "layers =\n    httpx\n    app.a\n";
    assert!(text.contains(layers), "{text}");
}

/// Forbids that share a set, of which a module may reach an external package that one above it or beside it may not, have no contract of levels, and are left out: a layer may reach each that is below it, and no other.
///
/// Scenario: on `app`, the forbids from `b` to `a` and `httpx`, and from `web` to `a` and `b`; and those from `a` to `b` and `httpx`, and from `b` to `a`; each avoiding every other of its set.
///
/// Expected behavior:
/// - no contract is written, and each forbid is listed left out.
#[test]
fn a_package_that_a_module_below_may_reach_and_one_above_may_not_has_no_level() {
    let snapshot = tree(&FILES, &IMPORTS);
    let graph = Graph::<Head>::of(&snapshot);
    let [a, b, web, httpx] = ["//app/a.py", "//app/b.py", "//app/web.py", "ext:httpx"];
    let app = [("universe", text("\"//app\""))];
    let below = [
        forbid(("one", 1), b, &[a, httpx], &[a, httpx, web], &app),
        forbid(("two", 2), web, &[a, b], &[a, b, httpx], &app),
    ];
    let beside = [
        forbid(("one", 1), a, &[b, httpx], &[b, httpx], &app),
        forbid(("two", 2), b, &[a], &[a, httpx], &app),
    ];

    for forbids in [below, beside] {
        let frozen = frozen(&graph, &document(&forbids, &[]));

        assert_eq!(frozen.contracts, []);
        let out = |id: &str| (id.to_owned(), "left_out");
        assert_eq!(listed(&frozen), [out("one"), out("two")]);
    }
}
