// SPDX-License-Identifier: MIT OR Apache-2.0
//! The owed breaches, accepted ones among them, and the paid ones that a check names, of the default rules and of declared forbids, taken in turn as the new ones are: the first of each rule in the order of the rules' ids, then the second of each, and so on, and of one rule in the order of their fingerprints (4.6 of `docs/spec/check.md`).

use declarations::Table;
use ports::MemoryProjects;

use super::super::declared::{OWN, declaring, rule, text};
use super::super::{FOLDER, NAMED, engine, history};
use super::{File, file, lent, line};
use crate::check::{Judged, Named};
use crate::engine::{Asked, Engine};

/// Returns the check of the working tree `head` against the base `base`, each a package `shop` of the files given beside an `ordy.toml` that declares `rules`.
fn checked(base: &[File], head: &[File], rules: Vec<(&'static str, Table)>) -> Judged {
    let beside = |files: &[File]| -> Vec<File> {
        let fixed = [("shop/__init__.py", ""), ("ordy.toml", OWN)];
        let fixed = fixed.map(|(path, text)| (path.to_owned(), text.to_owned()));
        fixed.into_iter().chain(files.iter().cloned()).collect()
    };
    let (base, head) = (beside(base), beside(head));
    let document = Ok(Some(declaring(rules)));
    let projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], document);
    let engine = engine(&lent(&head), history(&lent(&base), &lent(&head)), projects);
    engine
        .judge(&Asked::at(FOLDER), None, Named::AtMost(NAMED))
        .unwrap()
}

/// Returns the declaration `name` at `line` that names the rule `id`, of what the files of `shop/<folder>` load of `shop/t.py`: a forbid, or an accept with its why and its owner.
fn declared(name: &'static str, (id, folder): (&str, &str), line: u32) -> (&'static str, Table) {
    let mut entries = vec![
        text(if name == "forbid" { "id" } else { "rule" }, line + 1, id),
        text("from", line + 1, &format!("shop/{folder}")),
        text("to", line + 1, "shop/t.py"),
    ];
    if name == "accept" {
        entries.push(text("why", line + 1, "It moves next quarter."));
        entries.push(text("owner", line + 1, "billing-team"));
    }
    rule(name, line, entries)
}

/// Returns `shop/t.py` and, of each of `folders`, the files `shop/<folder>/f00.py` and on, as many as it says, each importing each of `t`.
fn files(folders: &[(&str, usize)], t: &[&str]) -> Vec<File> {
    let each = folders.iter().flat_map(|(folder, many)| {
        (0..*many).map(move |at| file(&format!("{folder}/f{at:02}"), t))
    });
    std::iter::once(file("t", &[])).chain(each).collect()
}

/// Returns each of `named`, a check's owed breaches or paid ones, as its rule's id and its member's file.
fn ends<'n>(named: impl Iterator<Item = (&'n String, &'n [String; 2])>) -> Vec<(String, String)> {
    let each = named.map(|(code, ends)| (code.clone(), ends[0].clone()));
    each.collect()
}

/// Returns, of each of `folders` in turn, its rule's id and the files `shop/<folder>/f00.py` and on, as many as it says.
fn expected(folders: &[(&str, &str, usize)]) -> Vec<(String, String)> {
    let each = folders.iter().flat_map(|(id, folder, many)| {
        (0..*many).map(move |at| ((*id).to_owned(), format!("shop/{folder}/f{at:02}.py")))
    });
    each.collect()
}

/// The owed breaches and the paid ones are named in turn, as the new ones are, and all counted, and none of them refuses the change.
///
/// Scenario: the base holds one cycle of 8 files and 3 missing imports; the head holds the same and one file more, which nothing loads; then the head opens the cycle and takes the missing imports away.
///
/// Expected behavior:
/// - the first owes 28 pairs and 3 imports, names the 3 imports and the first 17 pairs in the order of their paths, the last `m002` and `m006`, and refuses nothing;
/// - the second pays the 31, and names the same 20.
#[test]
fn the_owed_and_the_paid_breaches_are_named_in_turn_and_all_counted() {
    let gone = || {
        [
            file("z1", &["g1"]),
            file("z2", &["g2"]),
            file("z3", &["g3"]),
        ]
    };
    let base = [line(8, &["m000"]), gone().to_vec()].concat();
    let grown = [base.clone(), vec![file("zz", &[])]].concat();

    let (kept, opened) = (
        super::checked(&base, &grown),
        super::checked(&base, &line(8, &[])),
    );

    let (mut pairs, name) = (Vec::new(), |at: usize| format!("shop/m{at:03}.py"));
    for first in 0..8 {
        pairs.extend((first + 1..8).map(|second| [name(first), name(second)]));
    }
    pairs.truncate(NAMED - 3);
    assert_eq!(pairs.last(), Some(&[name(2), name(6)]));
    let gone = ["z1", "z2", "z3"].map(|file| format!("shop/{file}.py"));
    let named = |each: Vec<(&String, &[String; 2])>| {
        let cycles = each
            .iter()
            .filter(|(code, _)| code.ends_with("cycle-at-import"));
        let missing = each
            .iter()
            .filter(|(code, _)| code.ends_with("missing-import"));
        let pairs: Vec<[String; 2]> = cycles.map(|(_, ends)| (*ends).clone()).collect();
        let files: Vec<String> = missing.map(|(_, ends)| ends[0].clone()).collect();
        (pairs, files)
    };
    let owed = named(
        kept.owed
            .iter()
            .map(|of| (&of.code, &of.fingerprint))
            .collect(),
    );
    let paid = named(
        opened
            .paid
            .iter()
            .map(|of| (&of.code, &of.fingerprint))
            .collect(),
    );
    let both = (pairs, gone.to_vec());
    assert_eq!((owed, kept.totals.owed), (both.clone(), 31));
    assert_eq!((paid, opened.totals.paid), (both, 31));
    assert!(kept.new.is_empty() && opened.new.is_empty());
    assert!(!kept.refuses && !opened.refuses);
}

/// A forbid that owes 25 breaches leaves room for the 5 of a forbid whose id comes after its own, owed and paid; and where all that is owed fits, each is named, in the order of the rules' ids and then their fingerprints.
///
/// Scenario: the forbids `ra` of `shop/a` and `rb` of `shop/b`, whose 25 and 5 files each import `shop/t.py`, on the base and the head; then a head on which none does; then 3 and 2 files, each importing it on the base, and none on the head.
///
/// Expected behavior:
/// - owed: the first 15 of `ra` and the 5 of `rb`, of 30; paid: the same 20, of 30;
/// - with 3 and 2: the 5 paid, `ra`'s then `rb`'s.
#[test]
fn a_forbid_that_owes_many_leaves_room_for_the_next() {
    let rules = || {
        let ids = [("ra", "a"), ("rb", "b")];
        let each = ids.iter().zip([1, 4]);
        each.map(|(id, line)| declared("forbid", *id, line))
            .collect()
    };
    let (many, few) = ([("a", 25), ("b", 5)], [("a", 3), ("b", 2)]);

    let kept = checked(&files(&many, &["t"]), &files(&many, &["t"]), rules());
    let opened = checked(&files(&many, &["t"]), &files(&many, &[]), rules());
    let fits = checked(&files(&few, &["t"]), &files(&few, &[]), rules());

    let named = expected(&[("ra", "a", 15), ("rb", "b", 5)]);
    let owed = ends(kept.owed.iter().map(|of| (&of.code, &of.fingerprint)));
    let paid = ends(opened.paid.iter().map(|of| (&of.code, &of.fingerprint)));
    assert_eq!((owed, kept.totals.owed), (named.clone(), 30));
    assert_eq!((paid, opened.totals.paid), (named, 30));
    let paid = ends(fits.paid.iter().map(|of| (&of.code, &of.fingerprint)));
    assert_eq!(paid, expected(&[("ra", "a", 3), ("rb", "b", 2)]));
}

/// Of more than 20 forbids that owe, the first breach of each of the first 20 is named, accepted ones among them, each with its accept.
///
/// Scenario: 22 forbids, `r00` to `r21`, each of `shop/cNN`, whose two files import `shop/t.py` on the base and the head; each odd one's breaches taken on by an accept of its own.
///
/// Expected behavior:
/// - 44 owed; named, the first file of each of `r00` to `r19`, each odd one's with its accept's line and each even one's with none.
#[test]
fn of_more_than_twenty_forbids_that_owe_the_first_breach_of_each_is_named() {
    let ids: Vec<(String, String)> = (0..22)
        .map(|at| (format!("r{at:02}"), format!("c{at:02}")))
        .collect();
    let mut rules = Vec::new();
    for (at, (id, folder)) in (0u32..).zip(&ids) {
        let named = (id.as_str(), folder.as_str());
        rules.push(declared("forbid", named, at * 6 + 1));
        if !at.is_multiple_of(2) {
            rules.push(declared("accept", named, at * 6 + 3));
        }
    }
    let folders: Vec<(&str, usize)> = ids.iter().map(|(_, folder)| (folder.as_str(), 2)).collect();

    let judged = checked(&files(&folders, &["t"]), &files(&folders, &["t"]), rules);

    let owed: Vec<(String, String, Option<u32>)> = judged
        .owed
        .iter()
        .map(|of| {
            let line = of.accepted.as_ref().map(|accept| accept.place.line);
            (of.code.clone(), of.fingerprint[0].clone(), line)
        })
        .collect();
    let named: Vec<(String, String, Option<u32>)> = (0u32..20)
        .zip(&ids)
        .map(|(at, (id, folder))| {
            let line = (!at.is_multiple_of(2)).then_some(at * 6 + 3);
            (id.clone(), format!("shop/{folder}/f00.py"), line)
        })
        .collect();
    assert_eq!((owed, judged.totals.owed), (named, 44));
}
