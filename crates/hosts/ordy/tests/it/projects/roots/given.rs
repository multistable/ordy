// SPDX-License-Identifier: MIT OR Apache-2.0
//! The key `roots` of the configuration, which gives the codebase's roots: read from `ordy.toml` and from `[tool.ordy]`, refused at its line where it is at fault, read alone by a profile and a question, read at a revision, refused in a local file, and read by a check whose base lacks a folder of it (1.16 and 1.19 of `docs/spec/graph.md`, section 5 of `docs/spec/documents.md`).

use formats::RootSource;

use super::{Refused, paths_of, refused, room, told};
use crate::lines::committed;
use crate::profile::{fresh, placed, profiled, ran};

/// What a repository's profile and its question answer: the folders of its roots, how many roots are dropped, how many projects passed over and how many listed, the files that a question lists, and whether `git` made it.
type Rooted = (Vec<String>, usize, usize, usize, Vec<String>, bool);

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
/// Scenario: a repository holds `app.py`, `src/core.py` and `docs/guide.md`. Its `ordy.toml` holds, one at a time: `roots = "src"`; `roots = []`; `roots`, over three lines, whose second item is `3`; `roots = [""]`; `roots = ["/opt/src"]`; `roots = ["../up"]`; `roots = ["./src"]`; `roots = ["nope"]`, which the tree does not hold; `roots = ["sr"]`, the start of `src`'s name, which the tree does not hold either; `roots = ["docs"]`, under which no file of the codebase stands; and `format_version = 1` before `roots = ["src", "nope"]`. The program is asked `profile` under each.
///
/// Expected behavior:
/// - the repository is made;
/// - each profile exits `6`, refused `invalid_configuration` for `ordy.toml`, at the line of `roots` for a value of another shape or an empty one, at the item's own line for a folder that is no text, and at the line of `roots` for every other: lines 1, 1, 3, 1, 1, 1, 1, 1, 1, 1 and 2.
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
        "roots = [\"sr\"]\n",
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
    assert_eq!(answered, [1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 2].map(at));
}

/// A question reads the key `roots` alone: it is refused where `roots` is at fault, or where `ordy.toml` is no TOML, and answers where a rule is at fault, or where the top's `pyproject.toml` is no TOML, which `check` refuses.
///
/// Scenario: four repositories hold `app.py`, each recorded in one revision. The first's `ordy.toml` holds `roots = ["nope"]`; the second's declares a forbid with no `from`; the third's `pyproject.toml` is no TOML; the fourth's `ordy.toml` is no TOML. The program is asked `reach app.py` in each, and `profile` and `check --base HEAD` in the second and the third.
///
/// Expected behavior:
/// - the four repositories are made;
/// - `reach` is refused `invalid_configuration` in the first, for `ordy.toml` at line 1, and in the fourth, for `ordy.toml`, each exiting `6`;
/// - in the second and the third, `reach` answers and exits `0`, and `profile` answers, the third's naming its `pyproject.toml` as passed over;
/// - `check` is refused `invalid_configuration`, for `ordy.toml` in the second and for `pyproject.toml` in the third.
#[test]
fn a_question_reads_the_key_roots_alone() {
    let forbid = "[[forbid]]\nid = \"lacking\"\nto = \"app.py\"\n";
    let configured = [
        ("roots-asked", "ordy.toml", "roots = [\"nope\"]\n"),
        ("roots-asked-ruled", "ordy.toml", forbid),
        ("roots-asked-broken", "pyproject.toml", "[project\n"),
        ("roots-asked-unread", "ordy.toml", "roots = [\n"),
    ];
    let (_, home) = fresh("roots-asked-home").unwrap();
    let repositories = configured.map(|(name, file, text)| {
        let (folder, _) = fresh(name).unwrap();
        let made = committed(&folder, &home, &[("app.py", ""), (file, text)]).unwrap();
        (folder, made)
    });

    let reach = repositories
        .each_ref()
        .map(|(folder, _)| told(&["reach", "app.py"], folder, &home).unwrap());
    let asked = |words: &[&str], at: usize| told(words, &repositories[at].0, &home).unwrap().0;
    let profiles = [asked(&["profile"], 1), asked(&["profile"], 2)];
    let checks = [1, 2].map(|at| asked(&["check", "--base", "HEAD"], at));

    assert_eq!(repositories.each_ref().map(|(_, made)| *made), [true; 4]);
    let invalid = |file: &str| Some(("invalid_configuration".to_owned(), file.to_owned()));
    let reasons = reach
        .each_ref()
        .map(|(told, exit)| (refused(told).map(|(reason, file, _)| (reason, file)), *exit));
    assert_eq!(
        reasons,
        [
            (invalid("ordy.toml"), Some(6)),
            (None, Some(0)),
            (None, Some(0)),
            (invalid("ordy.toml"), Some(6)),
        ],
        "{reach:?}"
    );
    assert_eq!(refused(&reach[0].0).map(|(.., line)| line), Some(1));
    assert_eq!(
        profiles.each_ref().map(refused),
        [None, None],
        "{profiles:?}"
    );
    let passed = profiles[1].as_ref().ok().and_then(|result| {
        result
            .pointer("/roots/passed_over/projects/0/file")?
            .as_str()
    });
    assert_eq!(passed, Some("pyproject.toml"), "{profiles:?}");
    let reasons = checks
        .each_ref()
        .map(|told| refused(told).map(|(reason, file, _)| (reason, file)));
    assert_eq!(reasons, [invalid("ordy.toml"), invalid("pyproject.toml")]);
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
