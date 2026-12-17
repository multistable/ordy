// SPDX-License-Identifier: MIT OR Apache-2.0
//! An acyclic rule on graphs whose components hold many files, judged by the engine as the reference model judges it: at the grain of files, and of units with a set to avoid (1.6, 1.32, 2.1, 3.1 and section 5 of `docs/spec/rules.md`); and the unit graph of three units, each passed by a unit inside it (6.1).

use std::collections::BTreeSet;

use graph::Head;
use model::Selector;
use model::graph::{Certainty, Edge, Followed, Graph, Malformed, Point, Unit};
use model::laws::{self, Case, Implementation, Mix, Model, Outcome, Random, check};
use model::rules::{Breach, Form, Grain, Proof, Rule, Subject, Universe};
use ordy_rules::OnUnits;

use crate::engine::{Engine, frozen, rule};
use crate::tangles::{Avoids, acyclic as avoiding, forest, in_units};

/// Returns a graph of twelve to thirty files, `p00.py` on, whose edges make
/// large components: a ring through a third of the files or more, a second
/// ring once in two, and an edge between two distinct files once in as
/// many times as there are files, each drawn as `laws::edge` draws one, so
/// that a rule that follows some edges alone sees a ring broken or split.
pub(crate) fn tangled(random: &mut Random) -> Result<Graph, Malformed> {
    let files: Vec<String> = (0..12 + random.below(19))
        .map(|at| format!("p{at:02}.py"))
        .collect();
    let mut pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
    for _ in 0..=usize::from(random.one_in(2)) {
        let mut order: Vec<usize> = (0..files.len()).collect();
        random.shuffle(&mut order);
        order.truncate(files.len() / 3 + random.below(files.len() * 2 / 3));
        for (at, from) in order.iter().enumerate() {
            if let Some(to) = order.get(at + 1).or_else(|| order.first())
                && from != to
            {
                pairs.insert((*from, *to));
            }
        }
    }
    for from in 0..files.len() {
        for to in 0..files.len() {
            if from != to && random.one_in(files.len()) {
                pairs.insert((from, to));
            }
        }
    }
    let edges = pairs
        .into_iter()
        .filter_map(|(from, to)| Some((files.get(from)?, files.get(to)?)))
        .map(|(from, to)| laws::edge(random, from, to, Mix::Mixed))
        .collect();
    Graph::new(files, edges, Vec::new())
}

/// Returns an acyclic rule at the grain of files over `graph`: of every
/// source file once in three, and otherwise of each file once in two,
/// following what `laws::followed` draws, in the source files.
pub(crate) fn acyclic(random: &mut Random, graph: &Graph) -> Rule {
    let set = if random.one_in(3) {
        Selector::Kind(model::graph::Kind::Source)
    } else {
        let paths: Vec<&str> = graph
            .files()
            .iter()
            .filter(|_| random.one_in(2))
            .map(String::as_str)
            .collect();
        Selector::paths(&paths)
    };
    Rule {
        id: "acyclic".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set,
                grain: Grain::Files,
            },
            avoiding: None,
        },
        followed: laws::followed(random),
        universe: Universe::Sources,
    }
}

/// The engine lists each pair of members in one large component as the model does, each with the model's certainty and cycle, and gives the model's verdict.
///
/// Scenario: over the seeds 0 to 199, a graph of `tangled`, of twelve to thirty files with one or two rings and many more edges of each certainty, hop word and mechanism, and an acyclic rule at the grain of files over some of its files or all, following what `laws::followed` draws, are judged by the engine and by the model.
///
/// Expected behavior:
/// - each judgment is the model's: the same breaches, each with its certainty and its chain there and back, and the same verdict;
/// - the property holds on enough cases able to fail, those with three breaches or more.
#[test]
fn the_engine_lists_the_pairs_of_a_large_component_as_the_model_does() {
    let outcome = check(0..200, |random| {
        let graph = tangled(random).map_err(|malformed| format!("{malformed:?}"))?;
        let rule = acyclic(random, &graph);
        let judged = Engine
            .judge(&graph, &rule)
            .map_err(|_| "refused".to_owned())?;
        let model = Model
            .judge(&graph, &rule)
            .map_err(|_| "refused".to_owned())?;
        if judged != model {
            return Err(format!(
                "rules 1.6, 2.1 and 3.1 do not hold: {rule:?} on {graph:?}: {judged:?} against {model:?}"
            ));
        }
        Ok(Case {
            met: !model.breaches.is_empty(),
            could_fail: model.breaches.len() > 2,
        })
    });

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// The engine lists each pair of an acyclic rule that avoids a set as the model does where its members are units, whose routes may pass other members and start at a file of the set.
///
/// Scenario: over the seeds 0 to 199, a graph of `tangled` whose files three to ten units hold, but one in six, and an acyclic rule that `tangles::acyclic` draws, avoiding a few files, their reach or their dependents, are judged by the engine and by the model.
///
/// Expected behavior:
/// - each judgment is the model's: the same breaches, each with its certainty and its routes there and back, and the same verdict;
/// - the property holds on enough cases able to fail, those where a route passes a member.
#[test]
fn the_engine_lists_the_pairs_of_units_that_avoid_a_set_as_the_model_does() {
    let outcome = check(0..200, |random| {
        let drawn = tangled(random).map_err(|malformed| format!("{malformed:?}"))?;
        let graph = in_units(random, &drawn)?;
        let rule = avoiding(random, &graph, Avoids::Always);
        let judged = Engine
            .judge(&graph, &rule)
            .map_err(|_| "refused".to_owned())?;
        let model = Model
            .judge(&graph, &rule)
            .map_err(|_| "refused".to_owned())?;
        if judged != model {
            return Err(format!(
                "rules 1.6 and 1.32 do not hold: {rule:?} on {graph:?}: {judged:?} against {model:?}"
            ));
        }
        let passes = |breach: &Breach| match &breach.proof {
            Proof::Cycle { there, back } => !there.passed.is_empty() || !back.passed.is_empty(),
            Proof::Chain(_) | Proof::Over { .. } | Proof::Under { .. } => false,
        };
        Ok(Case {
            met: !model.breaches.is_empty(),
            could_fail: model.breaches.iter().any(passes),
        })
    });

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// The unit graph does not show kept an acyclic rule of three units whose one cycle passes each: a unit is entered by the file of the unit inside it and left by its other file, which the unit graph holds as two nodes.
///
/// Scenario: units `a`, `b` and `c` of two files each, `a/in`, `b/in` and `c/in` inside them holding their first files, and the certain edges `a2.py` to `b1.py`, `b2.py` to `c1.py` and `c2.py` to `a1.py`; an acyclic rule of the three units is asked of the unit graph, and judged.
///
/// Expected behavior:
/// - the unit graph does not show the rule kept;
/// - the judgment lists the three pairs, each with a route that passes the third unit.
#[test]
fn the_unit_graph_does_not_show_kept_a_cycle_that_passes_each_unit_by_the_unit_inside_it() {
    let files: Vec<String> = ["a1", "a2", "b1", "b2", "c1", "c2"]
        .map(|name| format!("{name}.py"))
        .to_vec();
    let edges = [("a2.py", "b1.py"), ("b2.py", "c1.py"), ("c2.py", "a1.py")]
        .map(|(from, to)| Edge::new(from, to, Certainty::Certain))
        .to_vec();
    let units = ["a", "b", "c"]
        .map(|name| Unit {
            name: name.to_owned(),
            files: vec![format!("{name}1.py"), format!("{name}2.py")],
        })
        .to_vec();
    let drawn = Graph::new(files, edges, units).expect("the graph is well formed");
    let snapshot = frozen(&drawn);
    let nested = forest::<Head>(&graph::Graph::of(&snapshot), &drawn, Some("in"))
        .expect("each inner unit is inside its unit");
    let graph = graph::Graph::of(&snapshot).with_units(&nested);
    let unit = |name: &str| Box::new(Selector::unit(name));
    let three = Selector::Union(unit("a"), Box::new(Selector::Union(unit("b"), unit("c"))));
    let asked = rule(&Rule {
        id: "three".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set: three,
                grain: Grain::Units,
            },
            avoiding: None,
        },
        followed: Followed::up_to(Point::AtImport),
        universe: Universe::Sources,
    })
    .expect("the engine judges the rule");

    let shown = ordy_rules::on_units(&graph, &asked);
    let judged = ordy_rules::judge(&graph, &asked).expect("the rule is bound");

    assert_eq!(shown, Ok(OnUnits::NotShown));
    let passed: Vec<usize> = judged
        .breaches
        .iter()
        .map(|breach| match &breach.proof {
            ordy_rules::Proof::Cycle { there, back } => there.passed.len() + back.passed.len(),
            ordy_rules::Proof::Chain(_) | ordy_rules::Proof::Hop(_) => 0,
        })
        .collect();
    assert_eq!(passed, [1, 1, 1]);
}
