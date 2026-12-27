// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cut asked of `profile` with one of its two sets alone: refused as missing the other, before the engine is asked.

use std::sync::Arc;

use ::run::{Files, InMemory, Profile, Unread};

use crate::{Answered, answer, tree};

/// Returns the answer to `words` of the program's tree over a stand-in that holds a profile of the current folder.
fn answered(words: &[&str]) -> Answered {
    let held = Profile::working([0; 32], Files::default(), Vec::new(), Unread::default());
    let engine = InMemory::new().with_profile(".", held);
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
