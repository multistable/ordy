// SPDX-License-Identifier: MIT OR Apache-2.0
//! An acyclic rule on graphs whose components hold many files, judged by the engine as the reference model judges it: at the grain of files, and of units with a set to avoid (1.6, 1.32, 2.1, 3.1 and section 5 of `docs/spec/rules.md`); the imports that its exceptions match, found by the components and by the walks as the routes of its proofs take them (16.7, 16.8); and the unit graph of three units, each passed by a unit inside it (6.1).

use std::collections::BTreeSet;
use std::ops::Range;

use graph::{FileId, Head, View};
use model::Selector;
use model::graph::{Certainty, Edge, Followed, Graph, Malformed, Point, Unit};
use model::laws::{self, Case, Implementation, Mix, Model, Outcome, Random, check};
use model::rules::{Breach, Form, Grain, Proof, Rule, Subject, Universe};
use ordy_rules::{Imports, OnUnits, steps};

use crate::engine::{Engine, frozen, rule};
use crate::tangles::{Avoids, acyclic as avoiding, forest};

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

/// Returns `graph` with three to ten units, `u0` on, each file in one of
/// them but one in six, which no unit holds.
pub(crate) fn in_units(random: &mut Random, graph: &Graph) -> Result<Graph, String> {
    let mut units: Vec<Unit> = (0..3 + random.below(8))
        .map(|at| Unit {
            name: format!("u{at}"),
            files: Vec::new(),
        })
        .collect();
    let many = units.len();
    for file in graph.files() {
        if random.one_in(6) {
            continue;
        }
        if let Some(unit) = units.get_mut(random.below(many)) {
            unit.files.push(file.clone());
        }
    }
    units.retain(|unit| !unit.files.is_empty());
    Graph::new(graph.files().to_vec(), graph.edges().to_vec(), units)
        .map_err(|malformed| format!("{malformed:?}"))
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

/// Returns, of each file of `view` by its place, whether a route from a
/// file of `starts` reaches it, the way `forward` says, with no step where
/// `whole` is none, and else going on from any file of a member of `whole`
/// that it comes to.
fn reached(
    view: &View<'_, Head>,
    starts: &[FileId<Head>],
    (forward, whole): (bool, Option<&[Vec<FileId<Head>>]>),
) -> Vec<bool> {
    let place = |file: FileId<Head>| usize::try_from(file.index()).unwrap_or(usize::MAX);
    let mut seen = vec![false; view.graph().files().len()];
    let mut next: Vec<FileId<Head>> = Vec::new();
    for start in starts {
        if let Some(seen) = seen.get_mut(place(*start)) {
            *seen = true;
            next.push(*start);
        }
    }
    while let Some(file) = next.pop() {
        let mut more: Vec<FileId<Head>> = if forward {
            view.edges_from(file).map(|edge| edge.to).collect()
        } else {
            view.edges_to(file).map(|edge| edge.from).collect()
        };
        for member in whole.unwrap_or_default() {
            if member.contains(&file) {
                more.extend(member.iter().copied());
            }
        }
        for file in more {
            if seen.get(place(file)) == Some(&false) {
                if let Some(seen) = seen.get_mut(place(file)) {
                    *seen = true;
                }
                next.push(file);
            }
        }
    }
    seen
}

/// Returns the imports among `imports` that a route of a breach of an
/// acyclic rule of `members` with no set to avoid takes, as its proofs'
/// routes are made (3.1): chains between two members in turn, each
/// passed once and neither end of the route; so an import that one takes
/// lies on a chain from one member to another, a file of the first
/// reaching it by the edges alone and it reaching a file of the second so,
/// and the second reaches the first back, each member taken whole.
fn taken(
    view: &View<'_, Head>,
    members: &[Vec<FileId<Head>>],
    imports: &[(FileId<Head>, FileId<Head>)],
) -> Vec<(FileId<Head>, FileId<Head>)> {
    let place = |file: &FileId<Head>| usize::try_from(file.index()).unwrap_or(usize::MAX);
    let holding = |seen: &[bool]| -> Vec<usize> {
        let held = members.iter().enumerate();
        let held = held.filter(|(_, files)| {
            files
                .iter()
                .any(|file| seen.get(place(file)) == Some(&true))
        });
        held.map(|(at, _)| at).collect()
    };
    let back: Vec<Vec<usize>> = members
        .iter()
        .map(|files| holding(&reached(view, files, (true, Some(members)))))
        .collect();
    let taken = imports.iter().filter(|(from, to)| {
        let firsts = holding(&reached(view, &[*from], (false, None)));
        let seconds = holding(&reached(view, &[*to], (true, None)));
        seconds.iter().any(|second| {
            let reaches = back.get(*second).map_or(&[][..], Vec::as_slice);
            firsts
                .iter()
                .any(|first| first != second && reaches.contains(first))
        })
    });
    taken.copied().collect()
}

/// Returns a graph of `tangled` whose files three to ten units hold, but
/// one in six, with `zz.py` beside them, which no edge joins, and an
/// acyclic rule of every unit following what `laws::followed` draws: with
/// no set to avoid, and avoiding `zz.py`.
fn units_apart(random: &mut Random) -> Result<(Graph, Rule, Rule), String> {
    let drawn = tangled(random).map_err(|malformed| format!("{malformed:?}"))?;
    let units = in_units(random, &drawn)?;
    let mut files = units.files().to_vec();
    files.push("zz.py".to_owned());
    let drawn = Graph::new(files, units.edges().to_vec(), units.units().to_vec())
        .map_err(|malformed| format!("{malformed:?}"))?;
    let followed = laws::followed(random);
    let of = |avoiding: Option<Selector>| Rule {
        id: "apart".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set: Selector::Kind(model::graph::Kind::Source),
                grain: Grain::Units,
            },
            avoiding,
        },
        followed: followed.clone(),
        universe: Universe::Sources,
    };
    Ok((drawn, of(None), of(Some(Selector::paths(&["zz.py"])))))
}

/// Returns the imports among `imports` that the engine finds steps of a
/// breach of `rule` on `graph`.
fn found(
    graph: &graph::Graph<'_, Head>,
    rule: &ordy_rules::Rule,
    imports: &[(FileId<Head>, FileId<Head>)],
) -> Vec<(FileId<Head>, FileId<Head>)> {
    let asked = Imports {
        edges: imports
            .iter()
            .map(|(from, to)| (*from, graph::Node::File(*to)))
            .collect(),
        ..Imports::default()
    };
    let found = steps(graph, rule, &asked).edges.into_iter();
    let found = found.filter_map(|(from, to)| match to {
        graph::Node::File(to) => Some((from, to)),
        graph::Node::External(_) => None,
    });
    found.collect()
}

/// Returns the imports among `imports` whose two files share a component of
/// `view` joined at each of `members`, which holds files of two of them,
/// and of which no member holds the first file and another the second.
fn within(
    view: &View<'_, Head>,
    members: &[Vec<FileId<Head>>],
    imports: &[(FileId<Head>, FileId<Head>)],
) -> Vec<(FileId<Head>, FileId<Head>)> {
    let both = |from: FileId<Head>, to: FileId<Head>| {
        let ahead = reached(view, &[from], (true, Some(members)));
        let back = reached(view, &[from], (false, Some(members)));
        let at = usize::try_from(to.index()).unwrap_or(usize::MAX);
        ahead.get(at) == Some(&true) && back.get(at) == Some(&true)
    };
    let owners = |file: FileId<Head>| -> Vec<usize> {
        let held = members.iter().enumerate();
        let held = held.filter(|(_, files)| files.contains(&file));
        held.map(|(at, _)| at).collect()
    };
    let within = imports.iter().filter(|(from, to)| {
        let crossing = owners(*from)
            .iter()
            .any(|first| owners(*to).iter().any(|second| first != second));
        let shared = members
            .iter()
            .filter(|files| files.iter().any(|file| both(*from, *file)))
            .count();
        !crossing && both(*from, *to) && shared > 1
    });
    within.copied().collect()
}

/// Returns how the law of
/// [`the_imports_of_a_rule_of_units_found_by_its_components_are_those_that_its_walks_and_its_routes_find`]
/// holds over `seeds`.
fn found_alike(seeds: Range<u64>) -> Outcome {
    check(seeds, |random| {
        let (drawn, joined, walked) = units_apart(random)?;
        let (Some(joined), Some(walked)) = (rule(&joined), rule(&walked)) else {
            return Err("the engine judges no such rule".to_owned());
        };
        let snapshot = frozen(&drawn);
        let bare = graph::Graph::<Head>::of(&snapshot);
        let forest = forest::<Head>(&bare, &drawn, None)?;
        let graph = bare.with_units(&forest);
        let view = graph
            .view(graph::Certainty::Possible, &joined.followed)
            .sources();
        let members: Vec<Vec<FileId<Head>>> = drawn
            .units()
            .iter()
            .map(|unit| {
                unit.files
                    .iter()
                    .filter_map(|path| graph.file(path))
                    .collect()
            })
            .collect();
        let imports: Vec<(FileId<Head>, FileId<Head>)> = graph
            .files()
            .flat_map(|file| view.edges_from(file).map(|edge| (edge.from, edge.to)))
            .collect();

        let mut routes = taken(&view, &members, &imports);
        routes.sort_unstable();
        routes.dedup();
        let by_components = found(&graph, &joined, &imports);
        let by_walks = found(&graph, &walked, &imports);

        if by_components != routes || by_walks != routes {
            return Err(format!(
                "rules 16.7 and 16.8 do not hold: {joined:?} on {drawn:?}: {by_components:?} and {by_walks:?} against {routes:?}"
            ));
        }
        let within = within(&view, &members, &imports);
        Ok(Case {
            met: !within.is_empty(),
            could_fail: within.iter().any(|import| !routes.contains(import)),
        })
    })
}

/// The imports of an acyclic rule of units with no set to avoid that the engine finds steps of a breach, by the components of its view joined at each member's files and then by the walks, are those that the walks alone find, which the same rule avoiding a set of no route asks of them, and those that the routes of its proofs take: an exception matches no import that only a route coming back into one of its pair's own members, or passing another twice, takes.
///
/// Scenario: over the seeds 0 to 99, and in the test below over the next 100, a graph of `tangled` whose files three to ten units hold, but one in six, with `zz.py` beside them, which no edge joins; an acyclic rule of every unit, following what `laws::followed` draws, with no set to avoid and avoiding `zz.py`; each asked which of the imports that it follows are steps of a breach.
///
/// Expected behavior:
/// - the engine finds the same imports with no set to avoid and avoiding `zz.py`, and those are the ones that a chain from one member to another takes, the second reaching the first back;
/// - the property holds on enough cases able to fail, those with an import whose two files share a component of the joined view that holds two members, no two members holding its two files, which no route of a breach takes.
#[test]
fn the_imports_of_a_rule_of_units_found_by_its_components_are_those_that_its_walks_and_its_routes_find()
 {
    let outcome = found_alike(0..100);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// The imports of a rule of units found by its components are those that its walks and its routes find, on the next 100 seeds.
///
/// Scenario: as in [`the_imports_of_a_rule_of_units_found_by_its_components_are_those_that_its_walks_and_its_routes_find`], over the seeds 100 to 199.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn the_imports_of_a_rule_of_units_found_by_its_components_are_those_that_its_walks_and_its_routes_find_from_100()
 {
    let outcome = found_alike(100..200);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}
