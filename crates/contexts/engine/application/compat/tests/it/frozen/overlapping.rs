// SPDX-License-Identifier: MIT OR Apache-2.0
//! What import-linter would not judge as a rule is, held at the pairs that it skips and the files that it reads: a forbid whose two sets overlap, frozen so that each pair that it judges is judged, and what judges none, left out; and a unit's layers and levels, listed widened for the test files (7.2 and 7.3 of `docs/spec/migrate.md`).

use declarations::Value;
use graph::{Graph, Head};
use ordy_compat::Frozen;

use super::declared::{document, forbid_of, listed, table, text, texts, tree};
use super::judged::{frozen, held, verdicts};

/// The files of `app`, of three packages and a module, and of `tools`, of a module; and one that import-linter does not read, in a folder with no `__init__.py`.
const FILES: [(&str, &str); 13] = [
    ("app/__init__.py", "app"),
    ("app/core/__init__.py", "app.core"),
    ("app/core/a.py", "app.core.a"),
    ("app/core/c.py", "app.core.c"),
    ("app/data/x.py", "app.data.x"),
    ("app/legacy/__init__.py", "app.legacy"),
    ("app/legacy/x.py", "app.legacy.x"),
    ("app/legacy/y.py", "app.legacy.y"),
    ("app/m.py", "app.m"),
    ("app/web/__init__.py", "app.web"),
    ("app/web/b.py", "app.web.b"),
    ("tools/__init__.py", "tools"),
    ("tools/c.py", "tools.c"),
];

/// Returns the forbid `it` from `from` to `to`, of the universe of `app` and `tools`, direct where `direct` says so, frozen on the tree of `imports`, with the verdict of its one contract, or why none is judged.
fn judged(
    imports: &[(&str, &str)],
    (from, to): (&str, &str),
    direct: Option<Value>,
) -> (Frozen, String) {
    let snapshot = tree(&FILES, imports);
    let graph = Graph::<Head>::of(&snapshot);
    let mut settings = held();
    settings.retain(|(key, _)| *key != "universe");
    settings.push(("universe", text("//app union //tools")));
    settings.extend(direct.map(|direct| ("direct", direct)));
    let rule = document(&[forbid_of("it", 1, (from, to), &settings)], &[]);
    let frozen = frozen(&graph, &rule);
    let verdict = verdicts(&graph, &frozen.text)
        .into_iter()
        .map(|(_, verdict)| verdict)
        .collect::<Vec<_>>()
        .join(", ");
    (frozen, verdict)
}

/// A forbid whose two sets overlap, as "`core` imports nothing else of the app" does, is frozen to a contract that judges each pair of modules that it judges and no other, though import-linter skips a pair of which one module holds the other.
///
/// Scenario: on `app`, of `core`, `legacy`, `web` and `m`, and `tools`, of `c`, with one import or two a case: from `core` to the rest of `app`, and from the rest to `web`; from `app` less `legacy` and `tools.c` to those two, each reaching and direct; from both packages less `legacy` to `legacy` less `legacy.x`, and from both less `legacy` and all of `core` but `core.a` to `legacy`, each direct; from the own file of `core` to the rest; from `core` less `core.c` to the own file of `app`; from `core` and `web` less `core` to `core.a`; and from `app` less `legacy` to `legacy` and an external package.
///
/// Expected behavior:
/// - each contract is broken where an import joins the rule's two sets, and kept where one joins files that the rule leaves out, as `legacy` to `tools.c` or `core.c` to `app`;
/// - none is listed but each one of whose sets holds `app/data`, of which import-linter reads no file: narrowed.
#[test]
fn a_forbid_whose_sets_overlap_is_judged_on_each_pair_that_it_judges() {
    let core = ("//app/core", "//app except //app/core");
    let web = ("//app except //app/web", "//app/web");
    let parted = (
        "//app except (//app/legacy union //tools/c.py)",
        "//app/legacy union //tools/c.py",
    );
    let own = ("//app/core/__init__.py", "//app except //app/core");
    let less = ("//app/core except //app/core/c.py", "//app/__init__.py");
    let none = (
        "(//app/core union //app/web) except //app/core",
        "//app/core/a.py",
    );
    let outward = (
        "//app except //app/legacy",
        "//app/legacy union ext:requests",
    );
    let (core_a, web_b) = ("app/core/a.py", "app/web/b.py");
    let (legacy, tools) = ("app/legacy/x.py", "tools/c.py");
    let reaching = [
        (core, vec![(core_a, web_b)], "broken"),
        (
            core,
            vec![(web_b, core_a), (core_a, "app/core/c.py")],
            "kept",
        ),
        (web, vec![(core_a, web_b)], "broken"),
        (web, vec![(web_b, core_a)], "kept"),
        (parted, vec![(legacy, tools)], "kept"),
        (parted, vec![("app/m.py", tools)], "broken"),
        (parted, vec![("app/m.py", legacy)], "broken"),
        (own, vec![("app/core/__init__.py", core_a)], "kept"),
        (own, vec![("app/core/__init__.py", web_b)], "broken"),
        (less, vec![("app/core/c.py", "app/__init__.py")], "kept"),
        (less, vec![(core_a, "app/__init__.py")], "broken"),
        (none, vec![("app/core/c.py", core_a)], "kept"),
        (none, vec![(web_b, core_a)], "broken"),
        (outward, vec![(legacy, "ext:requests")], "kept"),
        (outward, vec![("app/m.py", "ext:requests")], "broken"),
    ];
    for (sets, imports, verdict) in reaching {
        let (frozen, found) = judged(&imports, sets, None);
        assert_eq!(found, verdict, "{sets:?} {imports:?}: {}", frozen.text);
        let unread = [sets.0, sets.1]
            .iter()
            .any(|set| set.starts_with("//app except"));
        let wanted = unread.then(|| ("it".to_owned(), "narrowed"));
        assert!(listed(&frozen).into_iter().eq(wanted), "{sets:?}");
    }
    let guarded = (
        "(//app union //tools) except //app/legacy",
        "//app/legacy except //app/legacy/x.py",
    );
    let allowing = (
        "(//app union //tools) except (//app/legacy union (//app/core except //app/core/a.py))",
        "//app/legacy",
    );
    for (sets, imports, verdict) in [
        (parted, (legacy, tools), "kept"),
        (parted, ("app/m.py", tools), "broken"),
        (parted, ("app/m.py", legacy), "broken"),
        (guarded, ("app/m.py", legacy), "kept"),
        (guarded, ("app/m.py", "app/legacy/y.py"), "broken"),
        (allowing, ("app/core/c.py", legacy), "kept"),
        (allowing, (core_a, legacy), "broken"),
    ] {
        let (frozen, found) = judged(&[imports], sets, Some(Value::Boolean(true)));
        assert_eq!(found, verdict, "{sets:?} {imports:?}: {}", frozen.text);
        let unread = [("it".to_owned(), "narrowed")];
        assert_eq!(listed(&frozen), unread, "{sets:?} {imports:?}");
    }
}

/// The contract of a forbid whose sets overlap names the modules that import-linter reads, each alone, since it refuses the whole file for a source module that it does not read; and one to a folder of which it reads no file names that folder's modules, which it passes over, since it refuses the file for a contract with none.
///
/// Scenario: on an `app` whose folder `data` has no `__init__.py`, so that import-linter reads no file of it, from the rest of `app` to `core`, and from the own file of `app` to `data`.
///
/// Expected behavior:
/// - the first contract names `app`, `app.m` and the modules of `legacy` and `web`, with `as_packages = False`, and no module of `data`;
/// - the second names `app.data.x` as a forbidden module.
#[test]
fn a_set_written_module_by_module_names_those_that_import_linter_reads() {
    let (frozen, _) = judged(&[], ("//app except //app/core", "//app/core"), None);

    assert!(
        frozen.text.contains("source_modules =\n    app\n    app.legacy\n    app.legacy.x\n    app.legacy.y\n    app.m\n    app.web\n    app.web.b\nforbidden_modules =\n    app.core\n    app.core.a\n    app.core.c\nas_packages = False\n"),
        "{}",
        frozen.text
    );
    let (unread, _) = judged(&[], ("//app/__init__.py", "//app/data"), None);
    assert!(
        unread.text.contains("source_modules =\n    app\nforbidden_modules =\n    app.data\n    app.data.x\nas_packages = False\n"),
        "{}",
        unread.text
    );
}

/// A forbid whose two sets share a file is broken by that file alone, by a route of no import, which import-linter does not judge: its other pairs are judged and it is listed narrowed, but where its breaches are direct imports alone; and a forbid of which import-linter would judge no pair is left out, one that keeps a file from itself alone or whose members it does not read, or that has none.
///
/// Scenario: from `//app/*`, which names every file of `app`, to `legacy`, where `web.b` imports `legacy.x`, and where one file of `legacy` imports another, each reaching and direct; from `m` to itself and an external package; from `m` to `m`; from `data`, of no `__init__.py`, to itself and an external package; and from `web` less `app`, which is no file, to `core`.
///
/// Expected behavior:
/// - the first four are broken, each listed narrowed for `app/data`, of which import-linter reads no file, and once more where they are not direct;
/// - the one from `m` to itself and an external package that it imports is broken, by that import;
/// - the last three are left out, and no contract is written.
#[test]
fn a_forbid_whose_sets_share_a_file_is_listed_and_one_of_a_file_and_itself_is_left_out() {
    let every = ("//app/*", "//app/legacy");
    for import in [
        ("app/web/b.py", "app/legacy/x.py"),
        ("app/legacy/y.py", "app/legacy/x.py"),
    ] {
        let (reaching, found) = judged(&[import], every, None);
        assert_eq!(found, "broken", "{}", reaching.text);
        let narrowed = ("it".to_owned(), "narrowed");
        assert_eq!(listed(&reaching), [narrowed.clone(), narrowed.clone()]);
        let (direct, found) = judged(&[import], every, Some(Value::Boolean(true)));
        assert_eq!(found, "broken", "{}", direct.text);
        assert_eq!(listed(&direct), [narrowed]);
    }

    let outward = [("app/m.py", "ext:requests")];
    let beyond = ("//app/m.py", "//app/m.py union ext:requests");
    let (direct, found) = judged(&outward, beyond, Some(Value::Boolean(true)));
    assert_eq!(found, "broken", "{}", direct.text);
    for sets in [
        ("//app/m.py", "//app/m.py"),
        ("//app/data", "//app/data union ext:requests"),
        ("//app/web except //app", "//app/core"),
    ] {
        let (unjudged, _) = judged(&outward, sets, None);
        assert_eq!(unjudged.contracts, [], "{}", unjudged.text);
        assert_eq!(listed(&unjudged), [("it".to_owned(), "left_out")]);
    }
}

/// A file that a glob takes out of a folder is judged with the folder that holds it, so the rule is listed widened, whatever the glob's form.
///
/// Scenario: from `m` to `legacy` less `//app/*/x.py`, less `//app/legacy/x*.py`, whose `*` is a run of a part's characters, and less `//app/legacy/**/x.py`, whose `**` is no part, where `m` imports `legacy.x`.
///
/// Expected behavior:
/// - each contract is broken, though the rule leaves `legacy.x` out, and the rule is listed widened.
#[test]
fn a_file_that_a_glob_takes_out_of_a_folder_is_listed_widened() {
    for out in ["//app/*/x.py", "//app/legacy/x*.py", "//app/legacy/**/x.py"] {
        let sets = ("//app/m.py", &*format!("//app/legacy except {out}"));
        let (frozen, found) = judged(&[("app/m.py", "app/legacy/x.py")], sets, None);

        assert_eq!(found, "broken", "{out}: {}", frozen.text);
        assert_eq!(listed(&frozen), [("it".to_owned(), "widened")], "{out}");
    }
}

/// A unit's layers and its match's levels judge source files alone, so that their contracts, which judge the test files of the root packages too, are listed widened, as a forbid with no universe is; a unit that is exhaustive alone judges no import, and is not.
///
/// Scenario: the open unit `app` of the layers `web` above `core`; the units of `//app/*` of the levels `web` above `core`; and the unit `app`, exhaustive but for its five children.
///
/// Expected behavior:
/// - the first two are listed widened, each once, for the test files;
/// - the third is not listed.
#[test]
fn a_unit_s_layers_and_levels_are_listed_widened_for_the_test_files() {
    let snapshot = tree(&FILES, &[]);
    let graph = Graph::<Head>::of(&snapshot);
    let statements = |key: &str| Value::Table(table(1, &[(key, texts(&["import statement"]))]));
    let unit = |of: &str, more: &[(&str, Value)]| {
        let mut entries = vec![
            ("match", text(of)),
            ("open", Value::Boolean(true)),
            ("possible", text("hold")),
        ];
        entries.extend(more.iter().cloned());
        frozen(&graph, &document(&[("units", table(1, &entries))], &[]))
    };

    let ranked = texts(&["web", "core"]);
    let layers = [
        ("layers", ranked.clone()),
        ("mechanisms", statements("layers")),
    ];
    let levels = [("levels", ranked), ("mechanisms", statements("levels"))];
    let except = texts(&["core", "data", "legacy", "m", "web"]);
    let whole = Value::Table(table(1, &[("except", except)]));

    for frozen in [unit("//app", &layers), unit("//app/*", &levels)] {
        let whys: Vec<&str> = frozen
            .listed
            .iter()
            .map(|listed| listed.why.as_str())
            .collect();
        assert!(
            matches!(whys.as_slice(), [why] if why.contains("judges the test files")),
            "{whys:?}"
        );
        assert!(listed(&frozen).iter().all(|(_, how)| *how == "widened"));
    }
    assert_eq!(listed(&unit("//app", &[("exhaustive", whole)])), []);
}
