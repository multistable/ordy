// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid's owed breach made new by an import that the change adds from its member straight into what it reaches, counted and built by a check on changes written by hand: the breach proved by that import alone, a grant's and an exception's import no such hop, and a standing accept that does not take it on (7.17 and 16.6 of `docs/spec/rules.md`, 4.2 of `docs/spec/record.md`).

use std::num::NonZeroU32;

use graph::{
    Alignment, Base, Builder, Certainty, Cut, Followed, Graph, Head, Hop, Kind, Loads, Node, Point,
    Selector, Snapshot,
};
use ordy_rules::{
    Accept, Aside, Changes, Forbids, Form, Grain, Grant, Proof, Rule, Split, Standing, State,
    Subject, Universe, compare, judge_all,
};

/// The files of every graph here: two of the unit `web`, two of the unit
/// `store`, and one of no unit between them.
const FILES: [&str; 5] = [
    "web/page.py",
    "web/hub.py",
    "lib/glue.py",
    "store/db.py",
    "store/rows.py",
];

/// Returns a graph of [`FILES`], each of `edges` a certain import at
/// import of a file's last name to another's, at the line of its place
/// among them, counted from 1.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(edges: &[(&str, &str)]) -> Snapshot {
    let mut builder = Builder::default();
    let path = |name: &str| FILES.iter().find(|file| file.contains(name)).unwrap();
    for file in FILES {
        builder.file(file, Kind::Source);
    }
    builder.unit("web", &["web/page.py", "web/hub.py"]);
    builder.unit("store", &["store/db.py", "store/rows.py"]);
    for (line, (from, to)) in (1..).zip(edges) {
        builder.edge(
            path(from),
            path(to),
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            NonZeroU32::new(line),
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the forbid `web/no-store` of the units of `web`'s files to the
/// files of `store`, on what they load, or with `direct = true` on what
/// they name; each of `granted` lets a file of its path be named by a file
/// of its `to`.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn forbid(forbids: Forbids, granted: &[(&str, &str)]) -> Rule {
    let set = |text: &str| Selector::read(text, "").unwrap();
    Rule {
        id: "web/no-store".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: set("//web/**"),
                grain: Grain::Units,
            },
            to: set("//store/**"),
            forbids,
            avoiding: None,
            granted: granted
                .iter()
                .map(|(path, to)| Grant {
                    path: set(path),
                    to: set(to),
                })
                .collect(),
        },
        followed: Followed::up_to(Point::Loaded),
        universe: Universe::Sources,
    }
}

/// What a check says of the rule: what it counts, how many breaches each
/// accept takes on, and each lead's state, the path that its proof starts
/// at, its proof's hops and its cause, each hop as its two paths, and the
/// import that it stands for.
type Said = (Standing, Vec<usize>, Vec<Lead>);

/// A lead as its state, the path that its proof starts at, its proof's
/// hops, its cause and the import that it stands for.
type Lead = (State, String, Vec<String>, Vec<String>, Option<String>);

/// Returns `hop`, of `head`, as its two paths.
fn named(head: &Graph<'_, Head>, hop: &Hop<Head>) -> String {
    let path = |file| head.path(file).unwrap_or_default().to_owned();
    match hop {
        Hop::File(edge) => format!("{} {}", path(edge.from), path(edge.to)),
        Hop::External(_) | Hop::Missing(_) => format!("{} out", path(hop.from())),
    }
}

/// Returns what a check says of `rule` on the change from `base` to `head`,
/// with `accepts` and the cut on the head of each of `masked`, two paths.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn said(
    rule: Rule,
    (base, head): (&Snapshot, &Snapshot),
    (accepts, masked): (Vec<Accept>, &[(&str, &str)]),
) -> Said {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(base), Graph::of(head));
    let aligned = [Alignment::of(base, head)];
    let rules = [rule];
    let file = |path: &str| head.file(path).unwrap();
    let cut = Cut::of(
        masked
            .iter()
            .map(|(from, to)| (file(from), Node::File(file(to)))),
    );
    let asides = [Aside {
        head: cut,
        accepts,
        ..Aside::default()
    }];
    let changes = Changes::set_aside(&head, &aligned, (&rules, &asides));
    let leads = changes
        .built(changes.leads(0))
        .into_iter()
        .zip(changes.leads(0))
        .map(|(built, handle)| {
            let (start, hops) = match &built.breach.proof {
                Proof::Chain(chain) => (
                    match chain.start {
                        Node::File(file) => head.path(file).unwrap_or_default().to_owned(),
                        Node::External(_) => String::new(),
                    },
                    chain.hops.iter().map(|hop| named(&head, hop)).collect(),
                ),
                Proof::Hop(hop) => (
                    head.path(hop.from()).unwrap_or_default().to_owned(),
                    vec![named(&head, hop)],
                ),
                Proof::Cycle { .. } => (String::new(), Vec::new()),
            };
            let cause = built.cause.iter().map(|hop| named(&head, hop)).collect();
            let import = built.import.as_ref().map(|hop| named(&head, hop));
            (handle.state, start, hops, cause, import)
        })
        .collect();
    (changes.standing(0).unwrap(), changes.taken(0), leads)
}

/// Returns `certain` certain breaches.
const fn certain(certain: usize) -> Split {
    Split {
        certain,
        possible: 0,
    }
}

/// Returns a new accept of `web`'s breaches of `second`, a file's path.
fn accept(second: &str) -> Accept {
    Accept {
        members: ["web".to_owned()].into(),
        seconds: [second.to_owned()].into(),
        standing: false,
    }
}

/// An import that a change adds from a unit's file straight into a file that the unit already reached through another file makes its owed breach new, proved by that import alone, which is its cause and the import that it stands for; compared with itself, the same head owes it.
///
/// Scenario: the forbid of `web` to `store` on what it loads. The base imports `web/page.py` to `lib/glue.py` and `lib/glue.py` to `store/db.py`, so `web` owes `store/db.py`; the head adds `web/page.py` to `store/db.py`. The change is counted, and the head compared with the base and with itself.
///
/// Expected behavior:
/// - one certain breach new, none owed and none paid;
/// - its lead starts at `web/page.py` and is proved by the one hop `web/page.py` to `store/db.py`, its cause and the import that it stands for;
/// - compared with the base, the breach is new with that one hop as its cause; compared with itself, it is owed.
#[test]
fn a_straight_import_into_what_a_unit_already_reached_is_new_and_its_proof() {
    let base = frozen(&[("page", "glue"), ("glue", "db")]);
    let head = frozen(&[("page", "glue"), ("glue", "db"), ("page", "db")]);
    let added = "web/page.py store/db.py".to_owned();

    let (standing, _, leads) = said(
        forbid(Forbids::Reaching, &[]),
        (&base, &head),
        (Vec::new(), &[]),
    );
    let rules = [forbid(Forbids::Reaching, &[])];
    let (old, new): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&base), Graph::of(&head));
    let (on_base, on_head) = (judge_all(&old, &rules), judge_all(&new, &rules));
    let against = compare(&Alignment::of(old, new), &rules, &on_base, &on_head);
    let itself: Graph<'_, Base> = Graph::of(&head);
    let on_itself = judge_all(&itself, &rules);
    let alone = compare(&Alignment::of(itself, new), &rules, &on_itself, &on_head);
    let stated = |compared: &[Result<ordy_rules::Compared<'_>, graph::Unbound>]| {
        compared
            .iter()
            .flatten()
            .flat_map(|one| &one.head)
            .map(|stated| {
                let cause = stated.cause.iter().map(|hop| named(&new, hop)).collect();
                (stated.state, cause)
            })
            .collect::<Vec<(State, Vec<String>)>>()
    };

    assert_eq!(
        (standing.new, standing.owed, standing.paid),
        (certain(1), certain(0), certain(0))
    );
    assert_eq!(
        leads,
        [(
            State::New,
            "web/page.py".to_owned(),
            vec![added.clone()],
            vec![added.clone()],
            Some(added.clone())
        )]
    );
    assert_eq!(stated(&against), [(State::New, vec![added])]);
    assert_eq!(stated(&alone), [(State::Owed, Vec::new())]);
}

/// A second file of a unit that imports a file that another file of the unit already imports makes the unit's owed breach new, the new import its proof; a head that adds nothing owes it.
///
/// Scenario: the forbid of `web` to `store` on what it loads. The base imports `web/hub.py` to `store/db.py`; one head adds `web/page.py` to `store/db.py`, whose path comes after `web/hub.py`'s, and another is the base's.
///
/// Expected behavior:
/// - against the first head, one certain breach new and none owed, its lead proved by `web/page.py` to `store/db.py` alone, which is its cause;
/// - against the second, one owed and none new.
#[test]
fn a_second_file_of_a_unit_importing_what_the_unit_imports_makes_its_breach_new() {
    let base = frozen(&[("hub", "db")]);
    let head = frozen(&[("hub", "db"), ("page", "db")]);
    let added = "web/page.py store/db.py".to_owned();

    let (second, _, leads) = said(
        forbid(Forbids::Reaching, &[]),
        (&base, &head),
        (Vec::new(), &[]),
    );
    let (same, _, _) = said(
        forbid(Forbids::Reaching, &[]),
        (&base, &base),
        (Vec::new(), &[]),
    );

    assert_eq!((second.new, second.owed), (certain(1), certain(0)));
    assert_eq!(
        leads,
        [(
            State::New,
            "web/page.py".to_owned(),
            vec![added.clone()],
            vec![added.clone()],
            Some(added)
        )]
    );
    assert_eq!((same.new, same.owed), (certain(0), certain(1)));
}

/// A change that swaps an import into a file of the second set for one into another that the first reached makes the second's breach new and pays the first's.
///
/// Scenario: the forbid of `web` to `store` on what it loads. The base imports `web/page.py` to `store/db.py` and `store/db.py` to `store/rows.py`, so `web` owes both; the head imports `web/page.py` to `store/rows.py` instead of to `store/db.py`.
///
/// Expected behavior:
/// - one certain breach new, none owed, and one certain paid;
/// - the lead is `web`'s breach of `store/rows.py`, proved by `web/page.py` to `store/rows.py` alone.
#[test]
fn a_swap_for_an_import_into_a_file_already_reached_is_new() {
    let base = frozen(&[("page", "db"), ("db", "rows")]);
    let head = frozen(&[("page", "rows"), ("db", "rows")]);
    let added = "web/page.py store/rows.py".to_owned();

    let (swapped, _, leads) = said(
        forbid(Forbids::Reaching, &[]),
        (&base, &head),
        (Vec::new(), &[]),
    );

    assert_eq!(
        (swapped.new, swapped.owed, swapped.paid),
        (certain(1), certain(0), certain(1))
    );
    assert_eq!(
        leads,
        [(
            State::New,
            "web/page.py".to_owned(),
            vec![added.clone()],
            vec![added.clone()],
            Some(added)
        )]
    );
}

/// An import that a grant lets through, or that an exception masks on the head, is no straight hop: the unit's breach stays owed.
///
/// Scenario: the forbid with `direct = true` of `web` to `store`. The base imports `web/hub.py` to `store/db.py`; the head adds `web/page.py` to `store/db.py`. The rule is counted with a grant that lets `web/page.py` name `store/db.py`; then with no grant and the head's import from `web/page.py` to `store/db.py` masked; then with neither.
///
/// Expected behavior:
/// - with the grant: one owed and none new;
/// - with the import masked: one owed and none new;
/// - with neither: one new, proved by the hop from `web/page.py` to `store/db.py`.
#[test]
fn a_granted_or_masked_import_is_no_straight_hop() {
    let base = frozen(&[("hub", "db")]);
    let head = frozen(&[("hub", "db"), ("page", "db")]);
    let grant = [("//store/db.py", "//web/page.py")];

    let (granted, _, _) = said(
        forbid(Forbids::Naming, &grant),
        (&base, &head),
        (Vec::new(), &[]),
    );
    let (masked, _, _) = said(
        forbid(Forbids::Naming, &[]),
        (&base, &head),
        (Vec::new(), &[("web/page.py", "store/db.py")]),
    );
    let (neither, _, leads) = said(
        forbid(Forbids::Naming, &[]),
        (&base, &head),
        (Vec::new(), &[]),
    );

    assert_eq!((granted.new, granted.owed), (certain(0), certain(1)));
    assert_eq!((masked.new, masked.owed), (certain(0), certain(1)));
    assert_eq!((neither.new, neither.owed), (certain(1), certain(0)));
    assert_eq!(
        leads.iter().map(|lead| lead.2.clone()).collect::<Vec<_>>(),
        [vec!["web/page.py store/db.py".to_owned()]]
    );
}

/// A standing accept, which the base declares too, does not take on a breach that a straight import makes new; an accept that the change adds does.
///
/// Scenario: the forbid of `web` to `store` on what it loads. The base imports `web/hub.py` to `store/db.py`; the head adds `web/page.py` to `store/db.py`. The rule is counted with a standing accept of `web`'s breaches of `store/db.py`, then with a new one.
///
/// Expected behavior:
/// - with the standing accept: one new, none accepted, and the accept takes on none;
/// - with the new accept: none new, one accepted among the owed, and the accept takes on one.
#[test]
fn a_standing_accept_does_not_take_on_a_straight_breach_and_a_new_one_does() {
    let base = frozen(&[("hub", "db")]);
    let head = frozen(&[("hub", "db"), ("page", "db")]);

    let (standing, taken_by_standing, _) = said(
        forbid(Forbids::Reaching, &[]),
        (&base, &head),
        (
            vec![Accept {
                standing: true,
                ..accept("store/db.py")
            }],
            &[],
        ),
    );
    let (added, taken_by_added, _) = said(
        forbid(Forbids::Reaching, &[]),
        (&base, &head),
        (vec![accept("store/db.py")], &[]),
    );

    assert_eq!(
        (standing.new, standing.accepted, taken_by_standing),
        (certain(1), certain(0), vec![0])
    );
    assert_eq!(
        (added.new, added.owed, added.accepted, taken_by_added),
        (certain(0), certain(1), certain(1), vec![1])
    );
}
