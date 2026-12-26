// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaves `why`, `reach` and `dependents` on the program's tree over an engine in memory: how their options are read, what their arguments carry, the revision that they are asked at and their refusals (sections 1 and 4 of `docs/spec/questions.md`); their next actions in `next`, `kept` and, at a revision, `revision`; and the leaf `query`, in `query`.

use std::ffi::OsStr;
use std::sync::Arc;

use ::run::{
    Chain, Counted, Found, Given, Hop, HopWord, InMemory, Members, Question, Sure, Unanswered,
    Witness,
};
use serde_json::json;

use crate::{Answered, answer, tree};

mod kept;
mod next;
mod query;
mod revision;

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// The current folder, as the engine in memory keys what it answers.
const HERE: &str = ".";

/// The commit that a question asked at a revision read, by the id that its history gives it.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// Returns the answer of the program's tree over `engine` to `line`, split at each space.
fn asked(engine: InMemory, line: &str) -> Answered {
    let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
    answer(&tree(Arc::new(engine)), &words, None, AT)
}

/// Returns the reason of the refusal of `answered`, its details and its exit; or `ok` and its exit for a result.
fn told(answered: &Answered) -> (String, String, u8) {
    let line = answered.output().value();
    let reason = line["error"]["reason"].as_str().unwrap_or("ok").to_owned();
    (
        reason,
        line["error"]["details"].to_string(),
        answered.exit(),
    )
}

/// Returns the arguments of the line of `answered`, as text.
fn args(answered: &Answered) -> String {
    answered.output().value()["args"].to_string()
}

/// Returns the commands of the next actions of `answered`.
fn next(answered: &Answered) -> Vec<String> {
    answered
        .output()
        .next_actions()
        .iter()
        .map(|action| action.command.clone())
        .collect()
}

/// Returns the question of `asked`, with the second set `to`.
fn to(asked: &str, to: &str) -> Question {
    Question {
        asked: asked.to_owned(),
        to: Some(to.to_owned()),
        ..Question::default()
    }
}

/// Returns the question of `asked` alone.
fn of(asked: &str) -> Question {
    Question {
        asked: asked.to_owned(),
        ..Question::default()
    }
}

/// Returns the hop from `file` into `imports`, certain, at import, by an import statement.
fn hop(file: &str, imports: &str) -> Hop {
    Hop {
        file: file.to_owned(),
        line: Some(1),
        imports: imports.to_owned(),
        sure: Sure::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    }
}

/// Returns the chain from `a.py` to `end` along `nodes`, the route's nodes after `a.py`, or none where `nodes` is none, with `found` as what its sets name.
fn chain(end: &str, nodes: Option<&[&str]>, found: Found) -> Chain {
    let witness = nodes.map(|nodes| {
        let mut from = "a.py";
        let hops = nodes
            .iter()
            .map(|node| {
                let made = hop(from, node);
                from = node;
                made
            })
            .collect();
        Witness {
            sure: Sure::Certain,
            weakest: Some(HopWord::AtImport),
            start: "a.py".to_owned(),
            end: end.to_owned(),
            hops,
        }
    });
    Chain {
        from: "//a.py".to_owned(),
        to: format!("//{end}"),
        when: "mentioned".to_owned(),
        avoiding: None,
        witness,
        unresolved: None,
        found,
    }
}

/// Returns what was found of the sets `asked` and `to`.
fn found(asked: Option<&str>, to: Option<&str>) -> Found {
    Found {
        asked: asked.map(str::to_owned),
        to: to.map(str::to_owned),
        given: Given::default(),
    }
}

/// A value option takes the word after it or the text after its `=`, a value that begins with `-` only after `=`, and the line's arguments carry each part by the option's name less its `--`.
///
/// Scenario: on an engine that answers `why a.py --to b.py` and `why a.py --to -b.py`, the lines `why a.py --to b.py`, `why a.py --to=b.py`, `why a.py --to=-b.py` and `reach a.py --when=at-import --only kind:source --exclude=x.py --avoiding y.py` are answered.
///
/// Expected behavior:
/// - the first two ask the same question, and are answered with a result whose `args` are `from` `a.py` and `to` `b.py`;
/// - the third asks of `-b.py`, and its `args` carry `to` `-b.py`;
/// - the last carries `from`, `when`, `only`, `exclude` and `avoiding`, in the order of the line.
#[test]
fn a_value_option_takes_the_next_word_or_the_text_after_its_equals_sign() {
    let engine = || {
        InMemory::new()
            .with_why(
                HERE,
                to("a.py", "b.py"),
                Ok(chain("b.py", None, found(None, None))),
            )
            .with_why(
                HERE,
                to("a.py", "-b.py"),
                Ok(chain("b.py", None, found(None, None))),
            )
    };

    let spaced = asked(engine(), "why a.py --to b.py");
    let joined = asked(engine(), "why a.py --to=b.py");
    let dashed = asked(engine(), "why a.py --to=-b.py");
    let reach = asked(
        InMemory::new(),
        "reach a.py --when=at-import --only kind:source --exclude=x.py --avoiding y.py",
    );

    assert_eq!(told(&spaced).0, "ok");
    assert_eq!(args(&spaced), r#"{"from":"a.py","to":"b.py"}"#);
    assert_eq!(spaced.text(), joined.text());
    assert_eq!(told(&dashed).0, "ok");
    assert_eq!(args(&dashed), r#"{"from":"a.py","to":"-b.py"}"#);
    assert_eq!(
        args(&reach),
        r#"{"from":"a.py","when":"at-import","only":"kind:source","exclude":"x.py","avoiding":"y.py"}"#
    );
}

/// An option given twice or with no value, an option of another leaf, and a line that lacks what its leaf asks for are refused before the engine is asked.
///
/// Scenario: on an engine that answers nothing, the lines `why a.py --to b.py --to c.py`, `why a.py --to`, `why a.py --to=`, `reach a.py --when=`, `why a.py --to -b.py`, `reach a.py --to b.py`, `why a.py`, `why --to b.py`, `dependents` and `reach --when at-import` are answered; then `why a.py --to` under the setting `loud`.
///
/// Expected behavior:
/// - the first is refused `invalid_option_use`, `--to` given `twice`, and the next three with `no_value`, `--to`, `--to` and `--when`, an `=` followed by nothing being no value, each exiting `2`;
/// - in `why a.py --to -b.py`, `-b.py` is an option and no value, and is refused `unknown_option` first, exiting `2`;
/// - `reach` with `--to` is refused `unknown_option`, which `why` alone takes, exiting `2`;
/// - `why a.py` lacks `--to`, `why --to b.py` lacks `<from>`, `dependents` lacks `<to>` and `reach --when at-import` lacks `<from>`, each `missing_option`, exiting `2`;
/// - under the setting `loud`, `why a.py --to` is refused `invalid_setting` first, exiting `2`.
#[test]
fn a_misused_option_and_a_missing_part_are_refused_before_the_engine_is_asked() {
    let refused = |line: &str| told(&asked(InMemory::new(), line));
    let usage = |option: &str, why: &str| {
        (
            "invalid_option_use".to_owned(),
            format!(r#"{{"option":"{option}","why":"{why}"}}"#),
            2,
        )
    };
    let missing = |option: &str| {
        (
            "missing_option".to_owned(),
            format!(r#"{{"option":"{option}"}}"#),
            2,
        )
    };

    assert_eq!(
        refused("why a.py --to b.py --to c.py"),
        usage("--to", "twice")
    );
    assert_eq!(refused("why a.py --to"), usage("--to", "no_value"));
    assert_eq!(refused("why a.py --to="), usage("--to", "no_value"));
    assert_eq!(refused("reach a.py --when="), usage("--when", "no_value"));
    let dashed = refused("why a.py --to -b.py");
    assert_eq!(
        (dashed.0.as_str(), dashed.1.as_str(), dashed.2),
        ("unknown_option", r#"{"option":"-b.py"}"#, 2)
    );
    let unknown = refused("reach a.py --to b.py");
    assert_eq!((unknown.0.as_str(), unknown.2), ("unknown_option", 2));
    assert_eq!(refused("why a.py"), missing("--to"));
    assert_eq!(refused("why --to b.py"), missing("<from>"));
    assert_eq!(refused("dependents"), missing("<to>"));
    assert_eq!(refused("reach --when at-import"), missing("<from>"));
    let words: Vec<String> = ["why", "a.py", "--to"].map(str::to_owned).to_vec();
    let program = tree(Arc::new(InMemory::new()));
    let loud = answer(&program, &words, Some(OsStr::new("loud")), AT);
    assert_eq!(
        (told(&loud).0.as_str(), loud.exit()),
        ("invalid_setting", 2)
    );
}

/// A question takes `--at` once, with a value, and is asked at the revision that it names: its arguments carry the name as it was given, its answer says the commit that it read by its id, and a revision that the history does not hold is refused as the engine refuses it.
///
/// Scenario: on an engine that answers `reach a.py` with a reach that says it read the commit [`COMMIT`] and `why a.py --to b.py` with a chain that says no commit, and that refuses the revision `nope` of the current folder as one that its history does not hold, the lines `reach a.py --at HEAD~1`, `why a.py --to b.py`, `reach a.py --at nope`, `dependents a.py --at=nope`, `why a.py --to b.py --at nope`, `reach a.py --at` and `reach a.py --at HEAD --at main` are answered.
///
/// Expected behavior:
/// - `reach a.py --at HEAD~1` is answered, exiting `0`, its `args` `from` `a.py` and `at` `HEAD~1`, and its `revision` `fixed` with the commit's id;
/// - `why a.py --to b.py`, asked at no revision, says `working`;
/// - each line at `nope` is refused `no_such_revision`, exiting `3`, with `details.folder` `.`, `details.revision` `nope` and `details.option` `--at`;
/// - `--at` with no value is refused `invalid_option_use`, `no_value`, and given twice, `twice`, each exiting `2`.
#[test]
fn a_question_is_asked_at_the_revision_that_at_names_and_says_its_commit() {
    let read = Members {
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Counted::of(vec![("a.py".to_owned(), Sure::Certain)]),
        packages: Counted::of(Vec::new()),
        unresolved: None,
        found: Found {
            given: Given {
                at: Some(COMMIT.to_owned()),
                ..Given::default()
            },
            ..found(Some("//a.py"), None)
        },
    };
    let unheld = Unanswered::NoSuchRevision {
        folder: HERE.to_owned(),
        revision: "nope".to_owned(),
    };
    let engine = || {
        InMemory::new()
            .with_reach(HERE, of("a.py"), Ok(read.clone()))
            .with_why(
                HERE,
                to("a.py", "b.py"),
                Ok(chain("b.py", None, found(None, None))),
            )
            .with_unanswered_at(HERE, "nope", unheld.clone())
    };
    let revision = |answered: &Answered| answered.output().value()["result"]["revision"].clone();

    let at = asked(engine(), "reach a.py --at HEAD~1");
    let working = asked(engine(), "why a.py --to b.py");
    let refused = [
        "reach a.py --at nope",
        "dependents a.py --at=nope",
        "why a.py --to b.py --at nope",
    ]
    .map(|line| told(&asked(engine(), line)));
    let bare = told(&asked(engine(), "reach a.py --at"));
    let twice = told(&asked(engine(), "reach a.py --at HEAD --at main"));

    assert_eq!((told(&at).0.as_str(), at.exit()), ("ok", 0));
    assert_eq!(args(&at), r#"{"from":"a.py","at":"HEAD~1"}"#);
    assert_eq!(revision(&at), json!({"fixed": {"id": COMMIT}}));
    assert_eq!(revision(&working), json!({"working": {}}));
    let unheld = (
        "no_such_revision".to_owned(),
        r#"{"folder":".","revision":"nope","option":"--at"}"#.to_owned(),
        3,
    );
    assert_eq!(refused, [unheld.clone(), unheld.clone(), unheld]);
    let usage = |why: &str| {
        (
            "invalid_option_use".to_owned(),
            format!(r#"{{"option":"--at","why":"{why}"}}"#),
            2,
        )
    };
    assert_eq!((bare, twice), (usage("no_value"), usage("twice")));
}
