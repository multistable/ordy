// SPDX-License-Identifier: MIT OR Apache-2.0
//! A set of files, packages and units, and a set to avoid (1.5, 2.1 to 2.6, 3.2 to 3.6, 3.13, 3.14, 3.17 to 3.25 and section 7 of `docs/spec/selector.md`).

use std::collections::BTreeSet;

use crate::graph::{Edges, Graph};
use crate::selector::{Node, Nodes, Own, Selector, Set};

use super::super::harness::Case;
use super::super::held::{law, met, refused};
use super::super::implementation::Implementation;
use super::super::order::shuffled_selector;
use super::super::random::Random;
use super::super::strategy::{self, Hand, Mix};

/// An operator over sets of files.
type Operator = fn(Selector) -> Selector;

/// Returns what `selector` names on `graph`, by `implementation`.
fn set(
    implementation: &dyn Implementation,
    graph: &Graph,
    selector: &Selector,
) -> Result<Set, String> {
    implementation
        .set(graph, selector)
        .map_err(|_| refused(selector))
}

/// Returns a selector of the files of `nodes`, each alone though its path
/// begins another's, and of its packages, with those under them: the same
/// files whatever the edges of a graph are.
fn fixed(nodes: &Nodes) -> Selector {
    nodes
        .iter()
        .map(|node| match node {
            Node::File(path) => Selector::difference(
                Selector::paths(&[path]),
                Selector::Paths(vec![format!("{path}/*")]),
            ),
            Node::External(name) => Selector::external(name),
            Node::Missing(name) => Selector::missing(Some(name)),
        })
        .fold(Selector::Paths(Vec::new()), Selector::union)
}

/// Holds, on one case, the algebra of sets that hold external packages: on a
/// tree of [`strategy::tree`] whose edges are all certain, with two selectors
/// of [`strategy::set`], the operators of section 2 of the selector page
/// (2.1 to 2.4), and reach and dependents (3.2, 3.3, 3.5, 3.6, and 3.4 on a
/// graph of [`strategy::grown`]), imports and importers (3.13, 3.14), and
/// what a reach holds of packages (3.18). Every case meets the premise, and
/// could fail where the reach of the first set holds a package that the set
/// does not.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn sets_that_hold_packages_are_an_algebra(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::tree(random, Mix::AllCertain);
    let grown = strategy::grown(random, &graph);
    let first = strategy::set(random, &graph, 2, Hand::Nothing);
    let second = strategy::set(random, &graph, 2, Hand::Nothing);
    let case = (&graph, &first, &second);
    let on = |graph: &Graph, selector: &Selector| {
        Ok::<_, String>(set(implementation, graph, selector)?.nodes(graph))
    };
    let of = |selector: &Selector| on(&graph, selector);
    let (a, b) = (of(&first)?, of(&second)?);
    let both = |join: fn(Selector, Selector) -> Selector| join(first.clone(), second.clone());
    let union: Nodes = a.union(&b).cloned().collect();
    let shared: Nodes = a.intersection(&b).cloned().collect();
    let less: Nodes = a.difference(&b).cloned().collect();
    law(of(&both(Selector::union))? == union, "selector 2.1", &case)?;
    law(
        of(&both(Selector::intersection))? == shared,
        "selector 2.2",
        &case,
    )?;
    law(
        of(&both(Selector::difference))? == less,
        "selector 2.3",
        &case,
    )?;
    let operators: [(&str, Operator); 4] = [
        ("reach", Selector::reach),
        ("dependents", Selector::dependents),
        ("imports", Selector::imports),
        ("importers", Selector::importers),
    ];
    let mut reached = Vec::new();
    for (name, operator) in operators {
        let of_a = of(&operator(first.clone()))?;
        let of_b = of(&operator(second.clone()))?;
        let parts: Nodes = of_a.union(&of_b).cloned().collect();
        law(
            of(&operator(both(Selector::union)))? == parts,
            &format!("selector 3.5 and 3.13, {name}"),
            &case,
        )?;
        law(
            on(&grown, &operator(fixed(&a)))?.is_superset(&of_a),
            &format!("selector 3.4 and 3.13, {name}"),
            &(&case, &grown),
        )?;
        if name == "reach" || name == "dependents" {
            law(a.is_subset(&of_a), &format!("selector 3.2, {name}"), &case)?;
            law(
                of(&operator(operator(first.clone())))? == of_a,
                &format!("selector 3.3, {name}"),
                &case,
            )?;
        }
        reached.push((of_a, of_b));
    }
    if let [reach, dependents, imports, importers] = reached.as_slice() {
        for (name, forwards, backwards) in [
            ("selector 3.6", reach, dependents),
            ("selector 3.14", imports, importers),
        ] {
            law(
                forwards.0.is_disjoint(&b) == a.is_disjoint(&backwards.1),
                name,
                &case,
            )?;
        }
        let outside = packages(&graph, &reach.0);
        law(
            outside.is_subset(&reach.0)
                && reach.0.iter().all(|node| {
                    matches!(node, Node::File(_)) || outside.contains(node) || a.contains(node)
                }),
            "selector 3.18",
            &case,
        )?;
        return Ok(met(outside.iter().any(|package| !a.contains(package))));
    }
    Ok(Case::VACUOUS)
}

/// Returns the packages into which a file of `nodes` has an edge.
fn packages(graph: &Graph, nodes: &Nodes) -> Nodes {
    graph
        .externals()
        .iter()
        .filter(|edge| nodes.contains(&Node::File(edge.file.clone())))
        .map(|edge| Node::External(edge.package.clone()))
        .collect()
}

/// Holds, on one case, 3.21 to 3.25 of the selector page: on a tree of
/// [`strategy::tree`] whose edges are all certain, with two selectors of
/// [`strategy::set`] and a third and a fourth as the sets to avoid, the reach
/// and the dependents of a set, avoiding the third, hold the set, every node
/// one edge from it and every node one edge from a node that they hold and
/// the third does not (3.21, 3.22), and hold nothing else; avoiding nothing,
/// are those that are given no set to avoid (3.23); are the union of their
/// parts, grow with the graph, the sets given as their paths, and are a
/// mirror pair (3.24); and, avoiding the third and the fourth, are held by
/// those that avoid the third (3.25). Every case meets the premise, and could
/// fail where avoiding the third leaves out a node.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_route_passes_nothing_of_the_set_that_it_avoids(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::tree(random, Mix::AllCertain);
    let grown = strategy::grown(random, &graph);
    let [first, second, avoided, more] =
        [1, 1, 1, 1].map(|depth| strategy::set(random, &graph, depth, Hand::Nothing));
    let case = (&graph, &first, &second, &avoided, &more);
    let on = |graph: &Graph, selector: &Selector| {
        Ok::<_, String>(set(implementation, graph, selector)?.nodes(graph))
    };
    let of = |selector: &Selector| on(&graph, selector);
    let (a, b, past) = (of(&first)?, of(&second)?, of(&avoided)?);
    let mut left_out = false;
    let mut ends = Vec::new();
    for way in [Way::Forwards, Way::Backwards] {
        let avoiding =
            |set: &Selector, avoided: &Selector| way.of(set, Own::avoiding(avoided.clone()));
        let of_a = of(&avoiding(&first, &avoided))?;
        let of_b = of(&avoiding(&second, &avoided))?;
        let passed: Nodes = of_a
            .iter()
            .filter(|node| a.contains(*node) || !past.contains(*node))
            .cloned()
            .collect();
        let next = way.next(&graph, &passed);
        law(
            a.union(&next).cloned().collect::<Nodes>() == of_a,
            "selector 3.21 and 3.22",
            &(way, &case),
        )?;
        let plain = of(&way.of(&first, Own::default()))?;
        law(
            of(&avoiding(&first, &Selector::paths(&["absent.py"])))? == plain,
            "selector 3.23",
            &(way, &case),
        )?;
        law(
            of(&avoiding(
                &Selector::union(first.clone(), second.clone()),
                &avoided,
            ))? == of_a.union(&of_b).cloned().collect(),
            "selector 3.24, the union of the parts",
            &(way, &case),
        )?;
        law(
            on(&grown, &avoiding(&fixed(&a), &fixed(&past)))?.is_superset(&of_a),
            "selector 3.24, on a larger graph",
            &(way, &case, &grown),
        )?;
        law(
            of(&avoiding(
                &first,
                &Selector::union(avoided.clone(), more.clone()),
            ))?
            .is_subset(&of_a),
            "selector 3.25",
            &(way, &case),
        )?;
        left_out |= of_a != plain;
        ends.push((of_a, of_b));
    }
    if let [reach, dependents] = ends.as_slice() {
        law(
            reach.0.is_disjoint(&b) == a.is_disjoint(&dependents.1),
            "selector 3.24, the mirror pair",
            &case,
        )?;
    }
    Ok(met(left_out))
}

/// Which way the edges of a route are followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// As reach follows them.
    Forwards,
    /// As dependents does.
    Backwards,
}

impl Way {
    /// Returns the operator of the way, of `set`, given `own`.
    fn of(self, set: &Selector, own: Own) -> Selector {
        let set = Box::new(set.clone());
        match self {
            Self::Forwards => Selector::Reach(set, own),
            Self::Backwards => Selector::Dependents(set, own),
        }
    }

    /// Returns the nodes one edge from a node of `nodes`, the way's way.
    fn next(self, graph: &Graph, nodes: &Nodes) -> Nodes {
        let files: Edges = graph
            .edges()
            .iter()
            .map(|edge| (edge.from.clone(), edge.to.clone()))
            .collect();
        let hops: BTreeSet<(Node, Node)> = files
            .into_iter()
            .map(|(from, to)| (Node::File(from), Node::File(to)))
            .chain(graph.externals().iter().map(|edge| {
                (
                    Node::File(edge.file.clone()),
                    Node::External(edge.package.clone()),
                )
            }))
            .collect();
        hops.into_iter()
            .map(|(from, to)| match self {
                Self::Forwards => (from, to),
                Self::Backwards => (to, from),
            })
            .filter(|(leaves, _)| nodes.contains(leaves))
            .map(|(_, enters)| enters)
            .collect()
    }
}

/// Holds, on one case, 2.5, 2.6 and section 7 of the selector page: on a tree
/// of [`strategy::tree`], with two selectors of [`strategy::set`], the units
/// of the first are those of the graph that hold a file of it (7.1), or the
/// set itself where it is one of units (7.2), and its files the files of it
/// alone (7.3, 7.4); each is the union of its parts (7.6); the units of the
/// files of a set of units are those of the set with a file, and the files of
/// the units of a set hold each file of it that is in a unit (7.8); and the
/// three operators join two sets of units as sets of units (2.5), whose files
/// are what they make of the files of the two (2.6). Every case meets the
/// premise, and could fail where the first set has a file in a unit.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn units_and_files_go_there_and_back(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::tree(random, Mix::AllCertain);
    let [first, second] = [2, 2].map(|depth| strategy::set(random, &graph, depth, Hand::Nothing));
    let case = (&graph, &first, &second);
    let of = |selector: &Selector| set(implementation, &graph, selector);
    let a = of(&first)?;
    let files = a.files(&graph);
    let holding: BTreeSet<String> = graph
        .units()
        .iter()
        .filter(|unit| unit.files.iter().any(|file| files.contains(file)))
        .map(|unit| unit.name.clone())
        .collect();
    let units = of(&Selector::units_of(first.clone()))?;
    match &a {
        Set::Files(_) => law(units == Set::Units(holding.clone()), "selector 7.1", &case)?,
        Set::Units(_) => law(units == a, "selector 7.2", &case)?,
    }
    law(
        of(&Selector::files_of(first.clone()))? == Set::of(&files),
        "selector 7.3 and 7.4",
        &case,
    )?;
    let joins: [fn(Selector, Selector) -> Selector; 3] = [
        Selector::union,
        Selector::intersection,
        Selector::difference,
    ];
    let union = || Selector::union(first.clone(), second.clone());
    for operator in [Selector::units_of, Selector::files_of] {
        law(
            of(&operator(union()))?.nodes(&graph)
                == of(&Selector::union(
                    operator(first.clone()),
                    operator(second.clone()),
                ))?
                .nodes(&graph),
            "selector 7.6",
            &case,
        )?;
    }
    let every = Selector::units_of(first.clone());
    law(
        of(&Selector::units_of(Selector::files_of(every.clone())))? == Set::Units(holding.clone()),
        "selector 7.8, the units of the files",
        &case,
    )?;
    let whole = of(&Selector::files_of(every))?.files(&graph);
    law(
        files.iter().all(|file| {
            whole.contains(file) || !graph.units().iter().any(|unit| unit.files.contains(file))
        }),
        "selector 7.8, the files of the units",
        &case,
    )?;
    for join in joins {
        let [one, other] = [&first, &second].map(|part| Selector::units_of(part.clone()));
        let joined = of(&join(one.clone(), other.clone()))?;
        law(matches!(joined, Set::Units(_)), "selector 2.5", &case)?;
        let beside = of(&join(Selector::files_of(one), other))?;
        law(
            matches!(beside, Set::Files(_)) && beside.files(&graph) == joined.files(&graph),
            "selector 2.6",
            &case,
        )?;
    }
    Ok(met(!holding.is_empty()))
}

/// Holds, on one case, 1.5 of the selector page of every atom and operator:
/// on a tree of [`strategy::tree`] with certain and possible edges, a
/// selector of [`strategy::set`] names one set whatever order the graph's
/// files, edges, units and external packages and its own paths are given in.
/// Every case meets the premise, and could fail where the set holds two
/// nodes or more.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_set_depends_on_no_order(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::tree(random, Mix::Mixed);
    let selector = strategy::set(random, &graph, 2, Hand::Nothing);
    let other = strategy::shuffled(random, &graph);
    let respelled = shuffled_selector(random, &selector);
    let case = (&graph, &selector, &other, &respelled);
    let named = set(implementation, &graph, &selector)?;
    law(
        set(implementation, &other, &respelled)? == named,
        "selector 1.5",
        &case,
    )?;
    Ok(met(named.nodes(&graph).len() > 1))
}
