// SPDX-License-Identifier: MIT OR Apache-2.0
//! The picture of the first page, `docs/readme.svg`, beside the program: the rule of `README.md` and the line that the picture adds, checked, print the words that the picture draws.

use super::asked;
use crate::lines::committed;
use crate::profile::{fresh, placed};

/// The repository's first page.
const README: &str = include_str!("../../../../../../README.md");

/// The picture that it shows.
const PICTURE: &str = include_str!("../../../../../../docs/readme.svg");

/// Returns the words of each text that the picture draws in its group `group`, in their order, each with the length that it states.
fn drawn(group: &str) -> Vec<(&'static str, &'static str)> {
    let opening = format!("<g class=\"{group}\">");
    let held = PICTURE
        .split_once(&opening)
        .and_then(|(_, rest)| rest.split_once("</g>"));
    let texts = held.map_or("", |(held, _)| held).split("<text ").skip(1);
    texts
        .map(|text| {
            let length = text
                .split_once("textLength=\"")
                .and_then(|(_, rest)| rest.split_once('"'));
            let words = text
                .split_once('>')
                .and_then(|(_, rest)| rest.split_once("</text>"));
            (
                words.map_or("", |(words, _)| words),
                length.map_or("", |(length, _)| length),
            )
        })
        .collect()
}

/// Returns 0.6em for each character of `words`, the width of a letter in a font of one width.
fn length(words: &str) -> String {
    let tenths = words.chars().count() * 6;
    match tenths % 10 {
        0 => format!("{}em", tenths / 10),
        rest => format!("{}.{rest}em", tenths / 10),
    }
}

/// The picture of the first page draws what the program prints of the page's rule once the picture's line is added, the rule's id and the lines between left out.
///
/// Scenario: the one revision of a repository holds the page's rule, and a shop where `shop/orders.py` imports `shop/database.py` and `shop/prices.py` imports nothing; the line that the picture draws with a `+` is added to `shop/prices.py`, and the program is asked `check --base HEAD --human`.
///
/// Expected behavior:
/// - the check exits `4`;
/// - the picture draws, wide, the rule by the names of its two files, two captions, the three files of the printed route in their order, the added line under the first, and the breach and its fix as they are printed;
/// - it draws the same narrow, without the captions;
/// - each text states the length of its words, 0.6em for each character, so that no font draws it longer than its place.
#[test]
fn the_picture_of_the_first_page_draws_what_the_program_prints() {
    let (wide, narrow) = (drawn("wide"), drawn("narrow"));
    let words = |texts: &[(&'static str, &str)]| -> Vec<&'static str> {
        texts.iter().map(|(words, _)| *words).collect()
    };
    let rule = README
        .split_once("```toml\n")
        .and_then(|(_, rest)| rest.split_once("```"));
    let added = words(&wide)
        .iter()
        .find_map(|words| words.strip_prefix("+ "))
        .unwrap();
    let (folder, home) = fresh("pictured").unwrap();
    let files = [
        ("ordy.toml", rule.unwrap().0),
        ("shop/__init__.py", ""),
        ("shop/prices.py", ""),
        (
            "shop/orders.py",
            "from shop import database\n\nlatest_order = database\n",
        ),
        ("shop/database.py", ""),
    ];
    assert!(committed(&folder, &home, &files).unwrap());
    placed(&folder, "shop/prices.py", &format!("{added}\n")).unwrap();

    let printed = asked(&folder, &home, &["check", "--base", "HEAD", "--human"]).unwrap();

    assert_eq!(printed.status.code(), Some(4), "{printed:?}");
    let text = String::from_utf8_lossy(&printed.stdout).into_owned();
    let after = |opening: &str| text.lines().find_map(|line| line.strip_prefix(opening));
    let breach = after("BROKEN prices-stay-pure: ").unwrap();
    let fix = after("  fix: ").unwrap();
    let hops: Vec<(&str, &str)> = text
        .lines()
        .filter_map(|line| line.trim_start().split_once(":1 imports "))
        .map(|(from, to)| (from, to.split(' ').next().unwrap_or(to)))
        .collect();
    let [(first, second), (again, third)] = hops[..] else {
        panic!("{text}");
    };
    assert_eq!(second, again);
    let name = |file: &str| file.replace("shop/", "");
    let (named, line) = (
        format!("{} never loads {}", name(first), name(third)),
        format!("+ {added}"),
    );
    let fix = format!("fix: {fix}");
    let expected = [
        "Your rule:",
        &named,
        "Someone adds one line",
        "ordy sees where it leads",
        first,
        &line,
        second,
        third,
        "BROKEN",
        breach,
        &fix,
    ];
    assert_eq!(words(&wide), expected);
    assert_eq!(words(&narrow), [&expected[..2], &expected[4..]].concat());
    for (words, stated) in wide.iter().chain(&narrow) {
        assert_eq!(*stated, length(words), "{words}");
    }
}
