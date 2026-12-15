// SPDX-License-Identifier: MIT OR Apache-2.0
//! A breach that two graphs of a base pay at two certainties, where the two name one member apart, counted once and as certain, whichever graph is given first (7.6, 7.11 and 7.13 of `docs/spec/rules.md`).

use graph::{
    Alignment, Base, Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Snapshot,
};
use ordy_rules::{Changes, Form, Grain, Rule, Split, Subject, Universe};

/// Returns a graph of `files`, each a source file, with `edges`, each
/// loaded at import by an import statement at its certainty.
fn frozen(
    files: &[&str],
    edges: &[(&str, &str, Certainty)],
) -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut builder = Builder::default();
    for file in files {
        builder.file(file, Kind::Source);
    }
    for (from, to, certainty) in edges {
        let statement = "import statement";
        builder.edge(from, to, *certainty, Loads::AtImport, statement, None);
    }
    Ok(Snapshot::open(builder.freeze()?.into_bytes())?)
}

/// An acyclic rule over every source file that avoids `lone.py`, so that
/// its members are counted by their rows.
fn avoiding_lone() -> Result<Rule, Box<dyn std::error::Error>> {
    Ok(Rule {
        id: "files".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set: graph::Selector::read("kind:source", "")?,
                grain: Grain::Files,
            },
            avoiding: Some(graph::Selector::read("//lone.py", "")?),
        },
        followed: Followed::up_to(Point::AtImport),
        universe: Universe::Sources,
    })
}

/// A breach that two graphs of a base pay, one as certain and one as possible, is paid once, as certain, whichever of the two is given first, though the two name a member apart.
///
/// Scenario: the head holds `p.py`, `q.py` and `lone.py` and no edge, and moves `x.py` to `p.py`. One graph of the base holds `x.py`, which the move pairs with `p.py`, and `q.py`, which load each other by certain edges: the breach of `q.py` and `x.py`, certain. The other holds `x.py`, `q.py` and `p.py` too, so that the move pairs nothing there and `x.py` keeps its path, and the same two files load each other, `x.py` by a possible edge: the same breach, possible. The rule judges every source file and avoids `lone.py`. The head is compared with the two, the possible one first, and then the certain one first.
///
/// Expected behavior:
/// - each order pays one breach, certain, and none possible.
#[test]
fn a_breach_paid_at_two_certainties_by_graphs_that_name_a_member_apart_is_paid_once_as_certain()
-> Result<(), Box<dyn std::error::Error>> {
    let head = frozen(&["p.py", "q.py", "lone.py"], &[])?;
    let certain = frozen(
        &["x.py", "q.py", "lone.py"],
        &[
            ("x.py", "q.py", Certainty::Certain),
            ("q.py", "x.py", Certainty::Certain),
        ],
    )?;
    let possible = frozen(
        &["x.py", "q.py", "p.py", "lone.py"],
        &[
            ("x.py", "q.py", Certainty::Possible),
            ("q.py", "x.py", Certainty::Certain),
        ],
    )?;
    let rules = [avoiding_lone()?];
    let head: Graph<'_, Head> = Graph::of(&head);
    let (certain, possible): (Graph<'_, Base>, Graph<'_, Base>) =
        (Graph::of(&certain), Graph::of(&possible));
    let moved = |base| Alignment::of(base, head).moved([("x.py", "p.py")]);

    let possible_first = [moved(possible), moved(certain)];
    let possible_first = Changes::of(&head, &possible_first, &rules);
    let certain_first = [moved(certain), moved(possible)];
    let certain_first = Changes::of(&head, &certain_first, &rules);

    let once = Split {
        certain: 1,
        possible: 0,
    };
    for changes in [&possible_first, &certain_first] {
        let standing = changes.standing(0).ok_or("the rule is judged")?;
        assert_eq!(standing.paid, once);
    }
    Ok(())
}
