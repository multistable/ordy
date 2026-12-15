// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which new breaches of a rule stand for the others, on changes written by hand: one for each import that closes a cycle, none for an import between two files that were in one cycle already, and of a forbid one for each import that the change adds on its chains.

use graph::{
    Alignment, Base, Builder, Certainty, Followed, Graph, Head, Hop, Kind, Loads, Point, Selector,
    Snapshot,
};
use ordy_rules::{Changes, Forbids, Form, Grain, Rule, Subject, Universe, defaults};

/// Returns a graph of the source files `a.py` to `f.py`, each of `edges` a certain import, as two of their letters.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(edges: &[&str]) -> Snapshot {
    let mut builder = Builder::default();
    let path = |name: &str| format!("{name}.py");
    for file in ["a", "b", "c", "d", "e", "f"] {
        builder.file(&path(file), Kind::Source);
    }
    for edge in edges {
        let (from, to) = edge.split_at(1);
        let certain = Certainty::Certain;
        builder.edge(
            &path(from),
            &path(to),
            certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// What a change says of the rule of cycles: how many new breaches and how many owed ones, and each lead as its two files, with its cause and the import that it stands for, each hop as its two letters.
type Said = (usize, usize, Vec<Lead>);

/// A lead as its two files, its cause, and the import that it stands for.
type Lead = (String, Vec<String>, Option<String>);

/// Returns what the change from `base` to `head`, each the edges of a graph of `frozen`, says of the rule of cycles.
fn said(base: &[&str], head: &[&str]) -> Said {
    let rules: Vec<_> = defaults().into_iter().map(|default| default.rule).collect();
    said_by(&rules, base, head)
}

/// Returns a forbid that the files that `from` names load none that `to` names.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn forbid(from: &str, to: &str) -> Rule {
    let set = |text: &str| Selector::read(text, "").unwrap();
    Rule {
        id: "shop/no-reach".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: set(from),
                grain: Grain::Files,
            },
            to: set(to),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::up_to(Point::Loaded),
        universe: Universe::Sources,
    }
}

/// Returns what the change from `base` to `head`, each the edges of a graph of `frozen`, says of the first of `rules`.
fn said_by(rules: &[Rule], base: &[&str], head: &[&str]) -> Said {
    let (old, new) = (frozen(base), frozen(head));
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
    let aligned = [Alignment::of(base, head)];
    let changes = Changes::of(&head, &aligned, rules);
    let letter = |path: &str| path.trim_end_matches(".py").to_owned();
    let hop = |hop: &Hop<Head>| match hop {
        Hop::File(edge) => {
            let of = |file| letter(head.path(file).unwrap_or_default());
            of(edge.from) + &of(edge.to)
        }
        Hop::External(_) | Hop::Missing(_) => String::new(),
    };
    let built = changes.built(changes.leads(0));
    let leads = built.iter().map(|built| {
        let [first, second] = built.breach.identity.fingerprint();
        (
            letter(first) + &letter(second),
            built.cause.iter().map(hop).collect(),
            built.import.as_ref().map(hop),
        )
    });
    let leads = leads.collect();
    let standing = changes.standing(0);
    let counted = |pick: fn(ordy_rules::Standing) -> ordy_rules::Split| {
        standing.map_or(0, |standing| pick(standing).total())
    };
    (
        counted(|standing| standing.new),
        counted(|standing| standing.owed),
        leads,
    )
}

/// Returns a lead as `said` gives it.
fn lead(pair: &str, cause: &[&str], import: Option<&str>) -> Lead {
    let cause = cause.iter().map(|hop| (*hop).to_owned()).collect();
    (pair.to_owned(), cause, import.map(str::to_owned))
}

/// One import that closes a cycle of many files is told once, by the breach between its own two ends, and the rest are counted.
///
/// Scenario: on the base each of six files imports the next; the change adds an import from the last to the first.
///
/// Expected behavior:
/// - fifteen pairs are new, and one leads: the first file and the last, whose cause is the import, which it stands for.
#[test]
fn one_import_that_closes_a_cycle_leads_once_and_the_other_pairs_are_counted() {
    let base = ["ab", "bc", "cd", "de", "ef"];

    let change = said(&base, &["ab", "bc", "cd", "de", "ef", "fa"]);

    let leads = vec![lead("af", &["fa"], Some("fa"))];
    assert_eq!(change, (15, 0, leads));
}

/// Two imports that each close a cycle of their own lead each with its own cause, and two that close one cycle together lead each with both in its cause, and each stands for its own import.
///
/// Scenario: `a` to `c`, and `d` to `f`, each import the next, and the change closes each of the two; then `a` imports `b` and `c` imports `d`, and the change adds an import from `b` to `c` and one from `d` to `a`.
///
/// Expected behavior:
/// - in the first, `a` and `c` lead with the one import, and `d` and `f` with the other;
/// - in the second, `a` and `d` lead, and `b` and `c`, and each one's cause holds both imports in the order of its chain, so that the import that `a` and `d` stand for is the second of their cause;
/// - each leads for its own import.
#[test]
fn each_import_that_closes_a_cycle_leads_for_itself() {
    let apart = said(
        &["ab", "bc", "de", "ef"],
        &["ab", "bc", "ca", "de", "ef", "fd"],
    );
    let together = said(&["ab", "cd"], &["ab", "bc", "cd", "da"]);

    let own = vec![
        lead("ac", &["ca"], Some("ca")),
        lead("df", &["fd"], Some("fd")),
    ];
    assert_eq!(apart, (6, 0, own));
    let both = vec![
        lead("ad", &["bc", "da"], Some("da")),
        lead("bc", &["bc", "da"], Some("bc")),
    ];
    assert_eq!(together, (6, 0, both));
}

/// An import between two files that the base holds in one cycle leads nothing, and the change's other import, which widens that cycle, does.
///
/// Scenario: on the base `a`, `b` and `c` import each other in a ring, and `c` imports `d`; the change adds an import from `a` to `c`, and one from `d` to `a`.
///
/// Expected behavior:
/// - three pairs are owed and three are new, those of `d`;
/// - the one lead is `a` and `d`, for the import from `d`, though its chain passes the other import.
#[test]
fn an_import_within_a_cycle_that_the_base_holds_leads_nothing() {
    let base = ["ab", "bc", "ca", "cd"];

    let change = said(&base, &["ab", "bc", "ca", "cd", "ac", "da"]);

    assert_eq!(change, (3, 3, vec![lead("ad", &["ac", "da"], Some("da"))],));
}

/// A change that adds no breach leads nothing, and an import of a file that the change adds leads like any other.
///
/// Scenario: `a`, `b` and `c` to `f` stand in one ring on the base and on the head; then, on the base, the ring is broken at `e`, which imports nothing and which nothing imports, and the head closes it through `e`.
///
/// Expected behavior:
/// - in the first every pair is owed, and nothing leads;
/// - in the second each of the two imports leads for itself, with both in its cause.
#[test]
fn a_change_that_adds_no_breach_leads_nothing() {
    let ring = ["ab", "be", "ec", "cd", "df", "fa"];

    let kept = said(&ring, &ring);
    let closed = said(&["ab", "cd", "df", "fa"], &ring);

    assert_eq!(kept, (0, 15, Vec::new()));
    let both = vec![
        lead("be", &["be", "ec"], Some("be")),
        lead("ce", &["be", "ec"], Some("ec")),
    ];
    assert_eq!(closed, (15, 0, both));
}

/// A forbid's new breaches whose chains hold imports that the change adds are told once for each such import, by the first breach whose cause holds it, the shorter chain before the longer, and the rest are counted; a breach that an import joins the two ends of is told for it.
///
/// Scenario: a forbid that `a` and `b` load none of `e` and `f`. On the base `a` and `b` import `c`, and `d` imports `e` and `f`; the change adds an import from `c` to `d`. Then, on a base where `a` imports `c` and `b` imports `d`, the change adds an import from `c` to `e` and one from `d` to `f`. Then a forbid that `a` load neither `c` nor `d`: on the base `b` imports `d`, and the change adds imports from `a` to `b` and to `c`. Last, a forbid that `a` load neither `b` nor `c`, on a base of no import, and a change that adds an import from `a` to `c` and one from `c` to `b`.
///
/// Expected behavior:
/// - in the first, four breaches are new, and one leads, `a` and `e`, whose cause is the one import;
/// - in the second, two are new, and each leads with its own import as its cause;
/// - in the third, two are new, and both lead: `a` and `c` for the import that joins them, and `a` and `d` for the import from `a` to `b`, which no other lead holds;
/// - in the last, both lead too: `a` and `c` for the import that joins them, though `a` and `b`, before it by fingerprint, hold that import on a longer chain, and `a` and `b` for the import from `c` to `b`.
#[test]
fn a_forbid_leads_once_for_each_import_that_the_change_adds_on_its_chains() {
    let rule = [forbid("a.py union b.py", "e.py union f.py")];
    let funnel = said_by(
        &rule,
        &["ac", "bc", "de", "df"],
        &["ac", "bc", "cd", "de", "df"],
    );
    let apart = said_by(&rule, &["ac", "bd"], &["ac", "bd", "ce", "df"]);
    let beside = said_by(
        &[forbid("a.py", "c.py union d.py")],
        &["bd"],
        &["ab", "ac", "bd"],
    );
    let shorter = said_by(&[forbid("a.py", "b.py union c.py")], &[], &["ac", "cb"]);

    assert_eq!(funnel, (4, 0, vec![lead("ae", &["cd"], None)]));
    let own = vec![lead("ae", &["ce"], None), lead("bf", &["df"], None)];
    assert_eq!(apart, (2, 0, own));
    let both = vec![lead("ac", &["ac"], Some("ac")), lead("ad", &["ab"], None)];
    assert_eq!(beside, (2, 0, both));
    let first = vec![
        lead("ab", &["ac", "cb"], None),
        lead("ac", &["ac"], Some("ac")),
    ];
    assert_eq!(shorter, (2, 0, first));
}
