// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's questions over a working tree: `ordy why`, `ordy reach`, `ordy dependents` and, in `queried.rs`, `ordy query` of a repository that `git` made, asked from its top and from a folder below it, and, in `revision.rs`, at a revision of its history, read by the engine that the program composes, and following the edges by a string and by a declaration, into libraries too in `called.rs`; a selector that a question cannot read, refused in the program's words, and, in `unread.rs`, cut within the line's bound; and the reach of tests that import their helpers by bare names, held to what pytest ran, and of programs that load modules by calls that name them, held to what `CPython` loaded.

use std::path::Path;

use formats::Outcome;

use crate::profile::{fresh, placed, ran};

mod called;
mod looped;
mod queried;
mod ran;
mod revision;
mod unread;

/// The files of the shop, each with its text: a project's `pyproject.toml`; a package `shop` whose `cart.py` imports the package `httpx`, which the codebase does not hold; `app.py`, which imports `shop.cart`; and a test, which imports `app`.
const SHOP: [(&str, &str); 5] = [
    ("pyproject.toml", "[project]\nname = \"shop\"\n"),
    ("shop/__init__.py", ""),
    ("shop/cart.py", "import httpx\n"),
    ("app.py", "import shop.cart\n"),
    ("tests/test_app.py", "import app\n"),
];

/// Returns what the program answers to `words` in `folder`, as the user whose home is `home`: the output of its one line, or what it printed where it printed none; and its exit status.
///
/// # Errors
///
/// Where the program cannot be started.
fn asked(
    words: &[&str],
    folder: &Path,
    home: &Path,
) -> std::io::Result<(Result<formats::Output, String>, Option<i32>)> {
    let printed = ran(env!("CARGO_BIN_EXE_ordy"), words, folder, &[("HOME", home)])?;
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line);
    Ok((output, printed.status.code()))
}

/// Returns the reason of the refusal that `output` carries, or nothing for a result.
fn reason(output: &formats::Output) -> Option<String> {
    match output.outcome() {
        Outcome::Result { .. } => None,
        Outcome::Refusal { refusal, .. } => Some(refusal.reason().to_owned()),
    }
}

/// Returns the result that `output` carries under `key`, written out, or nothing for a refusal.
fn field(output: &formats::Output, key: &str) -> Option<String> {
    match output.outcome() {
        Outcome::Result { result, .. } => result.get(key).map(ToString::to_string),
        Outcome::Refusal { .. } => None,
    }
}

/// Returns the members of the list `list` of the result that `output` carries, each as its `key` and its certainty, one space apart, in the list's order.
fn listed(output: &formats::Output, list: &str, key: &str) -> Vec<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return Vec::new();
    };
    result
        .get(list)
        .and_then(|listed| listed.get("members"))
        .and_then(|members| members.as_array().cloned())
        .into_iter()
        .flatten()
        .map(|member| {
            let text = |key: &str| {
                let text = member
                    .get(key)
                    .and_then(|text| text.as_str().map(str::to_owned));
                text.unwrap_or_default()
            };
            format!("{} {}", text(key), text("certainty"))
        })
        .collect()
}

/// The program answers each question of the working tree of a repository, from its top and from a folder below it, where relative paths are read from that folder.
///
/// Scenario: in a folder of its own, `git init` makes a repository that holds the shop's five files, none of them recorded. The program is run as the user whose home the test made: at the top, asked `why app.py --to ext:httpx` and `why app.py --to nope.py`; then in the folder `shop`, asked `reach cart.py`, `reach ../app.py --when at-import` and `dependents //shop/cart.py --only kind:source`.
///
/// Expected behavior:
/// - the repository is made;
/// - the chain from `app.py` to `httpx` is certain, at import, by two hops: `app.py` line 1 to `shop/cart.py`, and `shop/cart.py` line 1 to `ext:httpx`, each by an import statement, and exits `0`;
/// - `nope.py` names no file, and is refused `names_nothing`, exiting `6`;
/// - from `shop`, `cart.py` is read as `//shop/cart.py`, whose reach holds `shop/cart.py` and the package `httpx`, each certain, and exits `0`;
/// - from `shop`, `../app.py` climbs to `//app.py`, whose reach at import holds `app.py`, `shop/cart.py` and `httpx`, each certain;
/// - the source files that can load `shop/cart.py` are `app.py` and `shop/cart.py`, each certain: the test is dropped by `--only kind:source`.
#[test]
fn the_program_answers_each_question_from_the_top_and_from_a_folder_below_it() {
    let (top, home) = fresh("questions-shop").unwrap();
    for (path, text) in SHOP {
        placed(&top, path, text).unwrap();
    }
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let below = top.join("shop");

    let (chain, chained) = asked(&["why", "app.py", "--to", "ext:httpx"], &top, &home).unwrap();
    let (nothing, refused) = asked(&["why", "app.py", "--to", "nope.py"], &top, &home).unwrap();
    let (cart, carted) = asked(&["reach", "cart.py"], &below, &home).unwrap();
    let (app, _) = asked(
        &["reach", "../app.py", "--when", "at-import"],
        &below,
        &home,
    )
    .unwrap();
    let (sources, _) = asked(
        &["dependents", "//shop/cart.py", "--only", "kind:source"],
        &below,
        &home,
    )
    .unwrap();

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let (chain, nothing) = (chain.unwrap(), nothing.unwrap());
    let (cart, app, sources) = (cart.unwrap(), app.unwrap(), sources.unwrap());
    assert_eq!(chained, Some(0));
    assert_eq!(
        field(&chain, "witness").as_deref(),
        Some(
            r#"{"certainty":"certain","weakest":"at import","start":"app.py","end":"ext:httpx","hops":[{"file":"app.py","line":1,"imports":"shop/cart.py","edge":"certain","when":"at import","mechanism":"import statement"},{"file":"shop/cart.py","line":1,"imports":"ext:httpx","edge":"certain","when":"at import","mechanism":"import statement"}]}"#
        )
    );
    assert_eq!(
        (reason(&nothing).as_deref(), refused),
        (Some("names_nothing"), Some(6))
    );
    assert_eq!(carted, Some(0));
    assert_eq!(
        field(&cart, "selector").as_deref(),
        Some(r#""reach(//shop/cart.py)""#)
    );
    assert_eq!(listed(&cart, "files", "path"), ["shop/cart.py certain"]);
    assert_eq!(listed(&cart, "packages", "name"), ["httpx certain"]);
    assert_eq!(
        field(&app, "selector").as_deref(),
        Some(r#""reach(//app.py, when=at-import)""#)
    );
    let files = listed(&app, "files", "path");
    assert!(files.contains(&"app.py certain".to_owned()), "{files:?}");
    assert!(
        files.contains(&"shop/cart.py certain".to_owned()),
        "{files:?}"
    );
    assert_eq!(listed(&app, "packages", "name"), ["httpx certain"]);
    assert_eq!(
        listed(&sources, "files", "path"),
        ["app.py certain", "shop/cart.py certain"]
    );
}

/// The files of a shop whose loads a string and a declaration alone give: `app.py` names `shop.plugins.a` in a string that it imports by `importlib`, and `shop/run.py` declares that a call of its loads `shop.cart`.
pub(super) const LOADED: [(&str, &str); 6] = [
    ("pyproject.toml", "[project]\nname = \"shop\"\n"),
    ("shop/__init__.py", ""),
    ("shop/cart.py", ""),
    ("shop/plugins/__init__.py", ""),
    ("shop/plugins/a.py", ""),
    (
        "app.py",
        "import importlib\n\nimportlib.import_module(\"shop.plugins.a\")\n",
    ),
];

/// A question whose selector the program cannot read is refused with the program's own words whole, and the word of the caller's that they quote cut by its first 48 characters (8.3 of `docs/spec/output.md`).
///
/// Scenario: a repository of the shop is asked `ordy why 'abcdefghijklmnopqrstuvwxyzabcdefghij(shop)' --to app.py`, whose call is no word that a selector knows, and then the same with a word of 60 characters.
///
/// Expected behavior:
/// - each is refused `invalid_selector`;
/// - the first `why` is printed whole: it ends with the last call known, `siblings`, and holds no `…`;
/// - the second quotes its word by its first 48 characters and `…`, and ends as the first.
#[test]
fn a_selector_that_a_question_cannot_read_is_refused_in_the_program_s_words_whole() {
    let (top, home) = fresh("questions-unread").unwrap();
    for (path, text) in SHOP {
        placed(&top, path, text).unwrap();
    }
    ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let short = "abcdefghijklmnopqrstuvwxyzabcdefghij";
    let long = "abcdefghij".repeat(6);

    let whys: Vec<(Option<String>, String)> = [short, long.as_str()]
        .into_iter()
        .map(|word| {
            let asked_of = format!("{word}(shop)");
            let (output, _) = asked(&["why", &asked_of, "--to", "app.py"], &top, &home).unwrap();
            let output = output.unwrap();
            let why = match output.outcome() {
                Outcome::Refusal { refusal, .. } => refusal
                    .details()
                    .get("why")
                    .and_then(|why| why.as_str())
                    .unwrap_or_default()
                    .to_owned(),
                Outcome::Result { .. } => String::new(),
            };
            (reason(&output), why)
        })
        .collect();

    let cut = format!("`{}…`", long.chars().take(48).collect::<String>());
    for (reason, why) in &whys {
        assert_eq!(reason.as_deref(), Some("invalid_selector"), "{why}");
        assert!(why.ends_with("`siblings`."), "{why}");
    }
    assert!(whys[0].1.contains(&format!("`{short}`")), "{}", whys[0].1);
    assert!(!whys[0].1.contains('…'), "{}", whys[0].1);
    assert!(whys[1].1.contains(&cut), "{}", whys[1].1);
}

/// The questions follow the edges by a string and by a declaration, which the default rules and the compatible reading leave out.
///
/// Scenario: in a folder of its own, `git init` makes a repository that holds `LOADED` and `shop/run.py`, which imports `importlib` and calls it on line 4 with a name that it declares, `# ordy: loads(shop.cart)`. The program is asked `why app.py --to shop/plugins/a.py`, `reach app.py` and `dependents shop/cart.py`.
///
/// Expected behavior:
/// - the chain from `app.py` to `shop/plugins/a.py` is possible, at import, by one hop from `app.py` line 3 by `string`;
/// - the reach of `app.py` holds `shop/plugins/a.py`, possible, beside itself;
/// - the dependents of `shop/cart.py` are itself and `shop/run.py`, each certain.
#[test]
fn the_questions_follow_the_edges_by_a_string_and_by_a_declaration() {
    let (top, home) = fresh("questions-strings").unwrap();
    for (path, text) in LOADED {
        placed(&top, path, text).unwrap();
    }
    let run = "import importlib\n\n\nimportlib.import_module(NAME)  # ordy: loads(shop.cart)\n";
    placed(&top, "shop/run.py", run).unwrap();
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();

    let (chain, _) = asked(&["why", "app.py", "--to", "shop/plugins/a.py"], &top, &home).unwrap();
    let (reach, _) = asked(&["reach", "app.py"], &top, &home).unwrap();
    let (dependents, _) = asked(&["dependents", "shop/cart.py"], &top, &home).unwrap();

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let (chain, reach, dependents) = (chain.unwrap(), reach.unwrap(), dependents.unwrap());
    assert_eq!(
        field(&chain, "witness").as_deref(),
        Some(
            r#"{"certainty":"possible","weakest":"at import","start":"app.py","end":"shop/plugins/a.py","hops":[{"file":"app.py","line":3,"imports":"shop/plugins/a.py","edge":"possible","when":"at import","mechanism":"string"}]}"#
        )
    );
    let files = listed(&reach, "files", "path");
    assert!(
        files.contains(&"shop/plugins/a.py possible".to_owned()),
        "{files:?}"
    );
    assert_eq!(
        listed(&dependents, "files", "path"),
        ["shop/cart.py certain", "shop/run.py certain"]
    );
}

/// The files of a project whose tests import their helpers by bare names, each with its text: a package `app` at the top, a conftest at the top, the folder `tests` with no `__init__.py`, whose conftest, helpers and package of tests `pkg` stand beside its test, and the folder `other/tests` with no `__init__.py`, whose own `helpers.py` bears the same name as the first's.
const BARE: [(&str, &str); 14] = [
    ("pyproject.toml", "[project]\nname = \"app\"\n"),
    ("app/__init__.py", ""),
    ("app/core.py", ""),
    ("conftest.py", ""),
    ("tests/conftest.py", ""),
    ("tests/helpers.py", "import fakes\n"),
    ("tests/fakes.py", ""),
    ("tests/test_a.py", "import helpers\nimport app.core\n"),
    ("tests/pkg/__init__.py", ""),
    ("tests/pkg/data.py", ""),
    ("tests/pkg/test_b.py", "import helpers\nimport pkg.data\n"),
    ("other/tests/conftest.py", ""),
    ("other/tests/helpers.py", ""),
    ("other/tests/test_c.py", "import helpers\n"),
];

/// The reach of each test that imports a helper by its bare name holds as certain each file that pytest loaded when it ran that test alone, and as possible the files of another basedir that bear the helper's name, which a run of every test loaded in its place.
///
/// Scenario: the files of `BARE` are each written with a first line that appends the file's own path to a log when Python loads it, and each test with a test that passes, and pytest 9.2.0 is run on them, offline, under `python3 -I -B`, with plugin autoload off and its default import mode, `prepend`: on each test alone, on every test, and on `tests` before `other/tests`. Run alone, `tests/test_a.py` loaded `conftest.py`, `tests/conftest.py`, `tests/helpers.py`, `tests/fakes.py` and the files of `app`; `tests/pkg/test_b.py` loaded the two conftests, `tests/helpers.py`, `tests/fakes.py`, `tests/pkg/__init__.py` and `tests/pkg/data.py`; and `other/tests/test_c.py` loaded `conftest.py`, `other/tests/conftest.py` and `other/tests/helpers.py`. Run on every test, pytest took `other/tests` first, and `tests/helpers.py` and `tests/fakes.py` were never loaded, since both tests of `tests` took `helpers` from `other/tests`; run on `tests` first, `other/tests/helpers.py` was never loaded. In a folder of its own, `git init` makes a repository of the files as `BARE` writes them, and the program is asked `reach` of each test.
///
/// Expected behavior:
/// - the repository is made;
/// - the reach of each test holds as certain the test and each file that its run alone loaded, and nothing else;
/// - it holds as possible the helper of the other folder of tests, which a run of every test in one order loaded under the name `helpers` (2.80 of `docs/spec/graph.md`), and what that helper imports, for `other/tests/test_c.py` the helper of `tests` and `tests/fakes.py`; and not the conftest of that folder, which pytest loads only for the test modules and conftests beneath it (2.64), and which no helper's import reaches.
#[test]
fn the_reach_of_a_test_that_imports_a_helper_by_its_bare_name_is_what_pytest_ran() {
    let (top, home) = fresh("questions-bare").unwrap();
    for (path, text) in BARE {
        placed(&top, path, text).unwrap();
    }
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();

    let reach = |test: &str| {
        let (output, _) = asked(&["reach", &format!("//{test}")], &top, &home).unwrap();
        listed(&output.unwrap(), "files", "path")
    };

    assert!(made.status.success());
    let ran = [
        (
            "tests/test_a.py",
            vec![
                "app/__init__.py certain",
                "app/core.py certain",
                "conftest.py certain",
                "other/tests/helpers.py possible",
                "tests/conftest.py certain",
                "tests/fakes.py certain",
                "tests/helpers.py certain",
                "tests/test_a.py certain",
            ],
        ),
        (
            "tests/pkg/test_b.py",
            vec![
                "conftest.py certain",
                "other/tests/helpers.py possible",
                "tests/conftest.py certain",
                "tests/fakes.py certain",
                "tests/helpers.py certain",
                "tests/pkg/__init__.py certain",
                "tests/pkg/data.py certain",
                "tests/pkg/test_b.py certain",
            ],
        ),
        (
            "other/tests/test_c.py",
            vec![
                "conftest.py certain",
                "other/tests/conftest.py certain",
                "other/tests/helpers.py certain",
                "other/tests/test_c.py certain",
                "tests/fakes.py possible",
                "tests/helpers.py possible",
            ],
        ),
    ];
    for (test, files) in ran {
        assert_eq!(reach(test), files, "{test}");
    }
}

/// The files of a package of plugins and a module of models, beside six programs, each loading them by one call that names modules.
const CALLED: [(&str, &str); 13] = [
    ("app/__init__.py", ""),
    ("app/models.py", "class Thing:\n    pass\n"),
    ("app/plugins/__init__.py", ""),
    ("app/plugins/csv.py", ""),
    ("app/plugins/deep/__init__.py", ""),
    ("app/plugins/deep/json.py", ""),
    ("helpers.py", ""),
    (
        "run_walk.py",
        "import pkgutil\nimport app.plugins as plugins\n\nfor found in pkgutil.walk_packages(plugins.__path__, plugins.__name__ + \".\"):\n    __import__(found.name)\n",
    ),
    (
        "run_import.py",
        "import importlib\n\nimportlib.import_module(\"helpers\")\n",
    ),
    (
        "run_patch.py",
        "from unittest import mock\n\nwith mock.patch(\"app.models.Thing\"):\n    pass\n",
    ),
    (
        "run_resolve.py",
        "import pkgutil\n\npkgutil.resolve_name(\"app.models:Thing\")\n",
    ),
    (
        "run_dunder.py",
        "__import__(\"app.plugins\", fromlist=[\"csv\"])\n",
    ),
    (
        "run_spec.py",
        "import importlib.util\n\nimportlib.util.find_spec(\"app.plugins.csv\")\n",
    ),
];

/// The reach of each program that loads modules by a call that names them holds each file that `CPython` loaded when it ran, and, where the call's argument is read wider than the run takes it, the files that it may load.
///
/// Scenario: the files of `CALLED` are written, and each program is imported alone by `CPython` 3.15.2, offline, under `python3 -I -B` with the top of the files first on its path; the files that each import added to `sys.modules` are listed. `run_walk.py` loaded `app/__init__.py`, `app/plugins/__init__.py`, `app/plugins/csv.py`, `app/plugins/deep/__init__.py` and `app/plugins/deep/json.py`; `run_import.py` loaded `helpers.py`; `run_patch.py` and `run_resolve.py` each loaded `app/__init__.py` and `app/models.py`; `run_dunder.py` loaded `app/__init__.py`, `app/plugins/__init__.py` and `app/plugins/csv.py`; and `run_spec.py` loaded `app/__init__.py` and `app/plugins/__init__.py`, and found `app/plugins/csv.py` without running it. In a folder of its own, `git init` makes a repository of the files, and the program is asked `reach` of each program.
///
/// Expected behavior:
/// - the repository is made;
/// - the reach of `run_walk.py`, `run_import.py`, `run_patch.py` and `run_resolve.py` is exactly the program and each file that its run loaded, those that only the call names as possible;
/// - the reach of `run_dunder.py` holds what its run loaded and, as possible, every file under `app/plugins`, since the names of its list are not read; and that of `run_spec.py` what its run loaded and, as possible, `app/plugins/csv.py`, which it found.
#[test]
fn the_reach_of_a_call_that_names_modules_holds_what_cpython_loaded() {
    let (top, home) = fresh("questions-called").unwrap();
    for (path, text) in CALLED {
        placed(&top, path, text).unwrap();
    }
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();

    let reach = |program: &str| {
        let (output, _) = asked(&["reach", &format!("//{program}")], &top, &home).unwrap();
        listed(&output.unwrap(), "files", "path")
    };

    assert!(made.status.success());
    let plugins = [
        "app/__init__.py possible",
        "app/plugins/__init__.py possible",
        "app/plugins/csv.py possible",
        "app/plugins/deep/__init__.py possible",
        "app/plugins/deep/json.py possible",
    ];
    let ran = [
        (
            "run_walk.py",
            vec![
                "app/__init__.py certain",
                "app/plugins/__init__.py certain",
                "app/plugins/csv.py possible",
                "app/plugins/deep/__init__.py possible",
                "app/plugins/deep/json.py possible",
                "run_walk.py certain",
            ],
        ),
        (
            "run_import.py",
            vec!["helpers.py possible", "run_import.py certain"],
        ),
        (
            "run_patch.py",
            vec![
                "app/__init__.py possible",
                "app/models.py possible",
                "run_patch.py certain",
            ],
        ),
        (
            "run_resolve.py",
            vec![
                "app/__init__.py possible",
                "app/models.py possible",
                "run_resolve.py certain",
            ],
        ),
        (
            "run_dunder.py",
            plugins
                .iter()
                .copied()
                .chain(["run_dunder.py certain"])
                .collect(),
        ),
        (
            "run_spec.py",
            vec![
                "app/__init__.py possible",
                "app/plugins/__init__.py possible",
                "app/plugins/csv.py possible",
                "run_spec.py certain",
            ],
        ),
    ];
    for (program, files) in ran {
        assert_eq!(reach(program), files, "{program}");
    }
}
