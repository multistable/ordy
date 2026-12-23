// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots that the program reads a repository under: a project's folder and then its `src`, inferred, so that a package imported through `src`, a package beside `src` and a file beside it that imports a folder there each bear their names (1.18 of `docs/spec/graph.md`), and a name that both hold is read on either order of the pair, and a forbid into files that bear none, which nothing that the rule follows comes into, a finding of the declarations (12.12 of `docs/spec/rules.md`); in `roots/given.rs`, the key `roots` of the configuration, which gives them, read by every command that builds a graph, and refused at its line where it is at fault (section 5 of `docs/spec/documents.md`); in `roots/based.rs`, the roots that a check reads its base under (2.9 of `docs/spec/check.md`).

use std::path::{Path, PathBuf};

use formats::{Outcome, RootSource};
use serde_json::Value;

use super::repository;
use crate::checked::recorded;
use crate::lines::{committed, git};
use crate::profile::{fresh, placed, profiled, ran};

mod based;
mod given;

/// Returns what the program answers to `words` in `folder`, as the user whose home is `home`: the result or the refusal of its one line, as JSON, or what it printed where it printed none; and its exit status.
///
/// # Errors
///
/// Where the program cannot be started.
fn told(
    words: &[&str],
    folder: &Path,
    home: &Path,
) -> std::io::Result<(Result<Value, String>, Option<i32>)> {
    let printed = ran(env!("CARGO_BIN_EXE_ordy"), words, folder, &[("HOME", home)])?;
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone());
    let value = output.map(|output| match output.outcome() {
        Outcome::Result { result, .. } => result.clone(),
        Outcome::Refusal { refusal, .. } => serde_json::json!({
            "refused": refusal.reason(),
            "details": refusal.details(),
        }),
    });
    Ok((value, printed.status.code()))
}

/// Returns the paths of the files that the answer `told` lists, in its order: none where it lists none or is refused.
fn paths_of(told: &Result<Value, String>) -> Vec<String> {
    let members = told
        .as_ref()
        .ok()
        .and_then(|result| result.pointer("/files/members")?.as_array().cloned());
    members
        .into_iter()
        .flatten()
        .filter_map(|member| member.get("path")?.as_str().map(str::to_owned))
        .collect()
}

/// The reason that an answer is refused for, its `details.file` and its `details.line`, where it is refused.
type Refused = Option<(String, String, u64)>;

/// Returns the reason that `told` is refused for, its `details.file` and its `details.line`, where it is refused.
fn refused(told: &Result<Value, String>) -> Refused {
    let refusal = told.as_ref().ok()?;
    let reason = refusal.get("refused")?.as_str()?.to_owned();
    let file = refusal.pointer("/details/file").and_then(Value::as_str);
    let line = refusal.pointer("/details/line").and_then(Value::as_str);
    let line = line.and_then(|line| line.parse().ok());
    Some((
        reason,
        file.unwrap_or_default().to_owned(),
        line.unwrap_or_default(),
    ))
}

/// Makes a repository in a folder of its own named `name` that holds each of `files`, none recorded; returns its folder, the home of the user who asks of it, and whether `git` made it.
///
/// # Errors
///
/// Where a file cannot be written or `git` cannot be started.
fn room(name: &str, files: &[(&str, &str)]) -> std::io::Result<(PathBuf, PathBuf, bool)> {
    let (folder, home) = fresh(name)?;
    let made = repository(&folder, &home, files)?;
    Ok((folder, home, made))
}

/// Makes, in a folder of its own named `name`, a repository whose first revision holds `base` and whose second writes each of `written` and removes each of `removed`; returns the repository, the home of the user who asks of it, and whether `git` made both revisions.
///
/// # Errors
///
/// Where a file cannot be written or removed, or `git` cannot be started.
fn changed(
    name: &str,
    base: &[(&str, &str)],
    (written, removed): (&[(&str, &str)], &[&str]),
) -> std::io::Result<(PathBuf, PathBuf, bool)> {
    let (folder, home) = fresh(name)?;
    let first = committed(&folder, &home, base)?;
    for (file, text) in written {
        placed(&folder, file, text)?;
    }
    for file in removed {
        std::fs::remove_file(folder.join(file))?;
    }
    let second = git(&folder, &home, &["add", "--all"])?
        && git(
            &folder,
            &home,
            &["commit", "--quiet", "--no-verify", "-m", "two"],
        )?;
    Ok((folder, home, first && second))
}

/// A package imported through `src`, as `src.app.core`, is a file of the codebase, with or without an `__init__.py` in `src`: the project's folder is a root, before `src`.
///
/// Scenario: two repositories, each a project of setuptools that states no root, hold `src/app/__init__.py` and `src/app/core.py`, which `main.py` imports as `src.app.core` and `tests/test_core.py` as `from src.app import core`; the second holds `src/__init__.py` too. The program is asked `dependents src/app/core.py` and `profile` in each.
///
/// Expected behavior:
/// - each repository is made;
/// - in each, the dependents of `src/app/core.py` are `main.py`, itself and `tests/test_core.py`;
/// - in each, no external package is named `src`, and the roots are the top and then `src`, each inferred.
#[test]
fn a_package_imported_through_src_is_a_file_of_the_codebase_with_or_without_its_init() {
    let files = [
        ("pyproject.toml", "[project]\nname = \"app\"\n"),
        ("src/app/__init__.py", ""),
        ("src/app/core.py", "x = 1\n"),
        ("main.py", "import src.app.core\n"),
        ("tests/test_core.py", "from src.app import core\n"),
    ];
    let with_init = [files.as_slice(), &[("src/__init__.py", "")]].concat();
    let rooms = [
        room("roots-through-src", &files).unwrap(),
        room("roots-through-src-init", &with_init).unwrap(),
    ];

    for (folder, home, made) in &rooms {
        let (dependents, _) = told(&["dependents", "src/app/core.py"], folder, home).unwrap();
        let printed = ran(
            env!("CARGO_BIN_EXE_ordy"),
            &["profile"],
            folder,
            &[("HOME", home)],
        )
        .unwrap();
        let profile = profiled(&printed).unwrap();

        assert!(made);
        assert_eq!(
            paths_of(&dependents),
            ["main.py", "src/app/core.py", "tests/test_core.py"],
            "{dependents:?}"
        );
        let external = profile.imports.external.packages.items();
        assert!(
            external.iter().all(|package| package.name != "src"),
            "{external:?}"
        );
        let used: Vec<(&str, &RootSource)> = profile
            .roots
            .used
            .items()
            .iter()
            .map(|root| (root.folder.as_str(), &root.source))
            .collect();
        assert_eq!(
            used,
            [(".", &RootSource::Inferred), ("src", &RootSource::Inferred)]
        );
    }
}

/// A package beside `src` bears its module names, so that its imports are edges between its own files; and a file beside `src` that imports a folder beside it, as `tools`, reaches that folder's files.
///
/// Scenario: a repository, a project of setuptools that states no root, holds `src/mypkg/__init__.py`; the package `shop`, whose `prices.py` imports `shop.database`; and `scripts/release.py`, which imports `tools.version`, beside `tools/version.py`. The program is asked `dependents shop/database.py` and `dependents tools/version.py`.
///
/// Expected behavior:
/// - the repository is made;
/// - the dependents of `shop/database.py` are itself and `shop/prices.py`, and those of `tools/version.py` `scripts/release.py` and itself.
#[test]
fn a_package_beside_src_and_a_folder_beside_it_bear_their_names() {
    let (folder, home, made) = room(
        "roots-beside-src",
        &[
            ("pyproject.toml", "[project]\nname = \"mypkg\"\n"),
            ("src/mypkg/__init__.py", ""),
            ("shop/__init__.py", ""),
            ("shop/prices.py", "import shop.database\n"),
            ("shop/database.py", ""),
            ("scripts/release.py", "import tools.version\n"),
            ("tools/version.py", ""),
        ],
    )
    .unwrap();

    let (shop, _) = told(&["dependents", "shop/database.py"], &folder, &home).unwrap();
    let (tools, _) = told(&["dependents", "tools/version.py"], &folder, &home).unwrap();

    assert!(made);
    assert_eq!(
        paths_of(&shop),
        ["shop/database.py", "shop/prices.py"],
        "{shop:?}"
    );
    assert_eq!(
        paths_of(&tools),
        ["scripts/release.py", "tools/version.py"],
        "{tools:?}"
    );
}

/// A rule between two files of a package beside `src` is judged: the check finds the import that a change adds.
///
/// Scenario: a repository's one revision holds `src/mypkg/__init__.py`, `shop/prices.py` and `shop/database.py`, each empty; its working tree makes `shop/prices.py` import `shop.database`, and its `ordy.toml` forbids `shop/prices.py` to reach `shop/database.py`. The program is asked `check --base HEAD`.
///
/// Expected behavior:
/// - the repository is made;
/// - the check exits `4`, with one finding, of that rule, from `shop/prices.py` to `shop/database.py`, and no finding of the declarations.
#[test]
fn a_rule_between_two_files_of_a_package_beside_src_is_judged() {
    let (folder, home) = fresh("roots-shop").unwrap();
    let files = [
        "src/mypkg/__init__.py",
        "shop/prices.py",
        "shop/database.py",
    ];
    let made = committed(&folder, &home, &files.map(|file| (file, ""))).unwrap();
    placed(&folder, "shop/prices.py", "import shop.database\n").unwrap();
    let rule = "[[forbid]]\nid = \"prices-reach-no-database\"\nfrom = \"shop/prices.py\"\nto = \"shop/database.py\"\n";
    placed(&folder, "ordy.toml", rule).unwrap();

    let (record, exit) = told(&["check", "--base", "HEAD"], &folder, &home).unwrap();

    assert!(made);
    assert_eq!(exit, Some(4), "{record:?}");
    let record = record.unwrap();
    let found: Vec<(String, Value)> = record["findings"]["findings"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|finding| (finding["code"].to_string(), finding["fingerprint"].clone()))
        .collect();
    assert_eq!(
        found,
        [(
            "\"prices-reach-no-database\"".to_owned(),
            serde_json::json!(["shop/prices.py", "shop/database.py"])
        )]
    );
    let declared = record
        .pointer("/declarations/findings")
        .and_then(Value::as_array);
    assert_eq!(declared.map_or(0, Vec::len), 0, "{record}");
}

/// A forbid whose second set names files with no module name is a finding of the declarations, `unimportable`, whose fix names the key `roots`; given the root from which imports name them, the rule finds the import.
///
/// Scenario: a repository's one revision holds `src/mypkg/__init__.py`, `shop/prices.py` and `shop/database.py`, each empty; its working tree makes `shop/prices.py` import `shop.database`, and its `ordy.toml` declares, at line 2, the forbid from `shop/prices.py` to `shop/database.py`, under `roots = ["src"]` at line 1, and then under `roots = [".", "src"]`.
///
/// Expected behavior:
/// - the repository is made;
/// - under `src` alone, the check exits `4` with no breach of the rule and one finding of the declarations, `unimportable`, of the rule at line 2, refusing, whose message names `//shop/database.py` and whose fix names `roots`;
/// - under the top and `src`, the check exits `4` with the rule's breach, from `shop/prices.py` to `shop/database.py`, and no finding of the declarations.
#[test]
fn a_forbid_into_files_with_no_module_name_is_a_finding_of_the_declarations() {
    let (folder, home) = fresh("roots-unimportable").unwrap();
    let files = [
        "src/mypkg/__init__.py",
        "shop/prices.py",
        "shop/database.py",
    ];
    let made = committed(&folder, &home, &files.map(|file| (file, ""))).unwrap();
    placed(&folder, "shop/prices.py", "import shop.database\n").unwrap();
    let rule = "[[forbid]]\nid = \"prices-reach-no-database\"\nfrom = \"shop/prices.py\"\nto = \"shop/database.py\"\n";
    let checked = |roots: &str| {
        placed(&folder, "ordy.toml", &format!("{roots}\n{rule}")).unwrap();
        let words = ["check", "--base", "HEAD"];
        let printed = ran(
            env!("CARGO_BIN_EXE_ordy"),
            &words,
            &folder,
            &[("HOME", &home)],
        )
        .unwrap();
        (printed.status.code(), recorded(&printed).unwrap())
    };

    let (alone, unnamed) = checked("roots = [\"src\"]");
    let (both, named) = checked("roots = [\".\", \"src\"]");

    assert!(made);
    let breaches = |record: &formats::Record| {
        let found = record.findings.items().iter();
        let codes = found.map(|finding| (finding.code.clone(), finding.fingerprint.clone()));
        codes.collect::<Vec<_>>()
    };
    assert_eq!((alone, breaches(&unnamed)), (Some(4), Vec::new()));
    let [found] = &unnamed.declarations[..] else {
        panic!(
            "one finding of the declarations: {:?}",
            unnamed.declarations
        );
    };
    assert_eq!(
        (
            found.code.as_str(),
            found.says.as_str(),
            found.declared.line,
            found.refuses
        ),
        ("prices-reach-no-database", formats::UNIMPORTABLE, 2, true)
    );
    assert!(found.message.contains("`//shop/database.py`"), "{found:?}");
    assert!(found.fix.contains("`roots`"), "{found:?}");
    let fingerprint = vec!["shop/prices.py".to_owned(), "shop/database.py".to_owned()];
    assert_eq!(
        (both, breaches(&named)),
        (
            Some(4),
            vec![("prices-reach-no-database".to_owned(), fingerprint)]
        )
    );
    assert!(named.declarations.is_empty(), "{:?}", named.declarations);
}

/// A test that imports a package which stands both beside `src` and under it owes for a change to the file under `src`: the project's inferred roots are read on either of their orders, so the import may reach it.
///
/// Scenario: a repository's first revision holds a project whose `pyproject.toml` holds `[project]` with the name `s3`, `src/pkg/__init__.py`, `src/pkg/a.py` and `src/pkg/b.py`; a regular package beside `src`, `pkg/__init__.py` and `pkg/z.py`; and `tests/test_x.py`, which imports `pkg.a`, with no `tests/__init__.py`. Its second revision appends a line to `src/pkg/a.py`. The program is asked `impact --base HEAD~1 --at HEAD`.
///
/// Expected behavior:
/// - the repository is made, with its two revisions;
/// - the impact owes `tests/test_x.py` alone, and lists no file as untested.
#[test]
fn a_test_owes_for_a_package_that_stands_beside_src_and_under_it() {
    let base = [
        ("pyproject.toml", "[project]\nname = \"s3\"\n"),
        ("src/pkg/__init__.py", ""),
        ("src/pkg/a.py", "A = 1\n"),
        ("src/pkg/b.py", "B = 1\n"),
        ("pkg/__init__.py", "\"\"\"Beside src.\"\"\"\n"),
        ("pkg/z.py", "Z = 1\n"),
        ("tests/test_x.py", "import pkg.a\n"),
    ];
    let written = [("src/pkg/a.py", "A = 1\nC = 2\n")];
    let (folder, home, made) = changed("roots-either", &base, (&written, &[])).unwrap();

    let words = ["impact", "--base", "HEAD~1", "--at", "HEAD"];
    let (impact, exit) = told(&words, &folder, &home).unwrap();

    assert!(made);
    assert_eq!(exit, Some(0), "{impact:?}");
    let listed = |pointer: &str, field: &str| -> Vec<String> {
        let items = impact
            .as_ref()
            .ok()
            .and_then(|result| result.pointer(pointer)?.as_array().cloned());
        items
            .into_iter()
            .flatten()
            .filter_map(|item| item.get(field).or(Some(&item))?.as_str().map(str::to_owned))
            .collect()
    };
    assert_eq!(
        listed("/tests/tests", "path"),
        ["tests/test_x.py"],
        "{impact:?}"
    );
    assert_eq!(
        listed("/untested/files", "path"),
        Vec::<String>::new(),
        "{impact:?}"
    );
}

/// A forbid into a file that no import can name, which a child program runs, is judged and is no finding of the declarations; one into such a file that nothing comes into is `unimportable`, and its fix, since no root can name it, says to name in `to` files that the code can load.
///
/// Scenario: a repository's one revision holds `src/pkg/__init__.py`, `src/pkg/b.py`, `bin/check-env.py` and `bin/tidy-up.py`; its working tree makes `src/pkg/b.py` run `bin/check-env.py` through `subprocess.run([sys.executable, "-m", "pytest", "bin/check-env.py"])`, and its `ordy.toml` declares two forbids from `src/pkg/b.py`, which report, at line 1 to `bin/check-env.py` and at line 7 to `bin/tidy-up.py`. The program is asked `check --base HEAD`.
///
/// Expected behavior:
/// - the repository is made;
/// - the check exits `4`, with the first rule's breach, from `src/pkg/b.py` to `bin/check-env.py`, and one finding of the declarations, `unimportable`, of the second rule at line 7, refusing, whose message names `//bin/tidy-up.py` and whose fix says to name in `to` files that the code can load, and names no `roots`.
#[test]
fn a_forbid_into_a_script_that_a_child_program_runs_is_judged() {
    let (folder, home) = fresh("roots-run").unwrap();
    let files = [
        ("src/pkg/__init__.py", ""),
        ("src/pkg/b.py", "B = 1\n"),
        ("bin/check-env.py", "\"\"\"Checks.\"\"\"\n"),
        ("bin/tidy-up.py", "\"\"\"Tidies.\"\"\"\n"),
    ];
    let made = committed(&folder, &home, &files).unwrap();
    let runs = "import subprocess\nimport sys\n\nsubprocess.run([sys.executable, \"-m\", \"pytest\", \"bin/check-env.py\"])\n";
    placed(&folder, "src/pkg/b.py", runs).unwrap();
    let rule = |id: &str, to: &str| {
        format!(
            "[[forbid]]\nid = \"{id}\"\nfrom = \"src/pkg/b.py\"\nto = \"{to}\"\nmode = \"report\"\n"
        )
    };
    let rules = [
        rule("b-runs-no-check", "bin/check-env.py"),
        rule("b-runs-no-tidy", "bin/tidy-up.py"),
    ]
    .join("\n");
    placed(&folder, "ordy.toml", &rules).unwrap();

    let words = ["check", "--base", "HEAD"];
    let printed = ran(
        env!("CARGO_BIN_EXE_ordy"),
        &words,
        &folder,
        &[("HOME", &home)],
    )
    .unwrap();
    let record = recorded(&printed).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(4), "{record:?}");
    let found: Vec<(String, Vec<String>)> = record
        .findings
        .items()
        .iter()
        .map(|finding| (finding.code.clone(), finding.fingerprint.clone()))
        .collect();
    let fingerprint = vec!["src/pkg/b.py".to_owned(), "bin/check-env.py".to_owned()];
    assert_eq!(found, [("b-runs-no-check".to_owned(), fingerprint)]);
    let [declared] = &record.declarations[..] else {
        panic!("one finding of the declarations: {:?}", record.declarations);
    };
    assert_eq!(
        (
            declared.code.as_str(),
            declared.says.as_str(),
            declared.declared.line,
            declared.refuses
        ),
        ("b-runs-no-tidy", formats::UNIMPORTABLE, 7, true)
    );
    assert!(
        declared.message.contains("`//bin/tidy-up.py`"),
        "{declared:?}"
    );
    assert!(
        declared.fix.contains("files that the code can load"),
        "{declared:?}"
    );
    assert!(!declared.fix.contains("`roots`"), "{declared:?}");
}

/// A forbid into a package's `__init__.py` below a folder whose name no import can write is `unimportable`, and its fix names the key `roots`: a root at that folder would name the package.
///
/// Scenario: a repository's one revision holds `src/pkg/__init__.py`, `src/pkg/b.py` and `x-y/good/__init__.py`, which nothing imports; its working tree's `ordy.toml` forbids `src/pkg/b.py` to reach `x-y/good/__init__.py`, which has no module name, since `x-y` is no identifier. The program is asked `check --base HEAD`.
///
/// Expected behavior:
/// - the repository is made;
/// - the check exits `4`, with one finding of the declarations, `unimportable`, of the rule at line 1, refusing, whose message names `//x-y/good/__init__.py` and whose fix names `roots`, and not files that the code can load.
#[test]
fn a_forbid_into_a_package_below_a_folder_no_import_can_name_is_given_the_fix_of_roots() {
    let (folder, home) = fresh("roots-dashed").unwrap();
    let files = [
        ("src/pkg/__init__.py", ""),
        ("src/pkg/b.py", "B = 1\n"),
        ("x-y/good/__init__.py", "\"\"\"Good.\"\"\"\n"),
    ];
    let made = committed(&folder, &home, &files).unwrap();
    let rule = "[[forbid]]\nid = \"b-reaches-no-good\"\nfrom = \"src/pkg/b.py\"\nto = \"x-y/good/__init__.py\"\n";
    placed(&folder, "ordy.toml", rule).unwrap();

    let words = ["check", "--base", "HEAD"];
    let printed = ran(
        env!("CARGO_BIN_EXE_ordy"),
        &words,
        &folder,
        &[("HOME", &home)],
    )
    .unwrap();
    let record = recorded(&printed).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(4), "{record:?}");
    let [declared] = &record.declarations[..] else {
        panic!("one finding of the declarations: {:?}", record.declarations);
    };
    assert_eq!(
        (
            declared.code.as_str(),
            declared.says.as_str(),
            declared.declared.line,
            declared.refuses
        ),
        ("b-reaches-no-good", formats::UNIMPORTABLE, 1, true)
    );
    assert!(
        declared.message.contains("`//x-y/good/__init__.py`"),
        "{declared:?}"
    );
    assert!(declared.fix.contains("`roots`"), "{declared:?}");
    assert!(
        !declared.fix.contains("files that the code can load"),
        "{declared:?}"
    );
}
