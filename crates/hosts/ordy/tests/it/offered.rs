// SPDX-License-Identifier: MIT OR Apache-2.0
//! The next actions of the questions run as written by the program over a repository that `git` made: each the same question as asked, narrowed or moved on, and the set offered in place of one that names nothing with each walk's point kept (section 5 of `docs/spec/questions.md`).

use std::path::Path;

use formats::{Outcome, Output};

use crate::lines::as_written;
use crate::profile::{Made, fresh, placed, ran};

/// How many files `pkg/c.py` imports beside `httpx`, so that a reach of `app.py` holds more than 100 files and its list is cut.
const MANY: usize = 110;

/// Writes at `top` the files of the hub: `app.py` imports `pkg.a` and `pkg.side`; `pkg/a.py` imports `pkg.b`, and `pkg/b.py` and `pkg/side.py` each `pkg.c`; `pkg/c.py` imports `httpx` and each of `pkg/m000.py` to `pkg/m109.py`; `tests/test_app.py` imports `app`.
///
/// # Errors
///
/// Where a file cannot be written.
fn hub(top: &Path) -> std::io::Result<()> {
    let mut c = String::from("import httpx\n");
    for at in 0..MANY {
        c.extend([format!("import pkg.m{at:03}\n")]);
        placed(top, &format!("pkg/m{at:03}.py"), "")?;
    }
    let files = [
        ("pyproject.toml", "[project]\nname = \"hub\"\n"),
        ("app.py", "import pkg.a\nimport pkg.side\n"),
        ("pkg/__init__.py", ""),
        ("pkg/a.py", "import pkg.b\n"),
        ("pkg/b.py", "import pkg.c\n"),
        ("pkg/side.py", "import pkg.c\n"),
        ("pkg/c.py", c.as_str()),
        ("tests/test_app.py", "import app\n"),
    ];
    for (path, text) in files {
        placed(top, path, text)?;
    }
    Ok(())
}

/// Returns the line that the program printed for `line`, run as written in `top`, as the user whose home is `home`; `None` where it printed no line.
fn answered(line: &str, top: &Path, home: &Path) -> Option<Output> {
    let printed = as_written(line, top, home);
    Output::read(&String::from_utf8_lossy(&printed.stdout)).ok()
}

/// Returns whether `output` carries a result.
fn answers(output: &Output) -> bool {
    matches!(output.outcome(), Outcome::Result { .. })
}

/// Returns the commands of the next actions of `output` that ask a question, leaving out the descriptions and the list of the tree.
fn offered(output: &Output) -> Vec<String> {
    output
        .next_actions()
        .iter()
        .map(|action| action.command.clone())
        .filter(|command| !command.starts_with("ordy describe"))
        .collect()
}

/// Returns the total of the files of the result of `output`, or nothing where it carries none.
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "the method's path names a type of `serde_json`, which the program's tests do not depend on"
)]
fn total(output: &Output) -> Option<u64> {
    let value = output.value();
    let files = value.get("result").and_then(|result| result.get("files"));
    files
        .and_then(|files| files.get("total"))
        .and_then(|total| total.as_u64())
}

/// Returns the files that the hops of the witness of the result of `output` reach, in its order.
fn reached(output: &Output) -> Vec<String> {
    let value = output.value();
    let result = value.get("result");
    let witness = result.and_then(|result| result.get("witness"));
    witness
        .and_then(|witness| witness.get("hops"))
        .and_then(|hops| hops.as_array())
        .into_iter()
        .flatten()
        .filter_map(|hop| hop.get("imports").and_then(|file| file.as_str()))
        .map(str::to_owned)
        .collect()
}

/// Returns the text of the result of `output` at `key`, or nothing.
fn text(output: &Output, key: &str) -> Option<String> {
    let value = output.value();
    let result = value.get("result").and_then(|result| result.get(key));
    result.and_then(|text| text.as_str()).map(str::to_owned)
}

/// Each next action that a question offers runs as written and asks the same question, narrowed or moved on, with the point and the set avoided that it was asked with.
///
/// Scenario: in a repository that `git` made, `app.py` reaches `httpx` through `pkg/side.py` and `pkg/c.py`, and through `pkg/a.py`, `pkg/b.py` and `pkg/c.py`; `pkg/c.py` imports 110 files more. The program is asked `reach app.py --when at-import --avoiding pkg/m000.py`, `why app.py --to ext:httpx --when at-import --avoiding pkg/m000.py` and `reach app.py --only pkg/m00.py`, and each next action that asks a question is run as written, by `bash` in the repository.
///
/// Expected behavior:
/// - the repository is made, and the reach is cut: it holds more than 100 files;
/// - the reach offers its source files and its test files, each with `--when at-import` and `--avoiding //pkg/m000.py`; each runs to a result up to `at-import`, and the two totals add up to the reach's total;
/// - the witness runs through `pkg/side.py`; another route is offered that avoids `//pkg/m000.py union //pkg/side.py` up to `at-import`, and its witness reaches neither, through `pkg/a.py`; what loads `httpx` is offered up to `at-import`, avoiding `//pkg/m000.py`, and runs to a result;
/// - the kept set that names nothing is refused `names_nothing`, and offers the same question kept to each of its nearest files, `pkg/m000.py` first; each runs to a result whose files are that one file at most.
#[test]
fn each_next_action_of_a_question_runs_as_written_and_asks_the_same_question() {
    let (top, home) =
        fresh("offered").unwrap_or_else(|error| panic!("the room is not made: {error}"));
    let _made = Made(vec![top.clone(), home.clone()]);
    hub(&top).unwrap_or_else(|error| panic!("the files are not written: {error}"));
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let ask = |line: &str| answered(line, &top, &home);
    let each = |output: &Output| -> Vec<Output> {
        offered(output)
            .iter()
            .filter_map(|line| ask(line))
            .collect()
    };

    let reach = ask("ordy reach app.py --when at-import --avoiding pkg/m000.py").unwrap();
    let why =
        ask("ordy why app.py --to ext:httpx --when at-import --avoiding pkg/m000.py").unwrap();
    let nothing = ask("ordy reach app.py --only pkg/m00.py").unwrap();
    let (narrowed, moved, nearest) = (each(&reach), each(&why), each(&nothing));

    assert!(made.status.success());
    let asked_total = total(&reach).unwrap_or_default();
    assert!(asked_total > 100, "{asked_total}");
    assert_eq!(
        offered(&reach),
        [
            "ordy reach //app.py --when at-import --avoiding //pkg/m000.py --only kind:source",
            "ordy reach //app.py --when at-import --avoiding //pkg/m000.py --only kind:test",
        ]
    );
    assert_eq!(narrowed.len(), 2);
    assert!(
        narrowed
            .iter()
            .all(|output| text(output, "when").as_deref() == Some("at-import"))
    );
    let parts: u64 = narrowed.iter().filter_map(total).sum();
    assert_eq!(parts, asked_total);

    assert_eq!(
        reached(&why).first().map(String::as_str),
        Some("pkg/side.py")
    );
    assert_eq!(
        offered(&why),
        [
            "ordy why //app.py --to ext:httpx --when at-import --avoiding '//pkg/m000.py union //pkg/side.py'",
            "ordy dependents ext:httpx --when at-import --avoiding //pkg/m000.py",
        ]
    );
    let route = moved.first().map_or_else(Vec::new, reached);
    assert_eq!(route.first().map(String::as_str), Some("pkg/a.py"));
    assert!(
        !route
            .iter()
            .any(|file| file == "pkg/side.py" || file == "pkg/m000.py"),
        "{route:?}"
    );
    assert!(
        moved
            .iter()
            .all(|output| text(output, "when").as_deref() == Some("at-import"))
    );
    assert_eq!(moved.len(), 2);
    assert!(moved.get(1).is_some_and(answers));

    assert!(!answers(&nothing));
    let nearest_lines = offered(&nothing);
    assert_eq!(
        nearest_lines.first().map(String::as_str),
        Some("ordy reach //app.py --only //pkg/m000.py")
    );
    assert_eq!(nearest.len(), nearest_lines.len());
    assert!(
        nearest
            .iter()
            .all(|output| total(output).is_some_and(|total| total <= 1))
    );
}

/// The set offered in place of one that names nothing keeps the point of each walk that it holds, and runs as written to a result of that walk.
///
/// Scenario: in a repository that `git` made, `pkg/a.py` imports `pkg.b`, and `pkg/b.py` imports `pkg.c`. The program is asked `reach 'reach(pkg/b.py union pkg/b.pyx, when=at-import)'`, whose `pkg/b.pyx` names nothing and is nearest to `pkg/b.py`; and its first next action is run as written, by `bash` in the repository.
///
/// Expected behavior:
/// - the question is refused, and its first next action is `ordy reach 'reach(//pkg/b.py, when=at-import)'`, the repeated operand written once and the point kept;
/// - that action runs to a result whose set is `reach(reach(//pkg/b.py, when=at-import))`.
#[test]
fn an_offer_keeps_the_point_of_each_walk_that_it_holds() {
    let (top, home) =
        fresh("offered-point").unwrap_or_else(|error| panic!("the room is not made: {error}"));
    let _made = Made(vec![top.clone(), home.clone()]);
    let files = [
        ("pyproject.toml", "[project]\nname = \"point\"\n"),
        ("pkg/__init__.py", ""),
        ("pkg/a.py", "import pkg.b\n"),
        ("pkg/b.py", "import pkg.c\n"),
        ("pkg/c.py", ""),
    ];
    for (path, text) in files {
        placed(&top, path, text).unwrap_or_else(|error| panic!("{path} is not written: {error}"));
    }
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let ask = |line: &str| answered(line, &top, &home);

    let refused = ask("ordy reach 'reach(pkg/b.py union pkg/b.pyx, when=at-import)'").unwrap();
    let first = offered(&refused).first().cloned().unwrap_or_default();
    let again = ask(&first);

    assert!(made.status.success());
    assert!(!answers(&refused));
    assert_eq!(first, "ordy reach 'reach(//pkg/b.py, when=at-import)'");
    assert_eq!(
        again
            .and_then(|output| text(&output, "selector"))
            .as_deref(),
        Some("reach(reach(//pkg/b.py, when=at-import))")
    );
}
