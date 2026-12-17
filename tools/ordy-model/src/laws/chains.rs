// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of the chain that proves an answer, and of what a question reaches with how surely (3.5, 3.6 and 3.11 to 3.18 of `docs/spec/graph.md`, section 3 of `docs/spec/questions.md`).

use crate::graph::{
    Certainty, Edge, Followed, Graph, IMPORT_STATEMENT, Loads, Point, reach_avoiding,
};
use crate::selector::{Node, Nodes, Selector};
use crate::witness::{self, Way, Witness};

use super::harness::Case;
use super::held::{law, met};
use super::implementation::{Implementation, Model};
use super::random::Random;
use super::strategy::{self, Hand, Mix};

/// A question of a witness, drawn: a tree with possible edges and pairs of
/// files joined by several edges, two sets, the edges followed and a set to
/// avoid.
#[derive(Debug)]
struct Drawn {
    /// The graph.
    graph: Graph,
    /// The first set.
    from: Nodes,
    /// The second set.
    to: Nodes,
    /// The edges followed.
    followed: Followed,
    /// The set avoided: none once in two.
    avoided: Nodes,
}

impl Drawn {
    /// Returns the witness that `implementation` gives of the question, up to
    /// `point` where one is given.
    fn witness(
        &self,
        implementation: &dyn Implementation,
        point: Option<Point>,
    ) -> Option<Witness> {
        let followed = Followed {
            up_to: point.unwrap_or(self.followed.up_to),
            ..self.followed.clone()
        };
        implementation.witness(&self.graph, &self.from, &self.to, &followed, &self.avoided)
    }
}

/// Returns a question drawn: a tree of [`strategy::tree`] with possible
/// edges, grown by [`strategy::grown`] so that some pairs of files are
/// joined by edges of several manners, and by [`beside`] so that a certain
/// edge that loads late often has a possible one beside it that loads
/// earlier; each set of [`strategy::set`] of depth one, as the model names
/// it; the edges of [`strategy::followed`]; and the set avoided, none once
/// in two. Once in four, it is [`planted`] instead: a question from one
/// file to another whose chain is possible and has such a pair at a hop.
fn drawn(random: &mut Random) -> Drawn {
    let tree = strategy::tree(random, Mix::Mixed);
    let grown = strategy::grown(random, &tree);
    let graph = beside(random, &grown);
    let of = |random: &mut Random| {
        let selector: Selector = strategy::set(random, &graph, 1, Hand::Nothing);
        Model
            .set(&graph, &selector)
            .map_or_else(|_| Nodes::new(), |set| set.nodes(&graph))
    };
    let from = of(random);
    let to = of(random);
    let avoided = if random.one_in(2) {
        Nodes::new()
    } else {
        of(random)
    };
    let followed = strategy::followed(random);
    let case = Drawn {
        graph,
        from,
        to,
        followed,
        avoided,
    };
    if random.one_in(4) {
        planted(random, case)
    } else {
        case
    }
}

/// Returns `case` asked from one file `a` to another `c`, of three of its
/// graph's files `a`, `b` and `c` drawn, where the graph is made to hold
/// a possible chain from `a` to `c` through `b`: every edge from `a` made
/// possible, so that no route of certain edges leaves it (3.14); no edge
/// from `a` to `c`; a possible edge at import from `a` to `b`; and from `b`
/// to `c` a certain edge that loads later or for types only beside a
/// possible one at import, the pair whose order a hop shows by its word
/// first (3.11), each by an import statement, every mechanism followed and
/// no set avoided. A graph of fewer than three files is left as it is.
fn planted(random: &mut Random, case: Drawn) -> Drawn {
    let mut files = case.graph.files().to_vec();
    random.shuffle(&mut files);
    let (Some(a), Some(b), Some(c)) = (files.first(), files.get(1), files.get(2)) else {
        return case;
    };
    let late = if random.one_in(2) {
        Loads::Later
    } else {
        Loads::ForTypes
    };
    let mut edges: Vec<Edge> = case
        .graph
        .edges()
        .iter()
        .filter(|edge| !(edge.from == *a && edge.to == *c))
        .map(|edge| Edge {
            certainty: if edge.from == *a {
                Certainty::Possible
            } else {
                edge.certainty
            },
            ..edge.clone()
        })
        .collect();
    edges.extend([
        Edge::known(a, b, Certainty::Possible, Loads::AtImport, IMPORT_STATEMENT),
        Edge::known(b, c, Certainty::Certain, late, IMPORT_STATEMENT),
        Edge::known(b, c, Certainty::Possible, Loads::AtImport, IMPORT_STATEMENT),
    ]);
    edges.sort();
    edges.dedup();
    Drawn {
        graph: case.graph.with_edges(edges),
        from: Nodes::from([Node::File(a.clone())]),
        to: Nodes::from([Node::File(c.clone())]),
        followed: Followed::up_to(case.followed.up_to),
        avoided: Nodes::new(),
    }
}

/// Holds, on one case, 3.6, 3.11, 3.13, 3.16 and 3.17 of the graph page:
/// a witness that an implementation gives starts in the first set and ends
/// in the second; each hop starts where the one before it ended; no step
/// is avoided or an external package; and each hop shows, of the edges
/// that join its two nodes on the view of the chain's certainty, the first
/// (3.11). A case meets the premise where there is a witness, and could
/// fail where it has a hop.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_witness_is_a_route_of_its_view(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let case = drawn(random);
    let Some(found) = case.witness(implementation, None) else {
        return Ok(Case::VACUOUS);
    };
    let shown = (&case, &found);
    law(
        case.from.contains(&found.start),
        "graph 3.6, the start",
        &shown,
    )?;
    law(case.to.contains(found.end()), "graph 3.6, the end", &shown)?;
    let mut at = found.start.clone();
    for (place, hop) in found.hops.iter().enumerate() {
        law(
            Node::File(hop.from.clone()) == at,
            "graph 3.6, a walk",
            &shown,
        )?;
        if place + 1 < found.hops.len() {
            law(!case.avoided.contains(&hop.to), "graph 3.16", &shown)?;
            law(matches!(hop.to, Node::File(_)), "graph 3.17", &shown)?;
        }
        let first = witness::shown(
            &case.graph,
            found.certainty(),
            &case.followed,
            &hop.from,
            &hop.to,
        );
        law(first.as_ref() == Some(hop), "graph 3.11", &shown)?;
        at = hop.to.clone();
    }
    Ok(met(!found.hops.is_empty()))
}

/// Holds, on one case, 3.5, 3.6, 3.14 and 3.18 of the graph page: the
/// witness that an implementation gives is the chain on the certain view
/// where there is one, and else on the possible view (3.14), and its route
/// is the model's: the shortest, and of the shortest the first by its
/// nodes, a file before an external package. A case meets the premise where
/// either answer is a witness, and could fail where the model's has a hop.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_witness_is_the_first_of_the_shortest(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let case = drawn(random);
    let (found, model) = (
        case.witness(implementation, None),
        case.witness(&Model, None),
    );
    if found.is_none() && model.is_none() {
        return Ok(Case::VACUOUS);
    }
    let shown = (&case, &found, &model);
    law(
        found.as_ref().map(Witness::certainty) == model.as_ref().map(Witness::certainty),
        "graph 3.14",
        &shown,
    )?;
    law(
        found.as_ref().map(Witness::route) == model.as_ref().map(Witness::route),
        "graph 3.5 and 3.6",
        &shown,
    )?;
    Ok(met(model.is_some_and(|chain| !chain.hops.is_empty())))
}

/// Holds, on one case, 3.15 of the graph page: the witness is the same,
/// hop by hop with each hop's manner, when the graph's files, edges, units
/// and edges into packages are given in another order. A case meets the
/// premise where there is a witness, and could fail where it has a hop.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_witness_depends_on_no_order(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let case = drawn(random);
    let otherwise = Drawn {
        graph: strategy::shuffled(random, &case.graph),
        from: case.from.clone(),
        to: case.to.clone(),
        followed: case.followed.clone(),
        avoided: case.avoided.clone(),
    };
    let found = case.witness(implementation, None);
    let again = otherwise.witness(implementation, None);
    if found.is_none() && again.is_none() {
        return Ok(Case::VACUOUS);
    }
    law(
        found == again,
        "graph 3.15",
        &(&case, &otherwise.graph, &found, &again),
    )?;
    Ok(met(found.is_some_and(|chain| !chain.hops.is_empty())))
}

/// Returns `graph` with, beside each certain edge between two files that
/// loads later or for types only, once in two, a possible edge between the
/// same two files that loads at an earlier word: the pair whose order a hop
/// shows by its word first, then its certainty (3.11), and so the weakest
/// hop word of a possible chain (3.13).
fn beside(random: &mut Random, graph: &Graph) -> Graph {
    let mut edges = graph.edges().to_vec();
    for edge in graph.edges() {
        if edge.certainty == Certainty::Certain && edge.loads != Loads::AtImport && random.one_in(2)
        {
            let loads = if edge.loads == Loads::ForTypes && random.one_in(2) {
                Loads::Later
            } else {
                Loads::AtImport
            };
            edges.push(Edge {
                certainty: Certainty::Possible,
                loads,
                ..edge.clone()
            });
        }
    }
    graph.with_edges(edges)
}

/// Holds, on one case, 3.13 of the graph page: the witness asked up to
/// `mentioned` is the witness asked up to each point that includes its
/// weakest hop word, the same chain hop by hop; and is there at no point
/// that leaves that word out, so that the witness asked at such a point is
/// never the same route on the same view, which would say that the chain
/// loads later than the code may load it. A case meets the premise where
/// there is a witness of a hop or more, and could fail at each point.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_chain_is_as_weak_as_its_weakest_hop(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let case = drawn(random);
    let Some(found) = case.witness(implementation, Some(Point::Mentioned)) else {
        return Ok(Case::VACUOUS);
    };
    let Some(weakest) = found.weakest() else {
        return Ok(Case::VACUOUS);
    };
    for point in [Point::AtImport, Point::Loaded] {
        let there = case.witness(implementation, Some(point));
        let shown = (&case, point, &found, &there);
        if point.includes(weakest) {
            law(there.as_ref() == Some(&found), "graph 3.13", &shown)?;
        } else {
            let route = there
                .as_ref()
                .is_some_and(|chain| same_route(chain, &found));
            law(!route, "graph 3.13", &shown)?;
        }
    }
    Ok(met(true))
}

/// Returns whether `one` and `other` are the same route on the same view:
/// of one certainty, from one start through the same nodes, whatever edge
/// each hop shows.
fn same_route(one: &Witness, other: &Witness) -> bool {
    one.certainty() == other.certainty()
        && one.start == other.start
        && one
            .hops
            .iter()
            .map(|hop| &hop.to)
            .eq(other.hops.iter().map(|hop| &hop.to))
}

/// Holds, on one case, 3.1 and 3.2 of the questions page and 3.15 of the
/// graph page: a question's reach, and its dependents, holds every node
/// that the possible graph followed gives, avoiding the set, and no other;
/// each is certain exactly where the certain graph so followed gives it
/// too; and a node is reached exactly where there is a witness from the
/// first set to it, of the node's certainty. A case meets the premise where
/// the first set holds a node, and could fail where its reach holds a node
/// beyond it.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_question_misses_nothing_that_the_code_could_load(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let case = drawn(random);
    if case.from.is_empty() {
        return Ok(Case::VACUOUS);
    }
    let mut telling = false;
    for way in [Way::Reach, Way::Dependents] {
        let found =
            implementation.reached(&case.graph, &case.from, &case.followed, &case.avoided, way);
        let on = |certainty: Certainty| {
            let edges = witness::hops(&case.graph, certainty, &case.followed);
            match way {
                Way::Reach => reach_avoiding(&case.from, &edges, &case.avoided),
                Way::Dependents => {
                    crate::graph::dependents_avoiding(&case.from, &edges, &case.avoided)
                }
            }
        };
        let (certain, possible) = (on(Certainty::Certain), on(Certainty::Possible));
        let shown = (&case, way, &found);
        law(
            found.keys().cloned().collect::<Nodes>() == possible,
            "questions 3.1",
            &shown,
        )?;
        for (node, certainty) in &found {
            let sure = if certain.contains(node) {
                Certainty::Certain
            } else {
                Certainty::Possible
            };
            law(*certainty == sure, "questions 3.2", &shown)?;
        }
        if way == Way::Reach {
            for node in case.graph_nodes() {
                let one = Nodes::from([node.clone()]);
                let chain = implementation.witness(
                    &case.graph,
                    &case.from,
                    &one,
                    &case.followed,
                    &case.avoided,
                );
                law(
                    chain.map(|chain| chain.certainty()) == found.get(&node).copied(),
                    "graph 3.15",
                    &(&shown, &node),
                )?;
            }
        }
        telling |= possible.len() > case.from.len();
    }
    Ok(met(telling))
}

impl Drawn {
    /// Returns every file of the graph and every external package that one
    /// of its files names.
    fn graph_nodes(&self) -> Nodes {
        self.graph
            .file_set()
            .into_iter()
            .map(Node::File)
            .chain(
                self.graph
                    .externals()
                    .iter()
                    .map(|edge| Node::External(edge.package.clone())),
            )
            .collect()
    }
}
