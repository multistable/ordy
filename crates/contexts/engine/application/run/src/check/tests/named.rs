// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check names of the rules and the breaches that it counts, where the author acts on each new breach, and whether the check refuses the change (4.6 and 5.1 of `docs/spec/check.md`, 4.2 of `docs/spec/record.md`); in `every.rs`, every one, where every one is asked.

use std::num::NonZeroU32;

use graph::{
    Base, Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Selector, Snapshot,
};
use ports::MemoryProjects;
use rules::{Declaration, Forbids, Form, Grain, Mode, Rule, Subject, Universe};

use super::{FOLDER, NAMED, engine, history};
use crate::check::judging::Ruled;
use crate::check::ruled;
use crate::check::{Finding, Judged, Named, Verdict};
use crate::engine::{Asked, Engine};

mod every;
mod turns;

/// A file by its path and its bytes.
type File = (String, String);

/// Returns `files` as a tree is given them.
fn lent(files: &[File]) -> Vec<(&str, &str)> {
    let pairs = files.iter();
    pairs
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect()
}

/// Returns the check of the working tree `head` against the base `base`, each a package `shop` of the files given, naming as `ordy check` does.
fn checked(base: &[File], head: &[File]) -> Judged {
    naming(base, head, Named::AtMost(NAMED))
}

/// Returns the check of the working tree `head` against the base `base`, each a package `shop` of the files given, naming as many rules and breaches as `named` says.
fn naming(base: &[File], head: &[File], named: Named) -> Judged {
    let plain = |files: &[File]| -> Vec<File> {
        let package = ("shop/__init__.py".to_owned(), String::new());
        std::iter::once(package)
            .chain(files.iter().cloned())
            .collect()
    };
    let (base, head) = (plain(base), plain(head));
    let engine = engine(
        &lent(&head),
        history(&lent(&base), &lent(&head)),
        MemoryProjects::new(),
    );
    engine.judge(&Asked::at(FOLDER), None, named).unwrap()
}

/// Returns the file `shop/<name>.py`, which imports each of `imports`, a module of `shop`, on a line of its own.
fn file(name: &str, imports: &[&str]) -> File {
    let lines: Vec<String> = imports
        .iter()
        .map(|to| format!("import shop.{to}\n"))
        .collect();
    (format!("shop/{name}.py"), lines.concat())
}

/// Returns the files `shop/m000.py` and on, `many` of them, each importing the next, and the last importing `last`.
fn line(many: usize, last: &[&str]) -> Vec<File> {
    let name = |at: usize| format!("m{at:03}");
    let each = (0..many).map(|at| {
        let next = name(at + 1);
        let imports: &[&str] = if at + 1 < many { &[&next] } else { last };
        file(&name(at), imports)
    });
    each.collect()
}

/// A breach by its rule's last word, its fingerprint and its span.
type Said<'f> = (&'f str, [&'f str; 2], (&'f str, Option<u32>));

/// Returns each of `findings` as its rule's last word, its fingerprint and its span.
fn said(findings: &[Finding]) -> Vec<Said<'_>> {
    let said = findings.iter().map(|found| {
        let code = found.code.rsplit('-').next().unwrap_or_default();
        let [first, second] = &found.fingerprint;
        (
            code,
            [first.as_str(), second.as_str()],
            (found.span.0.as_str(), found.span.1),
        )
    });
    said.collect()
}

/// One import that closes a cycle of many files is named once, and every pair of them is counted.
///
/// Scenario: on the base each of 120 files imports the next; the head's last file imports the first, at its one line.
///
/// Expected behavior:
/// - one breach is named, of the first file and the last, its span at the import that the change adds, its cause that one hop of its 120;
/// - 7140 are new, in all and of the cycle rule, and each is certain; nothing is owed or paid;
/// - the check refuses the change.
#[test]
fn one_import_that_closes_a_cycle_of_many_files_is_named_once_and_each_pair_counted() {
    let judged = checked(&line(120, &[]), &line(120, &["m000"]));

    let ends = ["shop/m000.py", "shop/m119.py"];
    assert_eq!(said(&judged.new), [("import", ends, (ends[1], Some(1)))]);
    let [found] = &judged.new[..] else {
        panic!("one breach is named: {:?}", judged.new);
    };
    assert_eq!(
        (found.chain.len(), found.cause.as_deref()),
        (120, Some(&[119][..]))
    );
    let [cycles, _] = &judged.rules[..] else {
        panic!("two rules are named: {:?}", judged.rules);
    };
    assert_eq!((cycles.new.certain, cycles.new.possible), (7140, 0));
    let totals = judged.totals;
    assert_eq!(
        (totals.rules, totals.new, totals.owed, totals.paid),
        (2, 7140, 0, 0)
    );
    assert!(judged.refuses);
}

/// Two imports that the change adds to one cycle are two breaches named, each with its span at its own import, though both stand in the cause of each.
///
/// Scenario: on the base `a` imports `b`, and `c` imports `d`; the head's `b` imports `c` at its first line, and its `d` imports `a` at its first. Then a change that adds, to a cycle of `a` and `b` that the base holds, an import of `b` by `a` once more through `c`, which the head adds: `a` imports `c`, and `c` imports `b`.
///
/// Expected behavior:
/// - in the first, `a` and `d` are named at `d`'s line, though `b`'s import stands before it in their chain, and `b` and `c` at `b`'s;
/// - in the second, `a` and `b` are owed, and the two breaches of `c` are named, each at its own import.
#[test]
fn two_imports_that_close_one_cycle_are_two_breaches_at_two_places() {
    let together = checked(
        &[
            file("a", &["b"]),
            file("b", &[]),
            file("c", &["d"]),
            file("d", &[]),
        ],
        &[
            file("a", &["b"]),
            file("b", &["c"]),
            file("c", &["d"]),
            file("d", &["a"]),
        ],
    );
    let widened = checked(
        &[file("a", &["b"]), file("b", &["a"])],
        &[file("a", &["b", "c"]), file("b", &["a"]), file("c", &["b"])],
    );

    let (a, b, c, d) = ("shop/a.py", "shop/b.py", "shop/c.py", "shop/d.py");
    assert_eq!(
        said(&together.new),
        [
            ("import", [a, d], (d, Some(1))),
            ("import", [b, c], (b, Some(1))),
        ]
    );
    let causes: Vec<Option<&[usize]>> = together
        .new
        .iter()
        .map(|found| found.cause.as_deref())
        .collect();
    assert_eq!(causes, [Some(&[1, 3][..]), Some(&[0, 2][..])]);
    assert_eq!(together.totals.new, 6);
    assert_eq!(
        said(&widened.new),
        [
            ("import", [a, c], (a, Some(2))),
            ("import", [b, c], (c, Some(1))),
        ]
    );
    assert_eq!((widened.totals.new, widened.totals.owed), (2, 1));
}

/// A change that breaks two rules names a breach of each, and one that breaks them more often than a check names takes the rules in turn.
///
/// Scenario: a change that closes one cycle of three files and adds one missing import; then one that closes 30 cycles of two files each and adds 5 missing imports, each in a file of its own; then one that adds 30 missing imports alone.
///
/// Expected behavior:
/// - the first names both;
/// - the second names 20: the 5 missing imports and the first 15 cycles, in the order of the rules, and counts 30 and 5;
/// - the third names the first 20 and counts 30.
#[test]
fn the_rules_that_a_change_breaks_are_named_in_turn_and_twenty_breaches_at_most() {
    let number = |at: usize| format!("{at:02}");
    let cycles = |many: usize, closed: bool| -> Vec<File> {
        let each = (0..many).flat_map(|at| {
            let (one, other) = (format!("x{}", number(at)), format!("y{}", number(at)));
            let back: &[&str] = if closed { &[&one] } else { &[] };
            [file(&one, &[&other]), file(&other, back)]
        });
        each.collect()
    };
    let missing = |many: usize, written: bool| -> Vec<File> {
        let each = (0..many).map(|at| {
            let gone = format!("gone{}", number(at));
            let imports: &[&str] = if written { &[&gone] } else { &[] };
            file(&format!("z{}", number(at)), imports)
        });
        each.collect()
    };
    let both = |cycled: usize, missed: usize, head: bool| -> Vec<File> {
        [cycles(cycled, head), missing(missed, head)].concat()
    };

    let one_each = checked(
        &[line(3, &[]), missing(1, false)].concat(),
        &[line(3, &["m000"]), missing(1, true)].concat(),
    );
    let in_turn = checked(&both(30, 5, false), &both(30, 5, true));
    let alone = checked(&both(0, 30, false), &both(0, 30, true));

    let firsts = |judged: &Judged| -> Vec<String> {
        let firsts = judged.new.iter().map(|found| found.fingerprint[0].clone());
        firsts.collect()
    };
    assert_eq!(firsts(&one_each), ["shop/m000.py", "shop/z00.py"]);
    let path = |letter: &str, at: usize| format!("shop/{letter}{}.py", number(at));
    let named: Vec<String> = (0..15)
        .map(|at| path("x", at))
        .chain((0..5).map(|at| path("z", at)))
        .collect();
    assert_eq!(firsts(&in_turn), named);
    let counts: Vec<usize> = in_turn.rules.iter().map(|rule| rule.new.certain).collect();
    assert_eq!((counts, in_turn.totals.new), (vec![30, 5], 35));
    let named: Vec<String> = (0..NAMED).map(|at| path("z", at)).collect();
    assert_eq!((firsts(&alone), alone.totals.new), (named, 30));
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

    let (kept, opened) = (checked(&base, &grown), checked(&base, &line(8, &[])));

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

/// Returns a held rule `id`, declared by no file, that forbids a file at `from` to import one at `to`, or, where `to` is none, one whose subject holds missing names, which is judged on no graph.
pub(super) fn forbid(id: String, from: &str, to: Option<&str>) -> Declaration {
    let named = |path: &str| Selector::read(path, "").unwrap();
    let set = to.map_or_else(Selector::every_missing, |_| named(from));
    Declaration {
        rule: Rule {
            id,
            form: Form::Forbid {
                subject: Subject {
                    set,
                    grain: Grain::Files,
                },
                to: named(to.unwrap_or(from)),
                forbids: Forbids::Naming,
                avoiding: None,
                granted: Vec::new(),
            },
            followed: Followed::up_to(Point::Mentioned),
            universe: Universe::Sources,
        },
        mode: Mode::Hold,
        why: Some("It is so.".to_owned()),
        fix: Some("Take it out.".to_owned()),
        place: None,
    }
}

/// Returns a graph of `a.py`, `b.py` and `c.py`, with each of `edges` an import of one certainty.
fn frozen(edges: &[(&str, &str, Certainty)]) -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py"] {
        builder.file(path, Kind::Source);
    }
    for (from, to, certainty) in edges {
        let import = "import statement";
        builder.edge(from, to, *certainty, Loads::AtImport, import, None);
    }
    builder.freeze().unwrap()
}

/// Returns what `rules` say of a change that adds to `a.py`'s import of `b.py` one of `c.py`, of the certainty `added`, and a certain one of `c.py` by `b.py`.
pub(super) fn changed(rules: &[Declaration], added: Certainty) -> Ruled {
    let owed = ("a.py", "b.py", Certainty::Certain);
    let more = ("b.py", "c.py", Certainty::Certain);
    let (base, head) = (
        frozen(&[owed]),
        frozen(&[owed, ("a.py", "c.py", added), more]),
    );
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&base), Graph::of(&head));
    ruled(&head, &[(base, &Vec::new())], rules, (&[], &[]))
}

/// A breach named for the import that the change adds stands at that import, though the import that the base holds comes first in its chain.
///
/// Scenario: on the base `a` imports `b`; the head's `b` imports `a`, at its one line.
///
/// Expected behavior:
/// - one breach is named, of `a` and `b`, at `b`'s line, and its cause is the second hop of its chain, the import that the change adds.
#[test]
fn a_breach_named_for_an_import_stands_at_it_though_the_base_s_import_comes_first() {
    let judged = checked(
        &[file("a", &["b"]), file("b", &[])],
        &[file("a", &["b"]), file("b", &["a"])],
    );

    let ends = ["shop/a.py", "shop/b.py"];
    assert_eq!(said(&judged.new), [("import", ends, (ends[1], Some(1)))]);
    let causes: Vec<_> = judged
        .new
        .iter()
        .map(|found| found.cause.as_deref())
        .collect();
    assert_eq!(causes, [Some(&[1][..])]);
}

/// The rules that a check names are those with a new breach, then those that were not judged, then those with any other breach, then the rest; and a rule that it does not name refuses the change all the same.
///
/// Scenario: forty rules, four for each of ten numbers, judged on a change that adds to `a.py` one import of `c.py`: by its id, `<number>-a` is kept, `<number>-b` forbids what the base holds already, `<number>-c` is judged on no graph, and `<number>-d` forbids what the change adds. Then the same without those of the last letter, the last rule not judged 25 times over; then the first two alone.
///
/// Expected behavior:
/// - the ten with a new breach and the ten not judged are named, in the order of their ids, and forty are counted;
/// - the second names twenty of the rules not judged;
/// - the last names, of the twenty, every one, refusing nothing.
#[test]
fn the_rules_that_a_check_names_are_those_with_the_most_to_say() {
    let of = |letter: &str, at: usize| {
        let id = format!("r{at:02}-{letter}");
        match letter {
            "a" => forbid(id, "c.py", Some("a.py")),
            "b" => forbid(id, "a.py", Some("b.py")),
            "c" => forbid(id, "a.py", None),
            _ => forbid(id, "a.py", Some("c.py")),
        }
    };
    let rules = |letters: &[&str], many: usize| -> Vec<Declaration> {
        let each = (0..many).flat_map(|at| letters.iter().map(move |letter| of(letter, at)));
        each.collect()
    };
    let unjudged = [rules(&["a", "b"], 10), rules(&["c"], 25)].concat();

    let (every, refused, kept) = (
        changed(&rules(&["a", "b", "c", "d"], 10), Certainty::Certain),
        changed(&unjudged, Certainty::Certain),
        changed(&rules(&["a", "b"], 10), Certainty::Certain),
    );

    let ids =
        |ruled: &Ruled| -> Vec<String> { ruled.rules.iter().map(|rule| rule.id.clone()).collect() };
    let named = |letters: [&str; 2]| -> Vec<String> {
        let each = (0..10).flat_map(|at| letters.map(|letter| format!("r{at:02}-{letter}")));
        each.collect()
    };
    assert_eq!((ids(&every), every.totals.rules), (named(["c", "d"]), 40));
    assert_eq!((every.new.len(), every.totals.owed), (10, 10));
    let first: Vec<String> = (0..NAMED).map(|at| format!("r{at:02}-c")).collect();
    assert_eq!((ids(&refused), refused.totals.rules), (first, 45));
    assert_eq!(ids(&kept), named(["a", "b"]));
    let each = [&every, &refused, &kept].map(|ruled| ruled.refuses);
    assert_eq!(each, [true, true, false]);
}

/// A check refuses a new certain breach, of a rule that it names or not, and a rule that was not judged; a new possible breach and an owed one refuse nothing.
///
/// Scenario: one rule that forbids the import that the change adds, where that import is certain and where it is possible; one that forbids what the base holds; one judged on no graph; and 26 rules, the first 25 each broken by the possible import, and the last by a certain one that the change adds too.
///
/// Expected behavior:
/// - the certain new breach and the rule not judged refuse the change, and the possible one and the owed one do not;
/// - the possible breach is named all the same, its rule possibly broken;
/// - the 26 rules refuse the change, though the last is neither named nor are its breaches, and the 25 alone do not.
#[test]
fn a_new_certain_breach_and_a_rule_not_judged_refuse_the_change_and_no_other() {
    let one = |from: &str, to: Option<&str>| [forbid("r".to_owned(), from, to)];
    let (new, owed) = (one("a.py", Some("c.py")), one("a.py", Some("b.py")));

    let certain = changed(&new, Certainty::Certain);
    let possible = changed(&new, Certainty::Possible);
    let held = changed(&owed, Certainty::Certain);
    let unjudged = changed(&one("a.py", None), Certainty::Certain);

    let refuses = [&certain, &possible, &held, &unjudged].map(|ruled| ruled.refuses);
    assert_eq!(refuses, [true, false, false, true]);
    let [found] = &possible.new[..] else {
        panic!("the possible breach is named: {:?}", possible.new);
    };
    assert_eq!(found.span, ("a.py".to_owned(), None));
    assert_eq!(possible.rules[0].verdict, Some(Verdict::PossiblyBroken));
    let mut many: Vec<Declaration> = (0..25)
        .map(|at| forbid(format!("r{at}"), "a.py", Some("c.py")))
        .collect();
    let without = changed(&many, Certainty::Possible);
    many.push(forbid("z".to_owned(), "b.py", Some("c.py")));
    let with = changed(&many, Certainty::Possible);
    let named = |ruled: &Ruled| ruled.rules.iter().any(|rule| rule.id == "z");
    assert_eq!((without.refuses, with.refuses), (false, true));
    assert!(!named(&with) && with.new.iter().all(|found| found.code != "z"));
}

/// A new breach by its span and its cause.
type Spanned = ((String, Option<u32>), Option<Vec<usize>>);

/// Returns what a forbid that `a.py` reach `c.py` says of a change that adds the chain from `a.py` through `b.py` to `c.py`, each edge at the line given or at none.
fn reached(lines: [Option<u32>; 2]) -> Ruled {
    let named = |path: &str| Selector::read(path, "").unwrap();
    let rule = Declaration {
        rule: Rule {
            id: "shop/no-reach".to_owned(),
            form: Form::Forbid {
                subject: Subject {
                    set: named("a.py"),
                    grain: Grain::Files,
                },
                to: named("c.py"),
                forbids: Forbids::Reaching,
                avoiding: None,
                granted: Vec::new(),
            },
            followed: Followed::up_to(Point::Loaded),
            universe: Universe::Sources,
        },
        mode: Mode::Hold,
        why: Some("It is so.".to_owned()),
        fix: Some("Take it out.".to_owned()),
        place: None,
    };
    let graph = |edges: &[(&str, &str, Option<u32>)]| {
        let mut builder = Builder::default();
        for path in ["a.py", "b.py", "c.py"] {
            builder.file(path, Kind::Source);
        }
        for (from, to, line) in edges {
            let line = line.and_then(NonZeroU32::new);
            builder.edge(
                from,
                to,
                Certainty::Certain,
                Loads::AtImport,
                "conftest",
                line,
            );
        }
        builder.freeze().unwrap()
    };
    let [first, second] = lines;
    let (base, head) = (
        graph(&[]),
        graph(&[("a.py", "b.py", first), ("b.py", "c.py", second)]),
    );
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&base), Graph::of(&head));
    ruled(&head, &[(base, &Vec::new())], &[rule], (&[], &[]))
}

/// A new breach that no one import that the change adds stands for is named all the same, its span at the first hop of its cause that keeps a line, or else at its cause's first.
///
/// Scenario: a forbid that `a.py` reach `c.py`, following every edge, judged on a change that adds both edges of the chain from `a.py` through `b.py` to `c.py`: the first at no line and the second at line 3; then both at none.
///
/// Expected behavior:
/// - in each, the one breach is named, and its cause is both hops;
/// - its span is at `b.py`, line 3, in the first, and at `a.py`, at no line, in the second.
#[test]
fn a_breach_named_for_no_import_has_its_span_at_the_first_hop_of_its_cause_that_keeps_a_line() {
    let (lined, unlined) = (reached([None, Some(3)]), reached([None, None]));

    let said = |ruled: &Ruled| -> Vec<Spanned> {
        let each = ruled.new.iter();
        each.map(|found| (found.span.clone(), found.cause.clone()))
            .collect()
    };
    let span = |file: &str, line: Option<u32>| (file.to_owned(), line);
    assert_eq!(said(&lined), [(span("b.py", Some(3)), Some(vec![0, 1]))]);
    assert_eq!(said(&unlined), [(span("a.py", None), Some(vec![0, 1]))]);
}
