// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cut asked of `profile`: refused as missing where one of its two sets is given alone, and else handed to the engine, after whose `names_nothing` the profile with each nearest name comes first.

use std::sync::Arc;

use ::run::{Files, Given, InMemory, Part, Posed, Profile, Question, Unasked, Unread};

use crate::{Answered, answer, tree};

/// Returns the refusal of the set given as `part`, whose name `//nope.py` names nothing, offering `//app.py` and `//lib.py` in its place, in the profile posed with the sets `from` and `to`, read at the commit `at` where one was named.
fn nothing(part: Part, [from, to]: [&str; 2], at: Option<&str>) -> Unasked {
    Unasked::NamesNothing {
        part,
        selector: "//nope.py".to_owned(),
        name: "//nope.py".to_owned(),
        nearest: vec!["//app.py".to_owned(), "//lib.py".to_owned()],
        posed: Box::new(Posed {
            asked: from.to_owned(),
            to: Some(to.to_owned()),
            given: Given {
                at: at.map(str::to_owned),
                ..Given::default()
            },
        }),
    }
}

/// Returns the question that a cut from `from` to `to` is planted under in the stand-in, its two sets as they were given.
fn why([from, to]: [&str; 2]) -> Question {
    Question {
        asked: from.to_owned(),
        to: Some(to.to_owned()),
        ..Question::default()
    }
}

/// Returns the answer to `words` of the program's tree over a stand-in that holds a profile of the current folder and of `src`, and refuses three cuts: of the current folder, `nope.py` to `app.py`, its first set naming nothing, and `app.py` to `nope.py` at the commit `0123abcd`, its second; and of `src`, `nope.py` to `app.py`.
fn answered(words: &[&str]) -> Answered {
    let held = Profile::working([0; 32], Files::default(), Vec::new(), Unread::default());
    let (first, second) = (["//nope.py", "//app.py"], ["//app.py", "//nope.py"]);
    let engine = InMemory::new()
        .with_profile(".", held.clone())
        .with_profile("src", held)
        .with_why(
            ".",
            why(["nope.py", "app.py"]),
            Err(nothing(Part::Asked, first, None)),
        )
        .with_why(
            ".",
            why(["app.py", "nope.py"]),
            Err(nothing(Part::To, second, Some("0123abcd"))),
        )
        .with_why(
            "src",
            why(["nope.py", "app.py"]),
            Err(nothing(Part::Asked, first, None)),
        );
    let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
    answer(&tree(Arc::new(engine)), &words, None, "1.2.3")
}

/// Returns the refusal's reason and its option, and the commands of the next actions, of `answered`.
fn refused(answered: &Answered) -> (String, String, Vec<String>) {
    let value = answered.output().value();
    let refusal = &value["error"];
    let next = answered.output().next_actions().iter();
    (
        refusal["reason"].as_str().unwrap_or_default().to_owned(),
        refusal["details"]["option"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        next.map(|next| next.command.clone()).collect(),
    )
}

/// A cut given one of its two sets alone is refused as missing the other, before the engine is asked.
///
/// Scenario: over a stand-in that holds a profile of the current folder, `profile` is answered with `--cut app.py` alone, and with `--to app.py` alone.
///
/// Expected behavior:
/// - the first is refused `missing_option` of `--to`, the second of `--cut`, each with the description of `profile` and the list of every leaf as its next actions, and no profile.
#[test]
fn a_cut_given_one_set_alone_is_refused_as_missing_the_other() {
    let alone = [
        "ordy describe profile".to_owned(),
        "ordy describe".to_owned(),
    ];

    let from = refused(&answered(&["profile", "--cut", "app.py"]));
    let to = refused(&answered(&["profile", "--to", "app.py"]));

    let missing = |option: &str| {
        (
            "missing_option".to_owned(),
            option.to_owned(),
            alone.to_vec(),
        )
    };
    assert_eq!(from, missing("--to"));
    assert_eq!(to, missing("--cut"));
}

/// After a set of the cut that names nothing, the next actions ask the same profile with each nearest name in its place first, carrying the commit read and never a folder.
///
/// Scenario: `profile` is answered with `--cut nope.py --to app.py`, whose first set names nothing; with `--cut app.py --to nope.py`, whose second set names nothing in the files of the commit `0123abcd`; and, of the folder `src`, with `--cut nope.py --to app.py`.
///
/// Expected behavior:
/// - the first is refused `names_nothing` of `--cut`, and its next actions ask the profile with `--cut //app.py --to //app.py`, then with `--cut //lib.py --to //app.py`, then describe `profile` and list every leaf;
/// - the second is refused of `--to`, and its next actions ask the profile at `0123abcd` with `--cut //app.py --to //app.py`, then with `--to //lib.py`, then the same two;
/// - the third is refused of `--cut`, with the description and the list alone, since the folder is the caller's word.
#[test]
fn after_a_set_that_names_nothing_the_profile_with_each_nearest_name_comes_first() {
    let alone = ["ordy describe profile", "ordy describe"].map(str::to_owned);

    let first = refused(&answered(&[
        "profile", "--cut", "nope.py", "--to", "app.py",
    ]));
    let second = refused(&answered(&[
        "profile", "--cut", "app.py", "--to", "nope.py",
    ]));
    let folder = refused(&answered(&[
        "profile", "src", "--cut", "nope.py", "--to", "app.py",
    ]));

    let named = |option: &str, offered: [&str; 2]| {
        let next = offered
            .iter()
            .map(|line| (*line).to_owned())
            .chain(alone.clone());
        (
            "names_nothing".to_owned(),
            option.to_owned(),
            next.collect::<Vec<_>>(),
        )
    };
    let cut = [
        "ordy profile --cut //app.py --to //app.py",
        "ordy profile --cut //lib.py --to //app.py",
    ];
    assert_eq!(first, named("--cut", cut));
    let at = [
        "ordy profile --at 0123abcd --cut //app.py --to //app.py",
        "ordy profile --at 0123abcd --cut //app.py --to //lib.py",
    ];
    assert_eq!(second, named("--to", at));
    assert_eq!(
        folder,
        (
            "names_nothing".to_owned(),
            "--cut".to_owned(),
            alone.to_vec()
        )
    );
}
