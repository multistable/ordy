// SPDX-License-Identifier: MIT OR Apache-2.0
//! What declarations set aside of a rule, counted by a check on changes written by hand: an exception's cut on each graph, of a forbid and of an acyclic rule, and an accept's breaches owed and never new (section 16 of `docs/spec/rules.md`).

use graph::{
    Alignment, Base, Builder, Certainty, Cut, FileId, Followed, Graph, Head, Kind, Loads, Node,
    Point, Role, Selector, Snapshot,
};
use ordy_rules::{
    Accept, Aside, Changes, Forbids, Form, Grain, Rule, Split, Standing, Subject, Universe,
};

/// Returns a graph of the source files `a.py` to `d.py`, each of `edges` a certain import, as two of their letters.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(edges: &[&str]) -> Snapshot {
    let mut builder = Builder::default();
    for file in ["a", "b", "c", "d"] {
        builder.file(&format!("{file}.py"), Kind::Source);
    }
    for edge in edges {
        let (from, to) = edge.split_at(1);
        builder.edge(
            &format!("{from}.py"),
            &format!("{to}.py"),
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the rule `id` of `form`, of the sets that `subject` and `to` write, following every edge up to `loaded`.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn rule(subject: &str, to: Option<&str>) -> Rule {
    let set = |text: &str| Selector::read(text, "").unwrap();
    let subject = Subject {
        set: set(subject),
        grain: Grain::Files,
    };
    let form = match to {
        Some(to) => Form::Forbid {
            subject,
            to: set(to),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        None => Form::Acyclic {
            subject,
            avoiding: None,
        },
    };
    Rule {
        id: "shop/rule".to_owned(),
        form,
        followed: Followed::up_to(Point::Loaded),
        universe: Universe::Sources,
    }
}

/// Returns the cut, on `graph`, of the import from `from` to `to`, each a file's letter.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn cut<R: Role>(graph: &Graph<'_, R>, from: &str, to: &str) -> Cut<R> {
    let file = |name: &str| -> FileId<R> { graph.file(&format!("{name}.py")).unwrap() };
    Cut::of([(file(from), Node::File(file(to)))])
}

/// Returns what `rule` counts of the change from `base` to `head`, with what `aside` sets aside of it, as its new, owed, paid and accepted breaches, certain and possible.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn counted(
    rule: Rule,
    (base, head): (&Snapshot, &Snapshot),
    aside: impl Fn(&Graph<'_, Head>, &Graph<'_, Base>) -> Aside,
) -> (Standing, Vec<usize>) {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(base), Graph::of(head));
    let aligned = [Alignment::of(base, head)];
    let rules = [rule];
    let asides = [aside(&head, &base)];
    let changes = Changes::set_aside(&head, &aligned, (&rules, &asides));
    (changes.standing(0).unwrap(), changes.taken(0))
}

/// Returns `certain` certain breaches.
const fn certain(certain: usize) -> Split {
    Split {
        certain,
        possible: 0,
    }
}

/// An exception's cut is the rule's on each graph: a forbid's route through a masked import is no breach on the base or on the head, and a breach that only an unmasked import makes is new.
///
/// Scenario: a forbid of what `a.py` loads of `c.py`; the base imports `a` to `b` and `b` to `c`, and the head adds `a` to `c`; the exception masks `b` to `c` on both graphs, and then `a` to `c` on the head too.
///
/// Expected behavior:
/// - with `b` to `c` masked: one certain breach new, `a.py` to `c.py` by its own import, none owed and none paid;
/// - with both masked: no breach at all, the verdict kept;
/// - with no exception: one owed and none new, as on a rule with nothing set aside.
#[test]
fn an_exception_s_cut_is_the_rule_s_on_each_graph() {
    let (base, head) = (frozen(&["ab", "bc"]), frozen(&["ab", "bc", "ac"]));
    let masked = |both: bool| {
        move |head: &Graph<'_, Head>, base: &Graph<'_, Base>| {
            let on_head = if both {
                Cut::of([
                    (
                        head.file("b.py").unwrap(),
                        Node::File(head.file("c.py").unwrap()),
                    ),
                    (
                        head.file("a.py").unwrap(),
                        Node::File(head.file("c.py").unwrap()),
                    ),
                ])
            } else {
                cut(head, "b", "c")
            };
            Aside {
                head: on_head,
                bases: vec![cut(base, "b", "c")],
                accepts: Vec::new(),
            }
        }
    };

    let (one, _) = counted(rule("a.py", Some("c.py")), (&base, &head), masked(false));
    let (both, _) = counted(rule("a.py", Some("c.py")), (&base, &head), masked(true));
    let (none, _) = counted(rule("a.py", Some("c.py")), (&base, &head), |_, _| {
        Aside::default()
    });

    assert_eq!(
        (one.new, one.owed, one.paid),
        (certain(1), certain(0), certain(0))
    );
    assert_eq!(
        (both.new, both.owed, both.paid),
        (certain(0), certain(0), certain(0))
    );
    assert_eq!(both.verdict, ordy_rules::Verdict::Kept);
    assert_eq!(
        (none.new, none.owed, none.paid),
        (certain(0), certain(1), certain(0))
    );
}

/// An acyclic rule with an exception is counted with its cut on each graph, as a forbid is: a cycle through a masked import is none.
///
/// Scenario: an acyclic rule of `a.py`, `b.py` and `c.py`; the base imports `a` to `b`, and the head adds `b` to `a` and `b` to `c`, `c` to `b`; the exception masks `b` to `a` on the head.
///
/// Expected behavior:
/// - one certain breach new, `b.py` and `c.py`, and none owed or paid.
#[test]
fn an_acyclic_rule_is_counted_with_its_exception_s_cut() {
    let (base, head) = (frozen(&["ab"]), frozen(&["ab", "ba", "bc", "cb"]));

    let (standing, _) = counted(
        rule("a.py union b.py union c.py", None),
        (&base, &head),
        |head, _| Aside {
            head: cut(head, "b", "a"),
            bases: Vec::new(),
            accepts: Vec::new(),
        },
    );

    assert_eq!(
        (standing.new, standing.owed, standing.paid),
        (certain(1), certain(0), certain(0))
    );
}

/// A breach that an accept takes on is accepted: counted among the owed and as accepted, and never new, though the base lacks it; an accept counts what it takes on, none where it names no breach.
///
/// Scenario: a forbid of what `a.py` loads of `c.py` and `d.py`; the base imports nothing, and the head imports `a` to `c` and `a` to `d`; one accept names `a.py` and `c.py`, and another `b.py` and `d.py`.
///
/// Expected behavior:
/// - one certain breach new, `a.py` to `d.py`, one owed and accepted, `a.py` to `c.py`, none paid;
/// - the first accept takes on one breach, and the second none.
#[test]
fn an_accepted_breach_is_owed_and_never_new() {
    let (base, head) = (frozen(&[]), frozen(&["ac", "ad"]));
    let accept = |member: &str, second: &str| Accept {
        members: [member.to_owned()].into(),
        seconds: [second.to_owned()].into(),
        standing: false,
    };

    let (standing, taken) = counted(
        rule("a.py", Some("c.py union d.py")),
        (&base, &head),
        |_, _| Aside {
            accepts: vec![accept("a.py", "c.py"), accept("b.py", "d.py")],
            ..Aside::default()
        },
    );

    assert_eq!(
        (
            standing.new,
            standing.owed,
            standing.accepted,
            standing.paid
        ),
        (certain(1), certain(1), certain(1), certain(0))
    );
    assert_eq!(taken, [1, 0]);
}

/// A new breach's cause reads the base as its rule follows it there, without the cut of its exceptions: an import that the base cuts is in the cause.
///
/// Scenario: a forbid of what `a.py` loads of `c.py`; the base and the head both import `a` to `c`, and the exception masks it on the base alone, as its ends there name it.
///
/// Expected behavior:
/// - one certain breach new, whose cause is its one import, `a.py` to `c.py`.
#[test]
fn a_new_breach_s_cause_reads_the_base_without_its_cut() {
    let (base, head) = (frozen(&["ac"]), frozen(&["ac"]));
    let (old, new): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&base), Graph::of(&head));
    let aligned = [Alignment::of(old, new)];
    let rules = [rule("a.py", Some("c.py"))];
    let asides = [Aside {
        bases: vec![cut(&old, "a", "c")],
        ..Aside::default()
    }];

    let changes = Changes::set_aside(&new, &aligned, (&rules, &asides));

    let built = changes.built(changes.leads(0));
    let caused: Vec<usize> = built.iter().map(|built| built.cause.len()).collect();
    assert_eq!(
        changes.standing(0).map(|standing| standing.new),
        Some(certain(1))
    );
    assert_eq!(caused, [1]);
}

/// An accept of an acyclic rule takes on a pair whichever of its two members its first end names.
///
/// Scenario: the accept names `b.py` as its first end and `a.py` as its second; the pair of an acyclic rule is `a.py` and `b.py`, the first by its name first.
///
/// Expected behavior:
/// - the accept takes on the pair, and one that names `c.py` and `a.py` does not.
#[test]
fn an_accept_takes_on_an_acyclic_pair_in_either_order() {
    let identity = ordy_rules::Identity::Acyclic {
        rule: "shop/rule".to_owned(),
        first: ordy_rules::Member::File("a.py".to_owned()),
        second: ordy_rules::Member::File("b.py".to_owned()),
    };
    let accept = |member: &str, second: &str| Accept {
        members: [member.to_owned()].into(),
        seconds: [second.to_owned()].into(),
        standing: false,
    };

    assert!(accept("b.py", "a.py").takes(&identity));
    assert!(!accept("c.py", "a.py").takes(&identity));
}
