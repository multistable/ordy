// SPDX-License-Identifier: MIT OR Apache-2.0
//! The smallest inputs of each shape that a frozen file must keep: each frozen, and judged by compat as import-linter 2.15 judges it, with the verdict of its rules, or of the file that it was migrated from, and nothing else listed than what differs (7.2 to 7.4 of `docs/spec/migrate.md`).

use declarations::{Table, Value, read};
use graph::{Graph, Head, InTurn, TOP};
use ordy_compat::{
    Frozen, Given, Options, Report, Verdict, check, check_modules, freeze, migrate_modules, options,
};

use super::declared::{document, forbid_of, listed, table, text, texts, tree};

/// Returns each contract of the file of contracts `text`, judged by compat
/// on `graph`, by its id with its verdict, `kept`, `broken` or `not judged`
/// with why; or, by `file`, why no contract is judged.
pub(super) fn verdicts(graph: &Graph<'_, Head>, text: &str) -> Vec<(String, String)> {
    judged(text, |read| check_modules(graph, read, &InTurn))
}

/// Returns each contract of the file of contracts `text` as [`verdicts`]
/// does, judged on the modules that compat reads in the files of `graph`,
/// whose root is the top.
pub(super) fn read_from_the_top(graph: &Graph<'_, Head>, text: &str) -> Vec<(String, String)> {
    judged(text, |read| check(graph, &[TOP.to_owned()], read, &InTurn))
}

/// Returns each contract of the file of contracts `text`, by its id with
/// its verdict, as `judge` reports them.
fn judged(text: &str, judge: impl Fn(&Options) -> Result<Report, String>) -> Vec<(String, String)> {
    let file = |why: String| vec![("file".to_owned(), why)];
    let read = match options(&Given::Ini(text.to_owned())) {
        Ok(Some(read)) => read,
        Ok(None) => return file("It holds no contract.".to_owned()),
        Err(why) => return file(why),
    };
    match judge(&read) {
        Ok(report) => report
            .contracts
            .iter()
            .map(|checked| {
                let verdict = match &checked.verdict {
                    Verdict::Kept => "kept".to_owned(),
                    Verdict::Broken => "broken".to_owned(),
                    Verdict::NotJudged(why) => format!("not judged: {why}"),
                };
                (checked.id.clone(), verdict)
            })
            .collect(),
        Err(why) => file(why),
    }
}

/// Returns the verdicts of `verdicts`, without their ids.
pub(super) fn alone(verdicts: &[(String, String)]) -> Vec<&str> {
    verdicts
        .iter()
        .map(|(_, verdict)| verdict.as_str())
        .collect()
}

/// Returns the file of contracts `file` migrated on `graph`, and its
/// migration frozen back on it.
#[expect(
    clippy::unwrap_used,
    reason = "a file that a test writes and that does not migrate fails the test, as an assertion does"
)]
pub(super) fn refrozen(graph: &Graph<'_, Head>, file: &str) -> Frozen {
    let migration = migrate_modules(graph, &Given::Ini(file.to_owned())).unwrap();
    freeze(graph, &super::declared(&migration))
}

/// Returns the configuration `document` frozen on `graph`.
#[expect(
    clippy::unwrap_used,
    reason = "a configuration that a test writes and that does not read fails the test, as an assertion does"
)]
pub(super) fn frozen(graph: &Graph<'_, Head>, document: &Table) -> Frozen {
    freeze(graph, &read(document, "ordy.toml").unwrap())
}

/// The settings of a forbid that a contract says as it is: of the root
/// package's files, by import statements, up to `mentioned`, and holding
/// its possible breaches.
pub(super) fn held() -> Vec<(&'static str, Value)> {
    vec![
        ("universe", text("shop")),
        ("mechanisms", texts(&["import statement"])),
        ("possible", text("hold")),
        ("when", text("mentioned")),
    ]
}

/// Returns the aside `name` of the rule `rule`, at `line`, from `from` to `to`, with `more` keys.
pub(super) fn aside(
    (name, line): (&'static str, u32),
    rule: &str,
    (from, to): (&str, &str),
    more: &[(&str, Value)],
) -> (&'static str, Table) {
    let mut entries = vec![("rule", text(rule)), ("from", text(from)), ("to", text(to))];
    entries.extend(more.iter().cloned());
    (name, table(line, &entries))
}

/// An ignored import that hides a route, which a migration writes as an accept of the route's ends, and an accept written by hand whose ends no one import joins, freeze to imports of the graph that cut every route between their ends, and the file is judged as its rules are.
///
/// Scenario: on a package `app` where `a` imports `b`, `b` imports `c` and `x` imports `y`, the contract `it`, from `app.a` to `app.c`, which ignores `app.a -> app.b` as debt, alone and beside the contract `other`, from `app.x` to `app.y`; and on a shop where `a` imports `b` and `d`, `b` imports `c` and `d` imports `e`, the forbids `it`, from `a` to `c`, with an exception from `a` to `b`, and `owed`, from `a` to `e`, with an accept of `a` to `e`.
///
/// Expected behavior:
/// - each migrated file, frozen back, is judged as it was: `it` kept, and `other` broken;
/// - the shop's file keeps both forbids, and lists the accept alone, widened.
#[test]
fn an_accept_whose_ends_no_one_import_joins_is_written_as_the_imports_that_cut_its_routes() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/a.py", "app.a"),
        ("app/b.py", "app.b"),
        ("app/c.py", "app.c"),
        ("app/x.py", "app.x"),
        ("app/y.py", "app.y"),
    ];
    let imports = [
        ("app/a.py", "app/b.py"),
        ("app/b.py", "app/c.py"),
        ("app/x.py", "app/y.py"),
    ];
    let snapshot = tree(&files, &imports);
    let graph = Graph::<Head>::of(&snapshot);
    let session = "[importlinter]\nroot_packages =\n    app\n";
    let it = "[importlinter:contract:it]\nname = it\ntype = forbidden\nsource_modules =\n    app.a\nforbidden_modules =\n    app.c\nignore_imports =\n    # debt: moves later\n    app.a -> app.b\n";
    let other = "[importlinter:contract:other]\nname = other\ntype = forbidden\nsource_modules =\n    app.x\nforbidden_modules =\n    app.y\n";
    let shop = [
        ("shop/__init__.py", "shop"),
        ("shop/a.py", "shop.a"),
        ("shop/b.py", "shop.b"),
        ("shop/c.py", "shop.c"),
        ("shop/d.py", "shop.d"),
        ("shop/e.py", "shop.e"),
    ];
    let pairs = [
        ("shop/a.py", "shop/b.py"),
        ("shop/a.py", "shop/d.py"),
        ("shop/b.py", "shop/c.py"),
        ("shop/d.py", "shop/e.py"),
    ];
    let routed = tree(&shop, &pairs);
    let routed = Graph::<Head>::of(&routed);
    let declared = document(
        &[
            forbid_of("it", 1, ("shop/a.py", "shop/c.py"), &held()),
            forbid_of("owed", 2, ("shop/a.py", "shop/e.py"), &held()),
            aside(
                ("exceptions", 3),
                "it",
                ("shop/a.py", "shop/b.py"),
                &[("why", text("By design."))],
            ),
            aside(
                ("accept", 4),
                "owed",
                ("shop/a.py", "shop/e.py"),
                &[("why", text("Owed.")), ("owner", text("billing"))],
            ),
        ],
        &[],
    );

    for file in [
        format!("{session}\n{it}"),
        format!("{session}\n{it}\n{other}"),
    ] {
        let frozen = refrozen(&graph, &file);
        assert_eq!(
            verdicts(&graph, &frozen.text),
            verdicts(&graph, &file),
            "{}",
            frozen.text
        );
    }
    let frozen = frozen(&routed, &declared);
    let at = |id: &str, verdict: &str| (id.to_owned(), verdict.to_owned());
    assert_eq!(
        verdicts(&routed, &frozen.text),
        [at("it", "kept"), at("owed", "kept")],
        "{}",
        frozen.text
    );
    assert_eq!(listed(&frozen), [("owed".to_owned(), "widened")]);
}

/// An exception whose end is a folder is written by the patterns of its modules that each match an import, so that the file runs and keeps the rule.
///
/// Scenario: on a shop whose package `a` holds `x`, which imports `c`, and `y`, the forbid `it` from the folder `shop/a` to `shop/c.py`, with an exception from the folder `shop/a`, and with one from the glob `shop/a/*.py`, each to `shop/c.py`.
///
/// Expected behavior:
/// - each file keeps `it`, and lists nothing.
#[test]
fn an_exception_over_a_folder_is_written_by_patterns_that_each_match_an_import() {
    let files = [
        ("shop/__init__.py", "shop"),
        ("shop/a/__init__.py", "shop.a"),
        ("shop/a/x.py", "shop.a.x"),
        ("shop/a/y.py", "shop.a.y"),
        ("shop/c.py", "shop.c"),
    ];
    let snapshot = tree(&files, &[("shop/a/x.py", "shop/c.py")]);
    let graph = Graph::<Head>::of(&snapshot);

    for from in ["shop/a", "shop/a/*.py"] {
        let declared = document(
            &[
                forbid_of("it", 1, ("shop/a", "shop/c.py"), &held()),
                aside(
                    ("exceptions", 2),
                    "it",
                    (from, "shop/c.py"),
                    &[("why", text("The old route."))],
                ),
            ],
            &[],
        );
        let frozen = frozen(&graph, &declared);
        assert_eq!(
            verdicts(&graph, &frozen.text),
            [("it".to_owned(), "kept".to_owned())],
            "{from}: {}",
            frozen.text
        );
        assert_eq!(listed(&frozen), [], "{from}");
    }
}

/// An exhaustive `layers` contract with a layer below a folder that no layer names is frozen exhaustive, so that the folder is still found undeclared.
///
/// Scenario: on a package `app.a` of `web.api`, `db` and `other`, the `layers` contract `it` of the container `app.a`, `web.api` above `db`, exhaustive, which ignores `other`, migrated and frozen back.
///
/// Expected behavior:
/// - the file was broken, and the frozen file holds an exhaustive contract and is broken too, each of its contracts judged.
#[test]
fn an_exhaustive_unit_is_frozen_exhaustive() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/a/__init__.py", "app.a"),
        ("app/a/web/__init__.py", "app.a.web"),
        ("app/a/web/api.py", "app.a.web.api"),
        ("app/a/db.py", "app.a.db"),
        ("app/a/other.py", "app.a.other"),
    ];
    let snapshot = tree(&files, &[]);
    let graph = Graph::<Head>::of(&snapshot);
    let file = "[importlinter]\nroot_packages =\n    app\n\n[importlinter:contract:it]\nname = it\ntype = layers\ncontainers =\n    app.a\nlayers =\n    web.api\n    db\nexhaustive = True\nexhaustive_ignores =\n    other\n";

    let frozen = refrozen(&graph, file);

    assert_eq!(alone(&verdicts(&graph, file)), ["broken"]);
    let judged = verdicts(&graph, &frozen.text);
    assert!(
        frozen.text.contains("exhaustive = True\n"),
        "{}",
        frozen.text
    );
    assert!(
        alone(&judged).contains(&"broken")
            && alone(&judged)
                .iter()
                .all(|verdict| ["kept", "broken"].contains(verdict)),
        "{judged:?}\n{}",
        frozen.text
    );
}

/// A glob is written as the modules that it names at the head: by an expression where import-linter's wildcards name them alike, and else one by one.
///
/// Scenario: on a shop of `m`, and of a package `pkg` that imports `requests`, a forbid from `shop/*.py`, which names the shop's own file and `m`, to `ext:requests`; on a shop of `web`, which imports `c`, and of `s.web`, a forbid from `shop/**/web.py`, whose `**` stands for no part too, to `shop/c.py`; and on a shop of `a.web` and of the package `b.web`, whose `x` imports `c`, a forbid from the union of `shop/*/web`, `shop/*/web.py` and what `shop/*/web/*/**` names but `shop/*/web/__init__.py`, as a migration writes `shop.*.web`, to `shop/c.py`.
///
/// Expected behavior:
/// - the first file keeps its forbid, as the rule does, and the second and the third break it, as the rule does;
/// - the third names its sources by the expressions `shop.*.web` and `shop.*.web.**`, not module by module, as the union names those modules alike;
/// - none lists anything.
#[test]
fn a_glob_is_written_as_the_modules_that_it_names_at_the_head() {
    let own = [
        ("shop/__init__.py", "shop"),
        ("shop/m.py", "shop.m"),
        ("shop/pkg/__init__.py", "shop.pkg"),
    ];
    let own = tree(&own, &[("shop/pkg/__init__.py", "ext:requests")]);
    let own = Graph::<Head>::of(&own);
    let deep = [
        ("shop/__init__.py", "shop"),
        ("shop/web.py", "shop.web"),
        ("shop/s/__init__.py", "shop.s"),
        ("shop/s/web.py", "shop.s.web"),
        ("shop/c.py", "shop.c"),
    ];
    let deep = tree(&deep, &[("shop/web.py", "shop/c.py")]);
    let deep = Graph::<Head>::of(&deep);
    let joined = [
        ("shop/__init__.py", "shop"),
        ("shop/a/__init__.py", "shop.a"),
        ("shop/a/web.py", "shop.a.web"),
        ("shop/b/__init__.py", "shop.b"),
        ("shop/b/web/__init__.py", "shop.b.web"),
        ("shop/b/web/x.py", "shop.b.web.x"),
        ("shop/c.py", "shop.c"),
    ];
    let joined = tree(&joined, &[("shop/b/web/x.py", "shop/c.py")]);
    let joined = Graph::<Head>::of(&joined);
    let union = r#""//shop/*/web" union "//shop/*/web.py" union ("//shop/*/web/*/**" except "//shop/*/web/__init__.py")"#;
    let rule = |from: &str, to: &str| document(&[forbid_of("it", 1, (from, to), &held())], &[]);

    for (graph, (from, to), verdict) in [
        (&own, ("shop/*.py", "ext:requests"), "kept"),
        (&deep, ("shop/**/web.py", "shop/c.py"), "broken"),
        (&joined, (union, "shop/c.py"), "broken"),
    ] {
        let frozen = frozen(graph, &rule(from, to));
        assert_eq!(
            verdicts(graph, &frozen.text),
            [("it".to_owned(), verdict.to_owned())],
            "{from}: {}",
            frozen.text
        );
        assert_eq!(listed(&frozen), [], "{from}");
        assert!(
            from != union
                || frozen.text.contains(
                    "source_modules =\n    shop.*.web\n    shop.*.web.**\nforbidden_modules"
                ),
            "{}",
            frozen.text
        );
    }
}

/// The file follows the imports up to `loaded` where more than half of its contracts do, and up to `mentioned` on a tie, and the rules of the others are left out.
///
/// Scenario: on a shop of `a`, `b` and `c`, four forbids of which two follow the imports up to `loaded`; and five, of which three do.
///
/// Expected behavior:
/// - the first file follows them up to `mentioned`, without `exclude_type_checking_imports`, and leaves out the two that follow them up to `loaded`;
/// - the second follows them up to `loaded`, with `exclude_type_checking_imports = True`, and leaves out the two others.
#[test]
fn the_file_follows_the_point_of_more_than_half_of_its_contracts_and_mentioned_on_a_tie() {
    let files = [
        ("shop/__init__.py", "shop"),
        ("shop/a.py", "shop.a"),
        ("shop/b.py", "shop.b"),
        ("shop/c.py", "shop.c"),
    ];
    let snapshot = tree(&files, &[]);
    let graph = Graph::<Head>::of(&snapshot);
    let at = |point: &str| {
        let mut settings = held();
        settings.retain(|(key, _)| *key != "when");
        settings.push(("when", text(point)));
        settings
    };
    let forbids = |points: &[&str]| {
        let tables: Vec<(&'static str, Table)> = points
            .iter()
            .zip(1..)
            .map(|(point, line)| {
                forbid_of(
                    &format!("{point}-{line}"),
                    line,
                    ("shop/a.py", "shop/b.py"),
                    &at(point),
                )
            })
            .collect();
        document(&tables, &[])
    };
    let out = |ids: &[&str]| -> Vec<(String, &'static str)> {
        ids.iter()
            .map(|id| ((*id).to_owned(), "left_out"))
            .collect()
    };

    let tie = frozen(
        &graph,
        &forbids(&["loaded", "mentioned", "loaded", "mentioned"]),
    );
    let most = frozen(
        &graph,
        &forbids(&["loaded", "mentioned", "loaded", "mentioned", "loaded"]),
    );

    let excluded = "exclude_type_checking_imports = True\n";
    assert!(!tie.text.contains(excluded), "{}", tie.text);
    assert_eq!(listed(&tie), out(&["loaded-1", "loaded-3"]));
    assert!(most.text.contains(excluded), "{}", most.text);
    assert_eq!(listed(&most), out(&["mentioned-2", "mentioned-4"]));
}
