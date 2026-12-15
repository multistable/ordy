// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forbids that a check judges as a rule set judged alone judges them, where one closure with a column for each node would cost more (7.15 and 7.16 of `docs/spec/rules.md`): one that avoids a set, walked back from alone, and forbids that avoid none, listed with the rest, each with breaches new and owed.

use graph::{Alignment, Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Snapshot};
use ordy_rules::{
    Changes, Forbidden, Forbids, Form, Grain, Identity, Member, Rule, Subject, Universe,
};

/// How many files `big/` holds: more than one word of columns.
const BIG: usize = 100;

/// Returns a graph of `a.py`, `c.py`, `x.py`, `skip.py` and the [`BIG`]
/// files of `big/`, with `edges` among them, each at import by an import
/// statement.
fn graph(edges: &[(&str, &str)]) -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut builder = Builder::default();
    for path in ["a.py", "c.py", "x.py", "skip.py"] {
        builder.file(path, Kind::Source);
    }
    for at in 0..BIG {
        builder.file(&format!("big/b{at:03}.py"), Kind::Source);
    }
    for (from, to) in edges {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    Ok(Snapshot::open(builder.freeze()?.into_bytes())?)
}

/// Returns the forbid `id` of `from` to `big/`, avoiding `avoiding` where
/// it is given, following the edges at import.
fn forbid(
    id: &str,
    from: &str,
    avoiding: Option<&str>,
) -> Result<Rule, Box<dyn std::error::Error>> {
    let read = |text: &str| graph::Selector::read(text, "");
    Ok(Rule {
        id: id.to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: read(from)?,
                grain: Grain::Files,
            },
            to: read("//big")?,
            forbids: Forbids::Reaching,
            avoiding: avoiding.map(read).transpose()?,
            granted: Vec::new(),
        },
        followed: Followed::up_to(Point::AtImport),
        universe: Universe::Sources,
    })
}

/// Returns the identity of the breach of `rule` by the member file
/// `member` of the file `reached`.
fn breach(rule: &str, member: &str, reached: &str) -> Identity {
    Identity::Forbid {
        rule: rule.to_owned(),
        member: Member::File(member.to_owned()),
        reached: Forbidden::File(reached.to_owned()),
    }
}

/// Returns the identities of the breaches that `changes` builds of the
/// rule at `at`: its owed ones, then its leads.
fn built(changes: &Changes<'_>, at: usize) -> (Vec<Identity>, Vec<Identity>) {
    let identities = |handles| -> Vec<Identity> {
        let built = changes.built(handles);
        built
            .into_iter()
            .map(|built| built.breach.identity)
            .collect()
    };
    (
        identities(&changes.owed(at, usize::MAX)),
        identities(changes.leads(at)),
    )
}

/// One forbid that avoids a set is judged alone, walked back from, and not on a closure of its own: each of its breaches, owed and new, is found and built.
///
/// Scenario: `a.py` loads `x.py`, which loads `big/b000.py` on the base and `big/b002.py` too on the head, and `skip.py`, which loads `big/b001.py`; one forbid of `a.py` to the 100 files of `big/` avoids `skip.py`.
///
/// Expected behavior:
/// - the forbid owes one certain breach, `a.py` reaching `big/b000.py`, and has one new, `a.py` reaching `big/b002.py`, which leads; `big/b001.py`, reached through `skip.py` alone, is no breach.
#[test]
fn one_forbid_that_avoids_a_set_is_judged_alone_with_its_breaches_new_and_owed()
-> Result<(), Box<dyn std::error::Error>> {
    let base_edges = [
        ("a.py", "x.py"),
        ("x.py", "big/b000.py"),
        ("a.py", "skip.py"),
        ("skip.py", "big/b001.py"),
    ];
    let head_edges = [base_edges.as_slice(), &[("x.py", "big/b002.py")]].concat();
    let (base, head) = (graph(&base_edges)?, graph(&head_edges)?);
    let on_head: Graph<'_, Head> = Graph::of(&head);
    let aligned = [Alignment::of(Graph::of(&base), on_head)];
    let rules = [forbid("alone", "//a.py", Some("//skip.py"))?];

    let changes = Changes::of(&on_head, &aligned, &rules);

    let standing = changes.standing(0).ok_or("the rule is judged")?;
    assert_eq!(
        (
            standing.owed.certain,
            standing.new.certain,
            standing.paid.total()
        ),
        (1, 1, 0)
    );
    let (owed, leads) = built(&changes, 0);
    assert_eq!(owed, [breach("alone", "a.py", "big/b000.py")]);
    assert_eq!(leads, [breach("alone", "a.py", "big/b002.py")]);
    Ok(())
}

/// Forbids that avoid no set, whose second set holds more nodes than a column for each distinct second set would, are judged with the rest of a rule set, and not on a closure of a column for each node: each of their breaches, owed and new, is found and built.
///
/// Scenario: `a.py` loads `big/b000.py` on the base and on the head, and `c.py` loads `big/b003.py` on the head alone; two forbids, of `a.py` and of `c.py`, to the 100 files of `big/`, one second set of two words of nodes and one word of sets.
///
/// Expected behavior:
/// - the forbid of `a.py` owes one certain breach, `a.py` reaching `big/b000.py`, and has none new;
/// - the forbid of `c.py` has one new, `c.py` reaching `big/b003.py`, which leads, and owes none.
#[test]
fn forbids_that_avoid_no_set_are_judged_with_the_rest_with_their_breaches_new_and_owed()
-> Result<(), Box<dyn std::error::Error>> {
    let base_edges = [("a.py", "big/b000.py")];
    let head_edges = [("a.py", "big/b000.py"), ("c.py", "big/b003.py")];
    let (base, head) = (graph(&base_edges)?, graph(&head_edges)?);
    let on_head: Graph<'_, Head> = Graph::of(&head);
    let aligned = [Alignment::of(Graph::of(&base), on_head)];
    let rules = [
        forbid("of-a", "//a.py", None)?,
        forbid("of-c", "//c.py", None)?,
    ];

    let changes = Changes::of(&on_head, &aligned, &rules);

    let [of_a, of_c] = [0, 1].map(|at| changes.standing(at));
    let (of_a, of_c) = (of_a.ok_or("judged")?, of_c.ok_or("judged")?);
    assert_eq!((of_a.owed.certain, of_a.new.total()), (1, 0));
    assert_eq!((of_c.new.certain, of_c.owed.total()), (1, 0));
    assert_eq!(
        built(&changes, 0).0,
        [breach("of-a", "a.py", "big/b000.py")]
    );
    assert_eq!(
        built(&changes, 1).1,
        [breach("of-c", "c.py", "big/b003.py")]
    );
    Ok(())
}
