// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change can reach, asked of repositories that `git` made: the case `docs/spec/cases/u05-selection.md`, whose tests are its first layer's, and its recording given at version 0, deprecated; a submodule moved, added and removed, given a recording of a whole run, as `submodule.rs` makes it; one change asked with the cache empty and warm, of the working tree and of the history alone; a change that git lists nothing of; and, as `rooted.rs` asks it, a change of the roots that the configuration gives.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Output;

use formats::Outcome;
use toml::de::DeTable;

mod ends;
mod rooted;
mod submodule;

use submodule::{ALONE, Submoduled};

use super::{answered, at, block, made, tables, text};
use crate::lines::{committed, git};
use crate::profile::{fresh, placed, ran};

/// The case of a selection, as the tree holds it.
const CASE: &str = include_str!("../../../../../../docs/spec/cases/u05-selection.md");

/// Returns the value of the result that `printed` carries at each of `paths`, its keys one full stop apart, written out; or what it printed where it carries no result.
fn held(printed: &Output, paths: &[&str]) -> Result<Vec<String>, String> {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone())?;
    let Outcome::Result { result, .. } = output.outcome() else {
        return Err(line);
    };
    let at = |path: &&str| {
        let found = path.split('.').try_fold(result, |value, key| {
            key.parse::<usize>()
                .map_or_else(|_| value.get(key), |place| value.get(place))
        });
        found.map_or_else(|| "nothing".to_owned(), ToString::to_string)
    };
    Ok(paths.iter().map(at).collect())
}

/// Returns the reason of the refusal that `printed` carries, where it carries one.
fn refusal(printed: &Output) -> Option<String> {
    let output = formats::Output::read(&String::from_utf8_lossy(&printed.stdout)).ok()?;
    match output.outcome() {
        Outcome::Refusal { refusal, .. } => Some(refusal.reason().to_string()),
        Outcome::Result { .. } => None,
    }
}

/// Returns the path of each test that the result of `printed` names, with its `by`, one space apart.
fn tests(printed: &Output) -> Vec<String> {
    let word = |place: usize, key: &str| {
        let path = format!("tests.tests.{place}.{key}");
        let held = held(printed, &[&path]).ok()?.pop()?;
        Some(held.trim_matches('"').to_owned())
    };
    (0..20)
        .map_while(|place| word(place, "path").filter(|path| path != "nothing"))
        .enumerate()
        .map(|(place, path)| format!("{path} {}", word(place, "by").unwrap_or_default()))
        .collect()
}

/// Returns what `--out` wrote in `decided` under `folder`: `tests.txt`, and the path of each test that `decision.json` owes at least whose chain ends by a use that a recording shows; or why it could not be read.
fn decided(folder: &Path) -> Result<(String, Vec<String>), String> {
    let read = |name: &str| {
        std::fs::read_to_string(folder.join("decided").join(name))
            .map_err(|error| error.to_string())
    };
    let decision = formats::Decision::read(&read("decision.json")?)
        .map_err(|refused| format!("{refused:?}"))?;
    let formats::Decided::Everything { at_least, .. } = decision.decided else {
        return Err("the decision is narrowed".to_owned());
    };
    let by_use = |tested: &formats::Tested| {
        let last = tested.chain.as_deref().and_then(<[formats::Link]>::last);
        matches!(last, Some(formats::Link::Recorded { .. }))
    };
    let owed = at_least.unwrap_or_default().into_iter().filter(by_use);
    Ok((read("tests.txt")?, owed.map(|tested| tested.path).collect()))
}

/// Each line of the case's second layer that its program answers is as the case states it, and the tests that the change can reach are those of the first layer, the conftest apart.
///
/// Scenario: the case's second layer is read: its history, one commit that `HEAD` and `origin/main` name, made with `git`, and its tree written over it as the working tree; each of its command lines is run by the program, by the words that the case states, in that repository.
///
/// Expected behavior:
/// - the lines of `impact` exit as the case states, `0`, and that of `query`, which no leaf answers, alone does not;
/// - the tests that `ordy impact` names, with the conftest, are the files that the first layer selects on the head;
/// - the test added is `changed` and the two others `reached`, `tests/test_rates.py` by a string and so as possible; and the chain of the first, asked by `--test`, is the one hop to the conftest by pytest's loading, with no line;
/// - the decision is `everything`, by `input`, `unread`, `ceiling` and `unrecorded`, and no changed file is named as one that no test reaches;
/// - with the recording, `tests/test_cart.py` is owed too, by `recorded`, three hops, the last the use, and the one load that no edge explains is counted; the decision is `everything` by `input` and `ceiling` alone; `decided/tests.txt` holds the five tests of the suite, and `decided/decision.json` the four owed at least, the last hop of the recorded one by the mechanism `recorded`.
#[test]
fn the_tests_of_the_case_of_a_selection_are_its_first_layer_s() {
    let (first, second) = (block(CASE, "toml layer-1"), block(CASE, "toml layer-2"));
    let first = DeTable::parse(&first).unwrap();
    let second = DeTable::parse(&second).unwrap();
    let layer = second.get_ref();
    let history = at(layer, "history").unwrap().as_table().unwrap();
    let (folder, home) = fresh("selection").unwrap();
    let made = made((&folder, &home), history, at(layer, "tree").unwrap()).unwrap();
    let chosen = tables(at(first.get_ref(), "selected").unwrap()).unwrap();
    let on_head = |chosen: &&&DeTable<'_>| text(at(chosen, "on").unwrap()).unwrap() == "head";
    let chosen = chosen.iter().find(on_head).unwrap();
    let chosen: Vec<&str> = at(chosen, "files")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|file| text(file.get_ref()).unwrap())
        .collect();

    let (wrong, answered) = answered((&folder, &home), layer).unwrap();

    assert!(made.iter().all(|made| *made), "{made:?}");
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert!(
        wrong.iter().all(|wrong| wrong.starts_with("`ordy query ")),
        "{wrong:?}"
    );
    let printed = |asked: &[&str]| {
        let (_, printed) = answered.iter().find(|(words, _)| *words == asked).unwrap();
        printed
    };
    let whole = printed(&["impact"]);
    assert_eq!(
        tests(whole),
        [
            "tests/api/test_api.py reached",
            "tests/api/test_orders.py changed",
            "tests/test_rates.py reached"
        ]
    );
    let owed = tests(whole);
    let owed = owed.iter().filter_map(|test| test.split(' ').next());
    let mut listed: Vec<&str> = owed.chain(["tests/api/conftest.py"]).collect();
    listed.sort_unstable();
    assert_eq!(listed, chosen);
    let grounds = [
        "grounds.0.by",
        "grounds.1.by",
        "grounds.2.by",
        "grounds.3.by",
    ];
    let words = ["\"input\"", "\"unread\"", "\"ceiling\"", "\"unrecorded\""];
    assert_eq!(held(whole, &grounds).unwrap(), words);
    let fields = ["decision", "tests.tests.2.certainty", "untested.files"];
    assert_eq!(
        held(whole, &fields).unwrap(),
        ["\"everything\"", "\"possible\"", "[]"]
    );
    let recorded = printed(&["impact", "--recording", "run.jsonl", "--out", "decided"]);
    assert!(tests(recorded).contains(&"tests/test_cart.py recorded".to_owned()));
    let fields = [
        "recording.name",
        "recording.unmodelled",
        "grounds.0.by",
        "grounds.1.by",
        "grounds.2",
        "tests.tests.2.length",
    ];
    let said = held(recorded, &fields).unwrap();
    let words = ["\"r1\"", "1", "\"input\"", "\"ceiling\"", "nothing", "3"];
    assert_eq!(said, words);
    let suite = "tests/api/test_api.py\ntests/api/test_orders.py\ntests/test_cart.py\ntests/test_ledger.py\ntests/test_rates.py\n";
    let owed = vec!["tests/test_cart.py".to_owned()];
    assert_eq!(decided(&folder), Ok((suite.to_owned(), owed)));
    let one = printed(&["impact", "--test", "tests/api/test_api.py"]);
    assert_eq!(
        held(one, &["tests.total", "tests.tests.0.chain"]).unwrap(),
        [
            "1",
            r#"[{"file":"tests/api/test_api.py","imports":"tests/api/conftest.py","edge":"certain","when":"at import","mechanism":"conftest"}]"#
        ]
    );
}

/// A recording of version 0 is read as the same recording as one of version 1, and the program writes one note on standard error, which names the version as deprecated and the release that removes it, whether it answers or refuses; of version 1 it writes nothing there.
///
/// Scenario: the case's second layer is made, its history with `git` and its tree as the working tree; `ordy impact --recording` is given the case's recording, `run.jsonl`, of version 1, and the same recording written at version 0 in a folder outside the tree; and each again with `--test tests/test_none.py`, which names no test.
///
/// Expected behavior:
/// - the first two runs exit `0`; the first names the recording `r1`, by which `tests/test_cart.py` is owed, three hops, with the one load that no edge explains, and the second's recording, decision, grounds, tests and causes are the first's;
/// - the last two are refused alike, `names_nothing`, with status `6`;
/// - standard error is empty for version 1, and holds one note alone for version 0, the same whether it answers or refuses, which says that `"r1"` is of version 0, `recording.v0`, which is deprecated and which 0.2.0 removes.
#[test]
fn a_recording_of_version_0_is_read_the_same_with_one_note_on_standard_error() {
    let second = block(CASE, "toml layer-2");
    let second = DeTable::parse(&second).unwrap();
    let layer = second.get_ref();
    let history = at(layer, "history").unwrap().as_table().unwrap();
    let (folder, home) = fresh("selection-deprecated").unwrap();
    let made = made((&folder, &home), history, at(layer, "tree").unwrap()).unwrap();
    let written = std::fs::read_to_string(folder.join("run.jsonl")).unwrap();
    let older = written.replacen("\"format_version\":1", "\"format_version\":0", 1);
    let older = placed(&home, "run0.jsonl", &older).unwrap();
    let variables = [("HOME", home.as_path())];
    let asked = |recording: &OsStr, more: &[&str]| {
        let words = [OsStr::new("impact"), OsStr::new("--recording"), recording];
        let words = words.into_iter().chain(more.iter().map(OsStr::new));
        ran(
            env!("CARGO_BIN_EXE_ordy"),
            &words.collect::<Vec<_>>(),
            &folder,
            &variables,
        )
        .unwrap()
    };
    let no_test = ["--test", "tests/test_none.py"];

    let (of_own, of_older) = (
        asked(OsStr::new("run.jsonl"), &[]),
        asked(older.as_os_str(), &[]),
    );
    let refused = (
        asked(OsStr::new("run.jsonl"), &no_test),
        asked(older.as_os_str(), &no_test),
    );

    assert!(made.iter().all(|made| *made), "{made:?}");
    let codes = (of_own.status.code(), of_older.status.code());
    assert_eq!(codes, (Some(0), Some(0)));
    assert!(tests(&of_own).contains(&"tests/test_cart.py recorded".to_owned()));
    let fields = [
        "recording.name",
        "recording.unmodelled",
        "tests.tests.2.length",
    ];
    assert_eq!(held(&of_own, &fields).unwrap(), ["\"r1\"", "1", "3"]);
    let all = ["recording", "decision", "grounds", "tests", "causes"];
    assert_eq!(held(&of_older, &all).unwrap(), held(&of_own, &all).unwrap());
    let reason = |printed: &Output| (printed.status.code(), refusal(printed));
    let reasons = (reason(&refused.0), reason(&refused.1));
    let names_nothing = (Some(6), Some("names_nothing".to_owned()));
    assert_eq!(reasons, (names_nothing.clone(), names_nothing));
    let note = "note: the recording \"r1\" is of version 0 of its format, `recording.v0`, which is deprecated and which 0.2.0 removes. Write it at version 1, whose fields are the same.\n";
    let errors = [&of_own, &of_older, &refused.0, &refused.1].map(|printed| printed.stderr.clone());
    assert_eq!(
        errors,
        [b"".to_vec(), note.into(), b"".to_vec(), note.into()]
    );
}

/// The change's answer is the same whatever the cache holds, and the head asked as a revision of the history is answered as the working tree that holds the same files.
///
/// Scenario: a repository records `shop/orders.py`, which loads `shop/rates.py`, and a test of each, with an empty `shop/__init__.py`; then, in a second commit, an edited `rates.py`, the module `shop/fees.py`, which nothing loads, and a conftest over the tests. `impact --base HEAD~1` is asked with an empty cache, and again with what that run kept; `impact --at HEAD --base HEAD~1` with the same cache and with an empty one; and `impact --base HEAD~1` once `shop/fees.py` is written anew with the bytes it holds.
///
/// Expected behavior:
/// - each run exits `0`, and the first line names both tests, which both reach `rates.py` or the conftest, and `shop/fees.py` as a file that no test reaches;
/// - the second line is the first, byte for byte, and so is the line once a file is written anew with the same bytes;
/// - the two lines of the history are one another's, and their result is the first's save that it holds no `working`, which only a head of the working tree holds.
#[test]
fn a_change_is_answered_the_same_whatever_the_cache_holds_and_of_the_history_as_of_the_tree() {
    let (top, home) = fresh("impacted-cache").unwrap();
    let recorded = |files: &[(&str, &str)]| {
        for (path, text) in files {
            placed(&top, path, text).unwrap();
        }
        assert!(git(&top, &home, &["add", "--all"]).unwrap());
        let words = ["commit", "--quiet", "--no-verify", "-m", "step"];
        assert!(git(&top, &home, &words).unwrap());
    };
    assert!(git(&top, &home, &["init", "--quiet"]).unwrap());
    recorded(&[
        ("shop/__init__.py", ""),
        ("shop/orders.py", "from shop import rates\n"),
        ("shop/rates.py", "RATE = 1\n"),
        ("tests/test_orders.py", "from shop import orders\n"),
        ("tests/test_rates.py", "from shop import rates\n"),
    ]);
    let fees = ("shop/fees.py", "FEE = 1\n");
    recorded(&[
        ("shop/rates.py", "RATE = 2\n"),
        fees,
        ("tests/conftest.py", ""),
    ]);
    let (kept, empty) = (home.join("kept"), home.join("empty"));
    let asked = |words: &[&str], cache: &Path| {
        let variables = [("HOME", home.as_path()), ("ORDY_CACHE_DIR", cache)];
        let printed = ran(env!("CARGO_BIN_EXE_ordy"), words, &top, &variables).unwrap();
        assert_eq!(printed.status.code(), Some(0), "{words:?}");
        printed
    };
    let tree = ["impact", "--base", "HEAD~1"];
    let history = ["impact", "--at", "HEAD", "--base", "HEAD~1"];

    let cold = asked(&tree, &kept);
    let warm = asked(&tree, &kept);
    let (of_history, afresh) = (asked(&history, &kept), asked(&history, &empty));
    placed(&top, fees.0, fees.1).unwrap();
    let rewritten = asked(&tree, &kept);

    assert_eq!(
        tests(&cold),
        [
            "tests/test_orders.py reached",
            "tests/test_rates.py reached"
        ]
    );
    let fields = ["untested.files", "working"];
    assert_eq!(
        held(&cold, &fields).unwrap(),
        ["[\"shop/fees.py\"]", "true"]
    );
    assert_eq!(cold.stdout, warm.stdout);
    assert_eq!(cold.stdout, rewritten.stdout);
    assert_eq!(of_history.stdout, afresh.stdout);
    assert_eq!(held(&of_history, &fields[1..]).unwrap(), ["nothing"]);
    let all = ["base", "commit", "grounds", "suite", "tests", "causes"];
    assert_eq!(held(&of_history, &all).unwrap(), held(&cold, &all).unwrap());
}

/// A submodule in which something moved is a path that the change touches, and nothing that a recording shows of the submodule's own path explains it, so that the answer owes every test; one that is where the base has it is no change, checked out or not.
///
/// Scenario: a repository records five tests that load nothing, `tests/test_alone.py` and `tests/test_reads.py`, which opens `sub/data.txt`, among them, and the submodule `sub`, whose one commit holds `data.txt`; a recording of a whole run at that commit shows `test_reads.py` opening `sub/data.txt`, and `test_alone.py` checking `sub` and listing the top. `impact --base HEAD` is asked with it of the working tree, `test_alone.py` edited; then with `sub/data.txt` edited too, then with that edit recorded in the submodule, then with a file added there, not recorded. The repository records the submodule's new commit, and `impact --base HEAD~1` is asked of the working tree and of `--at HEAD`. Then `impact --base HEAD` is asked with nothing changed, and with `sub/data.txt` alone edited again; last, `sub` left an empty folder, as a clone that fetches no submodule leaves it, `impact --base HEAD` is asked.
///
/// Expected behavior:
/// - with `sub` where the base has it, the answer is narrowed and owes `tests/test_alone.py`, changed;
/// - with an edit, a commit or a new file in the submodule, and with the new commit recorded, of the tree and of the history, the answer is `everything`, by `unread` at `sub` alone;
/// - with nothing changed, and with `sub` left empty, the change is empty, narrowed, and owes nothing; with the submodule alone moved it is not empty, is `everything`, by `unread` at `sub`, and owes `tests/test_alone.py`, which checked `sub`.
#[test]
fn a_submodule_in_which_something_moved_is_a_changed_path_that_no_recording_explains() {
    let made = Submoduled::made("impacted-submodule", "sub").unwrap();
    let (top, sub) = (&made.top, &made.sub);
    let asked = |words: &[&str]| made.asked(words).unwrap();
    let record = ["commit", "--quiet", "--no-verify", "--all", "-m", "step"];
    let recorded = |folder: &Path| assert!(made.step(folder, &record).unwrap());

    placed(top, ALONE, "def test_alone():\n    assert 2\n").unwrap();
    let unmoved = asked(&["--base", "HEAD"]);
    placed(sub, "data.txt", "2\n").unwrap();
    let edited = asked(&["--base", "HEAD"]);
    recorded(sub);
    let moved = asked(&["--base", "HEAD"]);
    placed(sub, "more.txt", "3\n").unwrap();
    let added = asked(&["--base", "HEAD"]);
    std::fs::remove_file(sub.join("more.txt")).unwrap();
    recorded(top);
    let of_the_tree = asked(&["--base", "HEAD~1"]);
    let of_the_history = asked(&["--at", "HEAD", "--base", "HEAD~1"]);
    let clean = asked(&["--base", "HEAD"]);
    placed(sub, "data.txt", "4\n").unwrap();
    let alone_moved = asked(&["--base", "HEAD"]);
    std::fs::remove_dir_all(sub).unwrap();
    std::fs::create_dir(sub).unwrap();
    let left_empty = asked(&["--base", "HEAD"]);

    let owed = vec![format!("{ALONE} changed")];
    let narrowed = "\"narrowed\" nothing nothing nothing nothing".to_owned();
    assert_eq!(unmoved, (narrowed, owed.clone()));
    let everything = "\"everything\" \"unread\" [\"sub\"] nothing nothing".to_owned();
    let answers = [edited, moved, added, of_the_tree, of_the_history];
    for (at, answer) in answers.into_iter().enumerate() {
        assert_eq!(answer, (everything.clone(), owed.clone()), "{at}");
    }
    let checked = vec![format!("{ALONE} recorded")];
    assert_eq!(alone_moved, (everything, checked));
    let empty = "\"narrowed\" nothing nothing nothing true".to_owned();
    assert_eq!(
        [clean, left_empty],
        [(empty.clone(), vec![]), (empty, vec![])]
    );
}

/// A change of which git lists nothing is empty and owes no test for a file that may load any file; a policy that moved in a file that git ignores is no empty change, since the rules of the answer are other than the base's.
///
/// Scenario: a repository whose `.gitignore` names `*.log` and `ordy.toml` records `shop/plugins.py`, which loads a module by a name that it makes as it runs, and `tests/test_plugins.py`, which loads it. `impact --base HEAD` is asked as it stands, of the working tree and of `--at HEAD`; with `debug.log` written, which git ignores; with `shop/plugins.py` written again with its own text; and with an `ordy.toml` written that owes a test on every change. With that gone, `tests/data.txt` is written, which git lists.
///
/// Expected behavior:
/// - the first four are empty, narrowed, with no ground, and owe nothing;
/// - with the policy the change is not empty: it is `everything`, by the input at `ordy.toml`, and owes the test;
/// - with the file that git lists it is not empty, and owes the test for the call.
#[test]
fn a_change_that_git_lists_nothing_of_is_empty_and_a_policy_that_moved_is_none() {
    let (top, home) = fresh("impacted-empty").unwrap();
    let plugins = "import importlib\n\nloaded = importlib.import_module(name())\n";
    let files = [
        (".gitignore", "*.log\nordy.toml\n"),
        ("shop/__init__.py", ""),
        ("shop/plugins.py", plugins),
        ("tests/test_plugins.py", "import shop.plugins\n"),
    ];
    assert!(committed(&top, &home, &files).unwrap());
    let variables = [("HOME", home.as_path())];
    let asked = |words: &[&str]| {
        let words: Vec<&str> = ["impact"].iter().chain(words).copied().collect();
        let printed = ran(env!("CARGO_BIN_EXE_ordy"), &words, &top, &variables).unwrap();
        let fields = ["untouched", "decision", "grounds.0.by", "suite.owed"];
        held(&printed, &fields).unwrap().join(" ")
    };
    let of_the_tree = || asked(&["--base", "HEAD"]);
    let policy = "format_version = 1\n\n[[impact.owes]]\ntests = \"//tests/test_plugins.py\"\nwhy = \"It reads all.\"\n";

    let as_it_is = of_the_tree();
    let of_the_history = asked(&["--at", "HEAD", "--base", "HEAD"]);
    placed(&top, "debug.log", "noise\n").unwrap();
    let ignored = of_the_tree();
    placed(&top, "shop/plugins.py", plugins).unwrap();
    let written_again = of_the_tree();
    let own = placed(&top, "ordy.toml", policy).unwrap();
    let policed = of_the_tree();
    std::fs::remove_file(own).unwrap();
    placed(&top, "tests/data.txt", "1\n").unwrap();
    let listed = of_the_tree();

    for (at, answer) in [as_it_is, of_the_history, ignored, written_again]
        .iter()
        .enumerate()
    {
        assert_eq!(answer, "true \"narrowed\" nothing 0", "{at}");
    }
    assert_eq!(policed, "nothing \"everything\" \"input\" 1");
    assert_eq!(listed, "nothing \"everything\" \"unread\" 1");
}

/// A submodule that one of the two trees holds and the other does not is a path that the change touches, whichever of them holds it, and nothing that a recording shows of the submodule's own path, of a file in it or of a list of its folder explains it.
///
/// Scenario: a repository records five tests that load nothing and the submodule `sub`, and a recording of a whole run at that commit shows `tests/test_alone.py` checking `sub` and listing the top, and another test opening `sub/data.txt`. `sub` is taken from the disk and the index; and once that is recorded, a repository is made at `sub` again and added. `impact` is asked with the recording after each of the two: of the working tree against `HEAD`, and, once the step is recorded, of `--at HEAD` against `HEAD~1`.
///
/// Expected behavior:
/// - each of the four answers is `everything`, by `unread` at `sub` alone, and owes `tests/test_alone.py`, by the recording.
#[test]
fn a_submodule_that_one_tree_alone_holds_is_a_changed_path_that_no_recording_explains() {
    let made = Submoduled::made("impacted-submodule-alone", "sub").unwrap();
    let both_ways = || {
        assert!(made.step(&made.top, &["add", "--all"]).unwrap());
        let of_the_tree = made.asked(&["--base", "HEAD"]).unwrap();
        let record = ["commit", "--quiet", "--no-verify", "-m", "step"];
        assert!(made.step(&made.top, &record).unwrap());
        let of_the_history = made.asked(&["--at", "HEAD", "--base", "HEAD~1"]).unwrap();
        [of_the_tree, of_the_history]
    };

    std::fs::remove_dir_all(&made.sub).unwrap();
    let removed = both_ways();
    assert!(committed(&made.sub, &made.home, &[("data.txt", "1\n")]).unwrap());
    let added = both_ways();

    let everything = "\"everything\" \"unread\" [\"sub\"] nothing nothing".to_owned();
    let answer = (everything, vec![format!("{ALONE} recorded")]);
    assert_eq!(removed, [answer.clone(), answer.clone()]);
    assert_eq!(added, [answer.clone(), answer]);
}
