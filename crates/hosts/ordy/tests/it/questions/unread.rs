// SPDX-License-Identifier: MIT OR Apache-2.0
//! Selectors that `ordy why` and `ordy impact --test` cannot read, refused with each text of the caller's that they quote cut and the program's words whole (8.3 and 8.4 of `docs/spec/output.md`).

use formats::Outcome;

use super::SHOP;
use crate::profile::{fresh, placed, ran};

/// A selector that `ordy why` or `ordy impact --test` cannot read is refused with what it quotes of the caller's cut by its first 48 characters and the program's words whole, so that the line stays within its bound.
///
/// Scenario: a repository of the shop is asked `ordy why` and then `ordy impact --test` of a path of 3,000 `p`s followed by `union shop intersect app.py`, where two operators stand side by side; and `ordy impact --test` of a call of a word of 60 characters, given `shop`.
///
/// Expected behavior:
/// - each is refused `invalid_selector`, and the line that the program prints holds at most 4,096 bytes;
/// - the first two say that two operators stand side by side, each of the two readings cut and followed by `…`, and end with what to write;
/// - the third quotes its word by its first 48 characters and `…`, and ends with the last call known, `siblings`.
#[test]
fn a_selector_that_a_question_or_impact_cannot_read_is_cut_within_the_line_s_bound() {
    let (top, home) = fresh("questions-cut").unwrap();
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
    let mixed = format!("{} union shop intersect app.py", "p".repeat(3000));
    let long = "abcdefghij".repeat(6);
    let call = format!("{long}(shop)");
    let asks: [&[&str]; 3] = [
        &["why", &mixed, "--to", "app.py"],
        &["impact", "--test", &mixed],
        &["impact", "--test", &call],
    ];

    let answers: Vec<(usize, Option<String>, String)> = asks
        .iter()
        .map(|words| {
            let printed = ran(
                env!("CARGO_BIN_EXE_ordy"),
                words,
                &top,
                &[("HOME", home.as_path())],
            )
            .unwrap();
            let line = String::from_utf8_lossy(&printed.stdout).into_owned();
            let output = formats::Output::read(&line).unwrap();
            let Outcome::Refusal { refusal, .. } = output.outcome() else {
                return (printed.stdout.len(), None, line);
            };
            let why = refusal
                .details()
                .get("why")
                .and_then(|why| why.as_str())
                .unwrap_or_default()
                .to_owned();
            (printed.stdout.len(), Some(refusal.reason().to_owned()), why)
        })
        .collect();

    for (bytes, reason, why) in &answers {
        assert_eq!(reason.as_deref(), Some("invalid_selector"), "{why}");
        assert!(*bytes <= 4096, "{bytes}");
    }
    for (_, _, why) in &answers[..2] {
        assert!(why.contains("side by side"), "{why}");
        assert_eq!(why.matches('…').count(), 2, "{why}");
        assert!(why.ends_with("`."), "{why}");
    }
    let cut = format!("`{}…`", long.chars().take(48).collect::<String>());
    assert!(answers[2].2.contains(&cut), "{}", answers[2].2);
    assert!(answers[2].2.ends_with("`siblings`."), "{}", answers[2].2);
}

/// Every text of the caller's that a refusal carries gives way as the page says, so that the line keeps its bound, however many escapes the texts hold (8.3, 8.4 and 8.7 of `docs/spec/output.md`).
///
/// Scenario: in a repository of the shop, with X 200 characters U+0085, each of which the line writes as an escape of six bytes, the program is asked `why X --to X --when X --avoiding X --only X --exclude X`, then `why` of X followed by `union shop intersect app.py` with the same options but `--when`, then `impact F --base X --at X --test X --out X`, with F a folder of 100 such characters in another of 100, as no system names a folder of more than 255 bytes.
///
/// Expected behavior:
/// - the first is refused `invalid_point`, its `value` 128 characters of X and `…`, as 8.3 cuts it;
/// - the second is refused `invalid_selector`, its `why` ending whole, with what to write;
/// - the third is refused `unknown_folder`;
/// - each text of each line's `args` is cut to 64 characters or fewer and `…`, and each line holds at most 4,096 bytes.
#[test]
fn every_text_of_the_caller_s_gives_way_so_that_a_refusal_keeps_its_bound() {
    let (top, home) = fresh("questions-escapes").unwrap();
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
    let x = "\u{85}".repeat(200);
    let mixed = format!("{x} union shop intersect app.py");
    let half = "\u{85}".repeat(100);
    let folder = format!("{half}/{half}");
    let options = |when: bool| {
        let mut words = vec!["--to", &x, "--avoiding", &x, "--only", &x, "--exclude", &x];
        if when {
            words.extend(["--when", x.as_str()]);
        }
        words
    };
    let asks: [Vec<&str>; 3] = [
        [vec!["why", x.as_str()], options(true)].concat(),
        [vec!["why", mixed.as_str()], options(false)].concat(),
        vec![
            "impact", &folder, "--base", &x, "--at", &x, "--test", &x, "--out", &x,
        ],
    ];

    let mut refusals = Vec::new();
    for words in &asks {
        let printed = ran(
            env!("CARGO_BIN_EXE_ordy"),
            words,
            &top,
            &[("HOME", home.as_path())],
        )
        .unwrap();
        let line = String::from_utf8_lossy(&printed.stdout).into_owned();
        let output = formats::Output::read(&line).unwrap();
        let Outcome::Refusal { refusal, args } = output.outcome() else {
            panic!("a result where a refusal was expected: {line}");
        };
        for (_, value) in args.iter().flatten() {
            let text = value.as_str().unwrap_or_default();
            assert!(text.ends_with('…') && text.chars().count() <= 65, "{text}");
        }
        assert!(printed.stdout.len() <= 4096, "{}", printed.stdout.len());
        refusals.push(refusal.clone());
    }

    let detail = |at: usize, key: &str| {
        refusals[at].details()[key]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    let reasons: Vec<&str> = refusals.iter().map(formats::Refusal::reason).collect();
    assert_eq!(
        reasons,
        ["invalid_point", "invalid_selector", "unknown_folder"]
    );
    assert_eq!(detail(0, "value"), format!("{}…", "\u{85}".repeat(128)));
    assert!(detail(1, "why").ends_with("`."), "{}", detail(1, "why"));
}
