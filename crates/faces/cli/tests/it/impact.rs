// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `impact`: its goldens over a stand-in, the examples of its page among them, and what `--out` writes; `given.rs` holds what the stand-ins answer, that of the census among them.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use ordy_cli::{Form, Stream, Tree, answer, tree};
use run::InMemory;
use run::impacted::{Impacted, Unimpacted, Unresolved};

use given::{chained, empty, example, idle, long, narrowed};

mod given;

pub(crate) use given::planted;

/// The page of the impact, whose example lines are goldens.
const PAGE: &str = include_str!("../../../../../docs/spec/impact.md");

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// Returns the tree over a stand-in that answers the current folder's change, against the default branch, as `answer` says, with the test at `test` asked about where one is.
fn of_the_page(test: Option<&str>, answer: Result<Impacted, Unimpacted>) -> Tree {
    tree(Arc::new(InMemory::new().with_impact(
        ".",
        (None, None, test),
        answer,
    )))
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens/impact");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// Every answer of the leaf `impact` is its golden, in the form of the line and in its rendering; a result exits `0` whatever it holds, and a refusal with its class.
///
/// Scenario: eight cases are answered twice, as they are and with `--human`: `impact` on the tree of the page's example; that change asked about `tests/test_orders.py`, with its chain; a change whose lists are longer than 20, against `--base main`, its tests reached through files that the change leaves alone, files that may load any file, a file whose call loads a module whose name it does not work out and such a call of the test itself; a change that reaches nothing; an empty change, whose policy owes one test; a change narrowed by a recording, which surely reaches one test and owes others for the loads of more files and calls than the answer names; `impact` with no default branch, which offers `origin/main`; and `describe impact`; each text is compared with its golden.
///
/// Expected behavior:
/// - the line is the golden under `goldens/impact/json/`, and the rendering the golden under `goldens/impact/human/`, to the byte;
/// - the exit is `3` with no default branch, and `0` for every other;
/// - the line goes to standard output, and the rendering to standard output for a result and to standard error for the refusal.
#[test]
fn every_answer_of_the_leaf_impact_is_its_golden_and_a_result_exits_zero() {
    let orders = "tests/test_orders.py";
    let reaching = of_the_page(None, Ok(example()));
    let one = of_the_page(Some(orders), Ok(chained()));
    let many = tree(Arc::new(InMemory::new().with_impact(
        ".",
        (None, Some("main"), None),
        Ok(long()),
    )));
    let nothing = of_the_page(None, Ok(idle("origin/main", 214)));
    let no_base = Unresolved::NoDefaultBase {
        folder: ".".to_owned(),
        remote: "origin".to_owned(),
        branches: vec!["origin/main".to_owned()],
    };
    let no_base = of_the_page(None, Err(no_base.into()));
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let untouched = of_the_page(None, Ok(empty()));
    let few = of_the_page(None, Ok(narrowed()));
    let cases: [(&str, &Tree, &[&str], u8); 8] = [
        ("reached", &reaching, &["impact"], 0),
        ("one-test", &one, &["impact", "--test", orders], 0),
        ("many", &many, &["impact", "--base", "main"], 0),
        ("nothing", &nothing, &["impact"], 0),
        ("empty", &untouched, &["impact"], 0),
        ("narrowed", &few, &["impact"], 0),
        ("no-default-base", &no_base, &["impact"], 3),
        ("described", &reaching, &["describe", "impact"], 0),
    ];
    let mut differ = Vec::new();

    for (case, tree, line, exit) in cases {
        for form in [Form::Json, Form::Human] {
            let mut line: Vec<String> = line.iter().map(|word| (*word).to_owned()).collect();
            if form == Form::Human {
                line.push("--human".to_owned());
            }
            let answered = answer(tree, &line, None, AT);
            let stream = if form == Form::Human && exit != 0 {
                Stream::Error
            } else {
                Stream::Output
            };
            assert_eq!(
                (answered.exit(), answered.stream()),
                (exit, stream),
                "{case}"
            );
            let path = golden(case, form);
            if overwrite {
                std::fs::write(&path, answered.text()).unwrap();
            } else if std::fs::read_to_string(&path).ok().as_deref()
                != Some(answered.text().as_str())
            {
                differ.push(path.display().to_string());
            }
        }
    }

    assert!(
        differ.is_empty(),
        "These goldens differ from what the leaf answers: {differ:#?}. Read the change, then run with `GOLDENS=overwrite` to write them again."
    );
}

/// The two example lines of the impact's page are the goldens of their cases.
///
/// Scenario: the page's example of a change's tests and its example of one test are sought in the goldens of `reached` and of `one-test`.
///
/// Expected behavior:
/// - each golden is one line, ended by its line feed, and the page holds it whole.
#[test]
fn the_two_example_lines_of_the_impact_s_page_are_the_goldens_of_their_cases() {
    for case in ["reached", "one-test"] {
        let line = std::fs::read_to_string(golden(case, Form::Json)).unwrap();

        assert_eq!(line.find('\n'), Some(line.len() - 1), "{case}");
        assert!(
            PAGE.contains(line.as_str()),
            "the page does not hold the line of `{case}`"
        );
    }
}

/// `--out` writes the decision's record and the tests to run, in place of an earlier answer's; where it cannot, the line is refused `unwritable_output` and no earlier list of tests is left.
///
/// Scenario: under cargo's folder for test files, a folder holds an earlier answer's `tests.txt`; the page's change, of the working tree, whose changed `shop/rates.py` the engine gives a digest, is asked with `--out` naming it; then a second folder holds an earlier `tests.txt` and a folder named `decision.json`, which no file can be moved onto, and the change is asked with `--out` naming that.
///
/// Expected behavior:
/// - the first exits `0`, and the folder holds `decision.json`, one line, `everything`, with the suite's 214 tests as its `suite` and the digest of `shop/rates.py` in 64 digits, and `tests.txt`, the suite's 214 tests, a line each;
/// - the second is refused `unwritable_output`, exit `1`, naming the folder; and its folder holds no `tests.txt`, nor any file half written.
#[test]
fn out_writes_the_decision_and_the_tests_and_leaves_no_earlier_list_where_it_cannot() {
    let room = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("impact-out");
    let (written, locked) = (room.join("written"), room.join("locked"));
    let _ = std::fs::remove_dir_all(&room);
    std::fs::create_dir_all(locked.join("decision.json")).unwrap();
    std::fs::create_dir_all(&written).unwrap();
    for folder in [&written, &locked] {
        std::fs::write(folder.join("tests.txt"), "tests/test_old.py\n").unwrap();
    }
    let digested = Impacted {
        changed: vec!["shop/rates.py".to_owned()],
        digests: Some(BTreeMap::from([("shop/rates.py".to_owned(), [0xab; 32])])),
        ..example()
    };
    let page = of_the_page(None, Ok(digested));
    let asked = |folder: &PathBuf| {
        let line = ["impact", "--out", &folder.display().to_string()].map(str::to_owned);
        answer(&page, &line, None, AT)
    };

    let wrote = asked(&written);
    let refused = asked(&locked);

    assert_eq!(wrote.exit(), 0, "{}", wrote.text());
    let decision = std::fs::read_to_string(written.join("decision.json")).unwrap();
    let tests = std::fs::read_to_string(written.join("tests.txt")).unwrap();
    assert_eq!(decision.lines().count(), 1);
    assert!(
        decision.contains(r#""decision":"everything""#),
        "{decision}"
    );
    let record = formats::Decision::read(&decision).unwrap();
    let suite: Vec<String> = tests.lines().map(str::to_owned).collect();
    assert_eq!(record.suite, Some(suite));
    assert!(
        decision.contains(&format!(
            r#""digests":{{"shop/rates.py":"{}"}}"#,
            "ab".repeat(32)
        )),
        "{decision}"
    );
    assert_eq!(
        (tests.lines().count(), tests.lines().next()),
        (214, Some("tests/test_0000.py"))
    );
    assert_eq!(refused.exit(), 1, "{}", refused.text());
    assert!(
        refused.text().contains(r#""reason":"unwritable_output""#),
        "{}",
        refused.text()
    );
    let mut left: Vec<String> = std::fs::read_dir(&locked)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, ["decision.json"]);
}

/// Where `--out` cannot take an earlier list of tests away it empties it, it never leaves this answer's record beside no list, and a list that can be neither taken away nor emptied stays as it was.
///
/// Scenario: under cargo's folder for test files, a folder that cannot be written to holds an earlier `tests.txt` and `decision.json`; a second folder holds an earlier `tests.txt` and a folder named `.tests.txt.partial`, where the list is first written; a third, which cannot be written to, holds a folder named `tests.txt`. The page's change is asked with `--out` naming each.
///
/// Expected behavior:
/// - each is refused `unwritable_output`, exit `1`;
/// - the first folder's `tests.txt` is empty, and its `decision.json` is the earlier one;
/// - the second folder holds no `tests.txt` and no `decision.json`;
/// - the third folder's `tests.txt` is still a folder.
#[cfg(unix)]
#[test]
fn out_empties_a_list_that_it_cannot_take_away_and_leaves_no_record_beside_no_list() {
    use std::os::unix::fs::PermissionsExt as _;

    let room = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("impact-out-sealed");
    let (sealed, blocked, held) = (room.join("sealed"), room.join("blocked"), room.join("held"));
    let mode = |folder: &PathBuf, mode: u32| {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    for folder in [&sealed, &held] {
        if folder.exists() {
            mode(folder, 0o755);
        }
    }
    let _ = std::fs::remove_dir_all(&room);
    std::fs::create_dir_all(blocked.join(".tests.txt.partial")).unwrap();
    std::fs::create_dir_all(held.join("tests.txt")).unwrap();
    std::fs::create_dir_all(&sealed).unwrap();
    for folder in [&sealed, &blocked] {
        std::fs::write(folder.join("tests.txt"), "tests/test_old.py\n").unwrap();
    }
    std::fs::write(sealed.join("decision.json"), "{}\n").unwrap();
    mode(&sealed, 0o555);
    mode(&held, 0o555);
    let page = of_the_page(None, Ok(example()));
    let asked = |folder: &PathBuf| {
        let line = ["impact", "--out", &folder.display().to_string()].map(str::to_owned);
        answer(&page, &line, None, AT)
    };

    let refused = [&sealed, &blocked, &held].map(asked);

    let left = (
        std::fs::read_to_string(sealed.join("tests.txt")).unwrap(),
        std::fs::read_to_string(sealed.join("decision.json")).unwrap(),
        blocked.join("tests.txt").exists() || blocked.join("decision.json").exists(),
        held.join("tests.txt").is_dir(),
    );
    mode(&sealed, 0o755);
    mode(&held, 0o755);
    for answered in &refused {
        assert_eq!(answered.exit(), 1, "{}", answered.text());
        let text = answered.text();
        assert!(text.contains(r#""reason":"unwritable_output""#), "{text}");
    }
    assert_eq!(left, (String::new(), "{}\n".to_owned(), false, true));
}

/// `--out` that names a folder past the system's limit, which no system makes, is refused `unwritable_output` on every system, with what the system said.
///
/// Scenario: under cargo's folder for test files, in a folder made empty, the page's change is asked with `--out` naming a folder of 300 letters, longer than any system names, and then a path of 2,100 folders of one letter, longer than 4,096 bytes, the most that a system names whole; the system is asked to make each folder too.
///
/// Expected behavior:
/// - the system makes neither, as too long, and the folder made empty stays so;
/// - each line is refused `unwritable_output`, exit `1`, its `why` what the system said.
#[test]
fn out_past_the_system_s_limit_is_refused_unwritable_on_every_system() {
    let room = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("impact-out-past-the-limit");
    let _ = std::fs::remove_dir_all(&room);
    std::fs::create_dir_all(&room).unwrap();
    let folders = [room.join("n".repeat(300)), room.join("a/".repeat(2_100))];
    let page = of_the_page(None, Ok(example()));

    let made = folders.each_ref().map(std::fs::create_dir_all);
    let refused = folders.each_ref().map(|folder| {
        let line = ["impact", "--out", &folder.display().to_string()].map(str::to_owned);
        answer(&page, &line, None, AT)
    });

    for told in &made {
        let said = told.as_ref().map_err(std::io::Error::kind);
        assert_eq!(said, Err(std::io::ErrorKind::InvalidFilename));
    }
    assert_eq!(std::fs::read_dir(&room).unwrap().count(), 0);
    for (answered, told) in refused.iter().zip(made) {
        let why = told.unwrap_err().to_string();
        assert_eq!(answered.exit(), 1, "{}", answered.text());
        let text = answered.text();
        assert!(text.contains(r#""reason":"unwritable_output""#), "{text}");
        assert!(text.contains(&format!(r#""why":"{why}""#)), "{text}");
    }
}
