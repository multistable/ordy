// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an accept takes on, counted by a check on changes written by hand: a possible breach as possible, an acyclic rule's pairs that it names alone, listed while the rest is counted with its cut, and of a standing accept only what the base owes; and which imports of an exception are breaches or steps of one, of each form and of an acyclic rule of units whose routes pass a unit (16.5 to 16.8 of `docs/spec/rules.md`).

use graph::{
    Alignment, Base, Builder, Certainty, Cut, Followed, Forest, Graph, Head, Kind, Loads, Node,
    Point, Role, Selector, Snapshot,
};
use ordy_rules::{
    Accept, Aside, Changes, Forbids, Form, Grain, Imports, Rule, Split, Standing, Subject,
    Universe, steps,
};

/// Returns a graph of the source files `a.py` to `e.py`, each of `edges` an import of its certainty, as two of their letters.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(edges: &[(&str, Certainty)]) -> Snapshot {
    let mut builder = Builder::default();
    for file in ["a", "b", "c", "d", "e"] {
        builder.file(&format!("{file}.py"), Kind::Source);
    }
    for (edge, certainty) in edges {
        let (from, to) = edge.split_at(1);
        builder.edge(
            &format!("{from}.py"),
            &format!("{to}.py"),
            *certainty,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns a graph whose `edges` are certain imports.
fn certain_graph(edges: &[&str]) -> Snapshot {
    let edges: Vec<(&str, Certainty)> = edges
        .iter()
        .map(|edge| (*edge, Certainty::Certain))
        .collect();
    frozen(&edges)
}

/// Returns the rule of `form`: a forbid of what `subject` reaches, or names
/// where `naming` says so, of `to`; or, with no `to`, an acyclic rule of
/// `subject`, avoiding `avoiding` where it gives a set.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn rule(subject: &str, (to, naming): (Option<&str>, bool), avoiding: Option<&str>) -> Rule {
    let set = |text: &str| Selector::read(text, "").unwrap();
    let subject = Subject {
        set: set(subject),
        grain: Grain::Files,
    };
    let form = match to {
        Some(to) => Form::Forbid {
            subject,
            to: set(to),
            forbids: if naming {
                Forbids::Naming
            } else {
                Forbids::Reaching
            },
            avoiding: avoiding.map(set),
            granted: Vec::new(),
        },
        None => Form::Acyclic {
            subject,
            avoiding: avoiding.map(set),
        },
    };
    Rule {
        id: "shop/rule".to_owned(),
        form,
        followed: Followed::up_to(Point::Loaded),
        universe: Universe::Sources,
    }
}

/// Returns a new accept of the breaches from `member` to `second`, each a
/// file's path.
fn accept(member: &str, second: &str) -> Accept {
    Accept {
        members: [member.to_owned()].into(),
        seconds: [second.to_owned()].into(),
        standing: false,
    }
}

/// Returns `accepts`, each as the base declares it too.
fn standing(accepts: &[Accept]) -> Vec<Accept> {
    let standing = |accept: &Accept| Accept {
        standing: true,
        ..accept.clone()
    };
    accepts.iter().map(standing).collect()
}

/// Returns what `rule` counts of the change from `base` to `head`, with
/// `accepts` and the cut on each graph of `cut`, the imports between two
/// files' letters, and what each accept takes on.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn counted(
    rule: Rule,
    (base, head): (&Snapshot, &Snapshot),
    (accepts, cut): (Vec<Accept>, &[&str]),
) -> (Standing, Vec<usize>) {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(base), Graph::of(head));
    let aligned = [Alignment::of(base, head)];
    let rules = [rule];
    let asides = [Aside {
        head: cut_of(&head, cut),
        bases: vec![cut_of(&base, cut)],
        accepts,
    }];
    let changes = Changes::set_aside(&head, &aligned, (&rules, &asides));
    (changes.standing(0).unwrap(), changes.taken(0))
}

/// Returns the cut on `graph` of `edges`, imports between two files'
/// letters, each that it holds.
fn cut_of<R: Role>(graph: &Graph<'_, R>, edges: &[&str]) -> Cut<R> {
    Cut::of(edges.iter().filter_map(|edge| {
        let (from, to) = edge.split_at(1);
        let file = |letter: &str| graph.file(&format!("{letter}.py"));
        Some((file(from)?, Node::File(file(to)?)))
    }))
}

/// Returns `certain` certain breaches and `possible` possible ones.
const fn split(certain: usize, possible: usize) -> Split {
    Split { certain, possible }
}

/// A possible breach that an accept takes on is accepted as possible.
///
/// Scenario: a forbid of what `a.py` loads of `c.py`; the base imports nothing, and the head imports `a` to `c` possibly; a new accept names `a.py` and `c.py`.
///
/// Expected behavior:
/// - no breach new, one possible owed and accepted, and the accept takes on one.
#[test]
fn a_possible_breach_accepted_is_counted_possible() {
    let (base, head) = (frozen(&[]), frozen(&[("ac", Certainty::Possible)]));

    let (standing, taken) = counted(
        rule("a.py", (Some("c.py"), false), None),
        (&base, &head),
        (vec![accept("a.py", "c.py")], &[]),
    );

    assert_eq!(
        (standing.new, standing.owed, standing.accepted),
        (split(0, 0), split(0, 1), split(0, 1))
    );
    assert_eq!(taken, [1]);
}

/// An accept of an acyclic rule takes on the pairs that it names, counted with the rest of the rule and its cut: a standing accept only a pair that the base owes, a new one a new pair too; with a set to avoid as without one.
///
/// Scenario: an acyclic rule of `a.py` to `e.py`, with no set to avoid and then avoiding `e.py`; the base's `a` and `b` import each other; the head's too, and its `c` and `d` import each other; accepts name `a.py` with `b.py` and `d.py` with `c.py`, standing, and then new; and the standing ones beside a cut of `c` to `d`.
///
/// Expected behavior:
/// - standing: one certain breach new, `c` with `d`, one owed and accepted, `a` with `b`; the accepts take on one and none;
/// - new: none new, two owed and accepted; each accept takes on one;
/// - with a cut of `c` to `d` on the head, the standing accepts: none new, one owed and accepted, the second accept taking on none.
#[test]
fn an_accept_of_an_acyclic_rule_takes_on_the_pairs_that_it_names_beside_its_cut() {
    let base = certain_graph(&["ab", "ba"]);
    let head = certain_graph(&["ab", "ba", "cd", "dc"]);
    for avoiding in [None, Some("e.py")] {
        let members = "a.py union b.py union c.py union d.py union e.py";
        let accepts = [accept("a.py", "b.py"), accept("d.py", "c.py")];

        let on_standing = counted(
            rule(members, (None, false), avoiding),
            (&base, &head),
            (standing(&accepts), &[]),
        );
        let new = counted(
            rule(members, (None, false), avoiding),
            (&base, &head),
            (accepts.to_vec(), &[]),
        );
        let cut = counted(
            rule(members, (None, false), avoiding),
            (&base, &head),
            (standing(&accepts), &["cd"]),
        );

        let counts = |(standing, taken): (Standing, Vec<usize>)| {
            (standing.new, standing.owed, standing.accepted, taken)
        };
        assert_eq!(
            counts(on_standing),
            (split(1, 0), split(1, 0), split(1, 0), vec![1, 0]),
            "{avoiding:?}"
        );
        assert_eq!(
            counts(new),
            (split(0, 0), split(2, 0), split(2, 0), vec![1, 1]),
            "{avoiding:?}"
        );
        assert_eq!(
            counts(cut),
            (split(0, 0), split(1, 0), split(1, 0), vec![1, 0]),
            "{avoiding:?}"
        );
    }
}

/// Returns the imports among `imports`, each between two files' letters, that are breaches of `rule` on `graph`, or steps of one.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn stepped(graph: &Snapshot, rule: &Rule, imports: &[&str]) -> Vec<String> {
    let graph: Graph<'_, Head> = Graph::of(graph);
    let file = |letter: &str| graph.file(&format!("{letter}.py")).unwrap();
    let mut asked = Imports::default();
    for import in imports {
        let (from, to) = import.split_at(1);
        asked.edges.insert((file(from), Node::File(file(to))));
    }
    let found = steps(&graph, rule, &asked);
    let letter = |file| {
        graph
            .path(file)
            .unwrap()
            .chars()
            .take(1)
            .collect::<String>()
    };
    let found = found.edges.into_iter().filter_map(|(from, to)| match to {
        Node::File(to) => Some(format!("{}{}", letter(from), letter(to))),
        Node::External(_) => None,
    });
    found.collect()
}

/// An exception's import matches where it is a breach of its rule, or a step of one, by each form: a forbid's direct name or route to its second set, and an acyclic rule's route from one member to another that reaches it back, by no step in its set to avoid.
///
/// Scenario: on `ab`, `bc` and `ad`, `a.py` is forbidden to reach `c.py`, to name it, and to reach it avoiding `b.py`; on `ab`, `ba` and `cd`, `a.py` to `d.py` are acyclic; on `ab`, `ba`, `bc`, `cd` and `db`, `a.py` to `c.py` are acyclic avoiding `d.py`; and on `ae` and `ea`, `a.py` and `b.py` are acyclic, with no set to avoid and then avoiding `d.py`.
///
/// Expected behavior:
/// - the forbid on reaching: `ab` and `bc`, the steps of `a`'s route to `c`, and not `ad`;
/// - the forbid on naming: none, since `a` names no file of `c.py`;
/// - the forbid avoiding `b.py`: none, since a route through `b` takes a step in it;
/// - the acyclic rule: `ab`, and not `cd`, which no cycle takes;
/// - the acyclic rule avoiding `d.py`: `ab`, and not `bc`, since `c` reaches `b` back through `d` alone;
/// - the last two: none, since a route from `a` back to `a` joins no two members, though `a` and `e` share a component.
#[test]
fn an_exception_s_import_matches_where_it_is_a_breach_or_a_step_of_one() {
    let reaching = certain_graph(&["ab", "bc", "ad"]);
    let tangled = certain_graph(&["ab", "ba", "cd"]);
    let avoided = certain_graph(&["ab", "ba", "bc", "cd", "db"]);
    let alone = certain_graph(&["ae", "ea"]);
    let acyclic = "a.py union b.py union c.py union d.py";

    let on_reaching = stepped(
        &reaching,
        &rule("a.py", (Some("c.py"), false), None),
        &["ab", "bc", "ad"],
    );
    let on_naming = stepped(
        &reaching,
        &rule("a.py", (Some("c.py"), true), None),
        &["ab", "bc", "ad"],
    );
    let on_avoiding = stepped(
        &reaching,
        &rule("a.py", (Some("c.py"), false), Some("b.py")),
        &["ab", "bc"],
    );
    let on_tangled = stepped(&tangled, &rule(acyclic, (None, false), None), &["ab", "cd"]);
    let on_avoided = stepped(
        &avoided,
        &rule("a.py union b.py union c.py", (None, false), Some("d.py")),
        &["ab", "bc"],
    );

    let on_alone = stepped(
        &alone,
        &rule("a.py union b.py", (None, false), Some("d.py")),
        &["ae"],
    );
    let on_one = stepped(
        &alone,
        &rule("a.py union b.py", (None, false), None),
        &["ae"],
    );

    assert_eq!(on_reaching, ["ab", "bc"]);
    assert_eq!(on_naming, Vec::<String>::new());
    assert_eq!(on_avoiding, Vec::<String>::new());
    assert_eq!(on_tangled, ["ab"]);
    assert_eq!(on_avoided, ["ab"]);
    assert_eq!(on_alone, Vec::<String>::new());
    assert_eq!(on_one, Vec::<String>::new());
}

/// Returns the imports among `edges`, the certain imports of a graph of
/// `a1.py` to `c2.py` in the units `a`, `b` and `c` of two files each and
/// `d.py` in none, that are breaches or steps of one of an acyclic rule of
/// the three units, avoiding `avoiding` where it gives a set, each by its
/// two files' names.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn unit_steps(edges: &[(&str, &str)], avoiding: Option<&str>) -> Vec<String> {
    let mut builder = Builder::default();
    for file in ["a1", "a2", "b1", "b2", "c1", "c2", "d"] {
        builder.file(&format!("{file}.py"), Kind::Source);
    }
    for (from, to) in edges {
        let (from, to) = (format!("{from}.py"), format!("{to}.py"));
        let (certain, at) = (Certainty::Certain, Loads::AtImport);
        builder.edge(&from, &to, certain, at, "import statement", None);
    }
    let snapshot = Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap();
    let bare: Graph<'_, Head> = Graph::of(&snapshot);
    let file = |name: &str| bare.file(&format!("{name}.py")).unwrap();
    let units = ["a", "b", "c"].map(|unit| {
        let files = vec![file(&format!("{unit}1")), file(&format!("{unit}2"))];
        (unit.to_owned(), files)
    });
    let forest = Forest::of(&bare, units).unwrap();
    let graph = bare.with_units(&forest);
    let mut imports = Imports::default();
    for (from, to) in edges {
        imports.edges.insert((file(from), Node::File(file(to))));
    }
    let set = |text: &str| Selector::read(text, "").unwrap();
    let rule = Rule {
        id: "shop/rule".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set: set("unit:a union unit:b union unit:c"),
                grain: Grain::Units,
            },
            avoiding: avoiding.map(set),
        },
        followed: Followed::up_to(Point::Loaded),
        universe: Universe::Sources,
    };
    let path = |file| bare.path(file).unwrap().trim_end_matches(".py").to_owned();
    let found = steps(&graph, &rule, &imports).edges.into_iter();
    let found = found.filter_map(|(from, to)| match to {
        Node::File(to) => Some(format!("{}{}", path(from), path(to))),
        Node::External(_) => None,
    });
    found.collect()
}

/// An exception's import of an acyclic rule of units matches where a route that goes on from any file of a unit that it comes to takes it, and a route passes no unit by a file of the set to avoid (1.6, 1.32 and 16.7 of `docs/spec/rules.md`).
///
/// Scenario: units `a`, `b` and `c` of `a1.py` and `a2.py`, `b1.py` and `b2.py`, and `c1.py` and `c2.py`, and `d.py` in none. On `a2b1`, `b2c1`, `c2a1` and `a1d`, each unit entered by its first file and left by its second, an acyclic rule of the three units with no set to avoid, avoiding the three second files, and avoiding `a1.py` and `b2.py`; and on `a2b1`, `b2d`, `dc1` and `c2a1`, the rule avoiding `a2.py`.
///
/// Expected behavior:
/// - with no set to avoid: `a2b1`, `b2c1` and `c2a1`, each a step of a cycle between two units that passes the third, and not `a1d`, which no cycle takes;
/// - avoiding the second files: none, since a route may start at a unit's second file but passes no unit by it, so that no unit reaches another back;
/// - avoiding `a1.py` and `b2.py`: the three again, since `b` reaches `a` back from `b2.py`, its start, by passing `c`, and ends at `a1.py`;
/// - on the route through `d.py`, avoiding `a2.py`: all four, since `a` reaches `c` from `a2.py` by passing `b` and `d.py`, which a walk back from `d.py` finds by passing `b`.
#[test]
fn an_exception_of_an_acyclic_rule_of_units_matches_by_routes_that_pass_a_unit() {
    let ring = [("a2", "b1"), ("b2", "c1"), ("c2", "a1"), ("a1", "d")];
    let through = [("a2", "b1"), ("b2", "d"), ("d", "c1"), ("c2", "a1")];

    let joined = unit_steps(&ring, None);
    let left = unit_steps(&ring, Some("a2.py union b2.py union c2.py"));
    let ends = unit_steps(&ring, Some("a1.py union b2.py"));
    let passed = unit_steps(&through, Some("a2.py"));

    assert_eq!(joined, ["a2b1", "b2c1", "c2a1"]);
    assert_eq!(left, Vec::<String>::new());
    assert_eq!(ends, ["a2b1", "b2c1", "c2a1"]);
    assert_eq!(passed, ["a2b1", "b2d", "c2a1", "dc1"]);
}
