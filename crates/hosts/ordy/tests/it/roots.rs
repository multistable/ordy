// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots that the program reads a repository under: a project's folder and then its `src`, inferred, so that a package imported through `src`, a package beside `src` and a file beside it that imports a folder there each bear their names (1.18 of `docs/spec/graph.md`); and the key `roots` of the configuration, which gives them, read by every command that builds a graph, and refused at its line where it is at fault (section 5 of `docs/spec/documents.md`).

use std::path::Path;

use formats::{Outcome, RootSource};
use serde_json::Value;

use crate::checked::recorded;
use crate::lines::committed;
use crate::profile::{fresh, placed, profiled, ran};
use crate::projects::repository;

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

/// What a repository's profile and its question answer: the folders of its roots, how many roots are dropped, how many projects passed over and how many listed, the files that a question lists, and whether `git` made it.
type Rooted = (Vec<String>, usize, usize, usize, Vec<String>, bool);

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
fn room(
    name: &str,
    files: &[(&str, &str)],
) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf, bool)> {
    let (folder, home) = fresh(name)?;
    let made = repository(&folder, &home, files)?;
    Ok((folder, home, made))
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

/// The key `roots` gives the codebase's roots, in its order, each `given`, from `ordy.toml` and from `[tool.ordy]` alike, a folder given twice standing once, and no project is read; imports are looked up under them.
///
/// Scenario: two repositories hold `app.py`, which imports `util`, and `lib/util.py`, with a `pyproject.toml` that states the root `src`, where no file stands. The first's `ordy.toml` holds `roots = [".", "lib"]`; the second's `pyproject.toml` holds, in `[tool.ordy]`, `roots = ["lib", ".", "lib"]`. The program is asked `profile` and `dependents lib/util.py` in each.
///
/// Expected behavior:
/// - the two repositories are made;
/// - the first's roots are the top and then `lib`, and the second's `lib` and then the top, each `given`, with no root dropped, no project passed over and no project listed;
/// - in each, the dependents of `lib/util.py` are `app.py` and itself.
#[test]
fn the_key_roots_gives_the_codebase_s_roots_in_its_order() {
    let stating = "[build-system]\nbuild-backend = \"uv_build\"\n[tool.uv.build-backend]\nmodule-root = \"src\"\n";
    let files = [("app.py", "import util\n"), ("lib/util.py", "")];
    let own = [
        files.as_slice(),
        &[
            ("pyproject.toml", stating),
            ("ordy.toml", "roots = [\".\", \"lib\"]\n"),
        ],
    ]
    .concat();
    let table = format!("{stating}[tool.ordy]\nroots = [\"lib\", \".\", \"lib\"]\n");
    let project = [files.as_slice(), &[("pyproject.toml", table.as_str())]].concat();
    let rooms = [
        room("roots-given-own", &own).unwrap(),
        room("roots-given-table", &project).unwrap(),
    ];

    let answered: Vec<Rooted> = rooms
        .iter()
        .map(|(folder, home, made)| {
            let printed = ran(
                env!("CARGO_BIN_EXE_ordy"),
                &["profile"],
                folder,
                &[("HOME", home)],
            )
            .unwrap();
            let profile = profiled(&printed).unwrap();
            let (dependents, _) = told(&["dependents", "lib/util.py"], folder, home).unwrap();
            let used = profile.roots.used.items().iter().map(|root| {
                assert_eq!(root.source, RootSource::Given);
                root.folder.clone()
            });
            (
                used.collect(),
                profile.roots.dropped.items().len(),
                profile.roots.passed_over.items().len(),
                profile.roots.by_project.items().len(),
                paths_of(&dependents),
                *made,
            )
        })
        .collect();

    let importer = vec!["app.py".to_owned(), "lib/util.py".to_owned()];
    assert_eq!(
        answered,
        [
            (
                vec![".".to_owned(), "lib".to_owned()],
                0,
                0,
                0,
                importer.clone(),
                true
            ),
            (
                vec!["lib".to_owned(), ".".to_owned()],
                0,
                0,
                0,
                importer,
                true
            ),
        ]
    );
}

/// Each fault of the key `roots` refuses the profile `invalid_configuration`, at its file and its line, before the codebase is read.
///
/// Scenario: a repository holds `app.py`, `src/core.py` and `docs/guide.md`. Its `ordy.toml` holds, one at a time: `roots = "src"`; `roots = []`; `roots`, over three lines, whose second item is `3`; `roots = [""]`; `roots = ["/opt/src"]`; `roots = ["../up"]`; `roots = ["./src"]`; `roots = ["nope"]`, which the tree does not hold; `roots = ["docs"]`, under which no file of the codebase stands; and `format_version = 1` before `roots = ["src", "nope"]`. The program is asked `profile` under each.
///
/// Expected behavior:
/// - the repository is made;
/// - each profile exits `6`, refused `invalid_configuration` for `ordy.toml`, at the line of `roots` for a value of another shape or an empty one, at the item's own line for a folder that is no text, and at the line of `roots` for every other: lines 1, 1, 3, 1, 1, 1, 1, 1, 1 and 2.
#[test]
fn each_fault_of_the_key_roots_refuses_at_its_line() {
    let (folder, home, made) = room(
        "roots-faults",
        &[("app.py", ""), ("src/core.py", ""), ("docs/guide.md", "")],
    )
    .unwrap();
    let faults = [
        "roots = \"src\"\n",
        "roots = []\n",
        "roots = [\n  \"src\",\n  3,\n]\n",
        "roots = [\"\"]\n",
        "roots = [\"/opt/src\"]\n",
        "roots = [\"../up\"]\n",
        "roots = [\"./src\"]\n",
        "roots = [\"nope\"]\n",
        "roots = [\"docs\"]\n",
        "format_version = 1\nroots = [\"src\", \"nope\"]\n",
    ];

    let answered: Vec<(Refused, Option<i32>)> = faults
        .iter()
        .map(|text| {
            placed(&folder, "ordy.toml", text).unwrap();
            let (told, exit) = told(&["profile"], &folder, &home).unwrap();
            (refused(&told), exit)
        })
        .collect();

    assert!(made);
    let at = |line: u64| {
        (
            Some((
                "invalid_configuration".to_owned(),
                "ordy.toml".to_owned(),
                line,
            )),
            Some(6),
        )
    };
    assert_eq!(answered, [1, 1, 3, 1, 1, 1, 1, 1, 1, 2].map(at));
}

/// A question reads the key `roots` alone: it is refused where `roots` is at fault, or where the top's `pyproject.toml` is no TOML, and answers where a rule is at fault, which `check` refuses.
///
/// Scenario: three repositories hold `app.py`. The first's `ordy.toml` holds `roots = ["nope"]`; the second's declares a forbid with no `from`; the third's `pyproject.toml` is no TOML. The program is asked `reach app.py` in each, and `profile` and `check --base HEAD` in the second, whose files are recorded in one revision.
///
/// Expected behavior:
/// - the three repositories are made;
/// - `reach` is refused `invalid_configuration` in the first, for `ordy.toml` at line 1, and in the third, for `pyproject.toml`, each exiting `6`;
/// - in the second, `reach` and `profile` answer, and `check` is refused `invalid_configuration` for `ordy.toml`.
#[test]
fn a_question_reads_the_key_roots_alone() {
    let (rooted, home) = fresh("roots-asked").unwrap();
    let (ruled, _) = fresh("roots-asked-ruled").unwrap();
    let (broken, _) = fresh("roots-asked-broken").unwrap();
    let forbid = "[[forbid]]\nid = \"lacking\"\nto = \"app.py\"\n";
    let made = [
        repository(
            &rooted,
            &home,
            &[("app.py", ""), ("ordy.toml", "roots = [\"nope\"]\n")],
        )
        .unwrap(),
        committed(&ruled, &home, &[("app.py", ""), ("ordy.toml", forbid)]).unwrap(),
        repository(
            &broken,
            &home,
            &[("app.py", ""), ("pyproject.toml", "[project\n")],
        )
        .unwrap(),
    ];

    let reach = |folder: &Path| told(&["reach", "app.py"], folder, &home).unwrap();
    let (first, second, third) = (reach(&rooted), reach(&ruled), reach(&broken));
    let (profile, _) = told(&["profile"], &ruled, &home).unwrap();
    let (check, _) = told(&["check", "--base", "HEAD"], &ruled, &home).unwrap();

    assert_eq!(made, [true; 3]);
    let invalid =
        |file: &str, line: u64| Some(("invalid_configuration".to_owned(), file.to_owned(), line));
    assert_eq!(
        (refused(&first.0), first.1),
        (invalid("ordy.toml", 1), Some(6))
    );
    assert_eq!(
        refused(&third.0).map(|(reason, file, _)| (reason, file)),
        Some((
            "invalid_configuration".to_owned(),
            "pyproject.toml".to_owned()
        ))
    );
    assert_eq!(third.1, Some(6));
    assert_eq!(
        (refused(&second.0), second.1),
        (None, Some(0)),
        "{second:?}"
    );
    assert_eq!(refused(&profile), None, "{profile:?}");
    assert_eq!(
        refused(&check).map(|(reason, file, _)| (reason, file)),
        Some(("invalid_configuration".to_owned(), "ordy.toml".to_owned()))
    );
}

/// With `--at`, the key `roots` is read as the revision records it, whatever the working tree holds.
///
/// Scenario: a repository's one revision holds `app.py`, `lib/util.py` and an `ordy.toml` of `roots = [".", "lib"]`; its working tree's `ordy.toml` holds `roots = ["nope"]`. The program is asked `profile` and `profile --at HEAD`.
///
/// Expected behavior:
/// - the repository is made;
/// - the profile of the working tree is refused `invalid_configuration`;
/// - the profile at `HEAD` answers, its roots the top and then `lib`.
#[test]
fn at_a_revision_the_key_roots_is_read_as_the_revision_records_it() {
    let (folder, home) = fresh("roots-at").unwrap();
    let files = [
        ("app.py", ""),
        ("lib/util.py", ""),
        ("ordy.toml", "roots = [\".\", \"lib\"]\n"),
    ];
    let made = committed(&folder, &home, &files).unwrap();
    placed(&folder, "ordy.toml", "roots = [\"nope\"]\n").unwrap();

    let (working, _) = told(&["profile"], &folder, &home).unwrap();
    let (at, _) = told(&["profile", "--at", "HEAD"], &folder, &home).unwrap();

    assert!(made);
    assert_eq!(
        refused(&working).map(|(reason, _, _)| reason),
        Some("invalid_configuration".to_owned())
    );
    let used: Vec<String> = at
        .as_ref()
        .ok()
        .and_then(|result| result["roots"]["used"]["roots"].as_array().cloned())
        .into_iter()
        .flatten()
        .filter_map(|root| root["folder"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(used, [".", "lib"], "{at:?}");
}

/// A local file that holds `roots` is refused `invalid_configuration` at its line, as a key that stands in the root alone; a profile, which reads no local file, answers.
///
/// Scenario: a repository's one revision holds `app.py` and `lib/util.py`; its working tree adds `lib/ordy.toml`, whose second line is `roots = ["."]`. The program is asked `check --base HEAD` and `profile`.
///
/// Expected behavior:
/// - the repository is made;
/// - the check is refused `invalid_configuration` for `lib/ordy.toml` at line 2;
/// - the profile answers.
#[test]
fn a_local_file_that_holds_roots_is_refused() {
    let (folder, home) = fresh("roots-local").unwrap();
    let made = committed(&folder, &home, &[("app.py", ""), ("lib/util.py", "")]).unwrap();
    placed(
        &folder,
        "lib/ordy.toml",
        "format_version = 1\nroots = [\".\"]\n",
    )
    .unwrap();

    let (check, _) = told(&["check", "--base", "HEAD"], &folder, &home).unwrap();
    let (profile, _) = told(&["profile"], &folder, &home).unwrap();

    assert!(made);
    assert_eq!(
        refused(&check),
        Some((
            "invalid_configuration".to_owned(),
            "lib/ordy.toml".to_owned(),
            2
        ))
    );
    assert_eq!(refused(&profile), None, "{profile:?}");
}

/// A check reads each base under the head's roots that hold a file of that base: a root that the change adds, whose folder the base lacks, is no fault of the base.
///
/// Scenario: a repository's one revision holds `app.py` and `lib/util.py`; its working tree adds `extra/new.py` and an `ordy.toml` of `roots = [".", "lib", "extra"]`, and makes `app.py` import `util`. The program is asked `check --base HEAD`.
///
/// Expected behavior:
/// - the repository is made;
/// - the check answers and exits `0`, its head's roots the three given.
#[test]
fn a_check_reads_each_base_under_the_head_s_roots_that_hold_its_files() {
    let (folder, home) = fresh("roots-base").unwrap();
    let made = committed(&folder, &home, &[("app.py", ""), ("lib/util.py", "")]).unwrap();
    placed(&folder, "extra/new.py", "").unwrap();
    placed(&folder, "app.py", "import util\n").unwrap();
    placed(
        &folder,
        "ordy.toml",
        "roots = [\".\", \"lib\", \"extra\"]\n",
    )
    .unwrap();

    let (record, exit) = told(&["check", "--base", "HEAD"], &folder, &home).unwrap();

    assert!(made);
    assert_eq!(exit, Some(0), "{record:?}");
    let used: Vec<String> = record
        .as_ref()
        .ok()
        .and_then(|result| {
            result["profile"]["roots"]["used"]["roots"]
                .as_array()
                .cloned()
        })
        .into_iter()
        .flatten()
        .filter_map(|root| root["folder"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(used, [".", "lib", "extra"], "{record:?}");
}
