// SPDX-License-Identifier: MIT OR Apache-2.0
//! The search of a forbid with a cut, held against what it stands in for: what its walk back and searches find, against a closure of its view without the cut; and its walk back from a second set, shared only where the views of the forbids read and follow alike (16.8 of `docs/spec/rules.md`).

use graph::{
    Builder, Certainty, Cut, Followed, Graph, Head, Kind, Loads, Node, Point, Selector, Snapshot,
};
use model::laws::Random;

use crate::judge::asked::Asked;
use crate::judge::tests::{avoiding, cuts, drawn};
use crate::judge::whole::judged;
use crate::judge::{Reading, alone, plan, reaching};
use crate::rule::{Forbids, Form, Grain, Rule, Subject, Universe};
use crate::verdict::{Found, Verdict};

/// Returns what each reading finds of `rule`, a forbid on reaching with no
/// set to avoid, with `cut`, on `graph`: by the walk back and the searches
/// of a rule with a cut, both readings asked of one graph, the lenient one
/// first, so that a walk on its view, the smaller, kept for the strict
/// reading's would be found, and by a closure of its view without the cut,
/// as a group of one; none of a rule whose sets name the member in hand.
fn two_ways(
    graph: &Graph<'_, Head>,
    (rule, cut): (&Rule, &Cut<Head>),
) -> Vec<(Found<Head>, Found<Head>)> {
    let rules = std::slice::from_ref(rule);
    let labels: Vec<&str> = rule.followed.labels().collect();
    let followed = Followed::naming(rule.followed.point(), &labels);
    let mut searching = Asked::new(graph);
    [Reading::Lenient, Reading::Strict]
        .into_iter()
        .filter_map(|reading| {
            let ask = plan::ask(&mut searching, rule, 0, reading).ok()?;
            let searched = alone::found(&mut searching, rules, reading, ask, (cut, usize::MAX));
            let mut closing = Asked::new(graph);
            let ask = plan::ask(&mut closing, rule, 0, reading).ok()?;
            let view = closing
                .view(ask.universe, reading.positive(), &followed)
                .without(cut);
            let closed = reaching::found(&closing, rules, &view, vec![ask], usize::MAX);
            let closed = closed
                .into_iter()
                .next()
                .map_or_else(Found::new, |(_, found)| found);
            Some((searched.ok()?, closed))
        })
        .collect()
}

/// A forbid with a cut finds, by its walk back and searches, what a closure of its view without the cut finds.
///
/// Scenario: over the seeds 0 to 99, a graph is drawn as [`drawn`] draws it; each forbid on reaching with no set to avoid among the rules of [`avoiding`], given the cut that [`cuts`] gives at its place where that cut is not empty, is judged on each reading by its walk back and searches, the lenient reading first on one graph, and by a closure of its view without the cut.
///
/// Expected behavior:
/// - each finds the same breaches with the same proofs both ways;
/// - 100 or more of them find a breach, so that the searches are compared.
#[test]
fn a_forbid_with_a_cut_finds_by_its_walk_back_what_a_closure_of_its_view_finds() {
    let rules = avoiding();
    let plain = |rule: &Rule| {
        matches!(
            rule.form,
            Form::Forbid {
                forbids: Forbids::Reaching,
                avoiding: None,
                ..
            }
        )
    };
    let mut broken = 0;
    for seed in 0..100 {
        let snapshot = drawn(&mut Random::new(seed));
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let cuts = cuts(&graph, rules.len());

        let both: Vec<(Found<Head>, Found<Head>)> = rules
            .iter()
            .zip(&cuts)
            .filter(|(rule, cut)| plain(rule) && !cut.is_empty())
            .flat_map(|each| two_ways(&graph, each))
            .collect();

        for (search, closure) in &both {
            assert_eq!(search, closure, "{seed}");
        }
        broken += both.iter().filter(|(search, _)| !search.is_empty()).count();
    }

    assert!(broken >= 100, "{broken}");
}

/// Returns a graph where `x.py` and `b.py` import `c.py`, `a.py` names
/// `b.py` and `y.py` names `c.py` for their types alone, by the mechanism
/// `annotation`, and `d.py` imports `c.py`.
fn followed_apart() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py", "d.py", "x.py", "y.py"] {
        builder.file(path, Kind::Source);
    }
    for (from, to) in [("a.py", "b.py"), ("y.py", "c.py")] {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::ForTypes,
            "annotation",
            None,
        );
    }
    for from in ["b.py", "d.py", "x.py"] {
        builder.edge(
            from,
            "c.py",
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the forbid `id` of the sources from the file `from` reaching
/// `c.py`, following what `followed` follows.
fn to_c((id, from): (&str, &str), followed: Followed) -> Rule {
    let read = |text: &str| Selector::read(text, "").unwrap();
    Rule {
        id: id.to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: read(from),
                grain: Grain::Files,
            },
            to: read("c.py"),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed,
        universe: Universe::Sources,
    }
}

/// Forbids with a cut that share a second set share its walk back only where their views read and follow alike.
///
/// Scenario: on the graph of [`followed_apart`], forbids to `c.py`, each with the cut of the edge from `d.py`, are judged at once and each alone, in two pairs, the first of each pair judged first since its view follows less: from `x.py` following the edges up to the import of the files, then from `a.py` following every edge; from `y.py` following the mechanism `annotation` alone, then from `a.py` following it and `import statement`.
///
/// Expected behavior:
/// - every forbid is broken: the second of each pair by the chain through `b.py`, though the first's walk back from `c.py`, on its own view, holds no `a.py`;
/// - each judgment at once is the rule's judgment alone.
#[test]
fn forbids_with_a_cut_share_a_walk_back_only_where_their_views_follow_alike() {
    let snapshot = followed_apart();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let d = graph.file("d.py").unwrap();
    let c = graph.file("c.py").unwrap();
    let judged_both = |rules: &[Rule; 2]| {
        let cuts = vec![Cut::of([(d, Node::File(c))]); rules.len()];
        let at_once = judged(&graph, rules, &cuts, usize::MAX);
        let alone: Vec<_> = rules
            .iter()
            .zip(&cuts)
            .flat_map(|(rule, cut)| {
                judged(
                    &graph,
                    std::slice::from_ref(rule),
                    std::slice::from_ref(cut),
                    usize::MAX,
                )
            })
            .collect();
        let verdicts: Vec<Verdict> = at_once
            .iter()
            .flatten()
            .map(|judgment| judgment.verdict)
            .collect();
        (verdicts, at_once == alone)
    };

    let by_point = judged_both(&[
        to_c(("imported", "x.py"), Followed::up_to(Point::AtImport)),
        to_c(("every", "a.py"), Followed::up_to(Point::Mentioned)),
    ]);
    let by_labels = judged_both(&[
        to_c(
            ("annotated", "y.py"),
            Followed::naming(Point::Mentioned, &["annotation"]),
        ),
        to_c(
            ("both", "a.py"),
            Followed::naming(Point::Mentioned, &["annotation", "import statement"]),
        ),
    ]);

    let broken = (vec![Verdict::Broken, Verdict::Broken], true);
    assert_eq!((by_point, by_labels), (broken.clone(), broken));
}
