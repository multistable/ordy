// SPDX-License-Identifier: MIT OR Apache-2.0
//! Selectors are an algebra (sections 2 and 3 of `docs/spec/selector.md`).

use crate::graph::{Files, Graph};
use crate::selector::Selector;

use super::super::harness::Case;
use super::super::held::{law, met, refused};
use super::super::implementation::Implementation;
use super::super::random::Random;
use super::super::strategy::{self, Hand, Mix};

/// Holds, on one case, sections 2 and 3 of the selector page: on a graph of
/// [`strategy::graph`] whose edges are all certain, with no edge into an
/// external package, since a set that an implementation selects is given
/// back as its files alone and could not be given as paths whole, with two selectors of
/// [`strategy::selector`], the implementation's sets keep the law of each
/// operator: union, intersection and difference (2.1 to 2.3), the order of
/// the parts of a union and of an intersection (2.4), reach and dependents
/// holding their argument (3.2), closed (3.3), growing with the set and
/// with the graph (3.4: on the larger graph of [`strategy::larger`], the
/// first selector's set given as its paths), the union of their parts
/// (3.5), and a mirror pair (3.6); and imports and importers growing with
/// the graph and the union of their parts (3.13), and a mirror pair (3.14).
/// Every case meets the law's premise, and could fail where the reach of
/// the first set is more than the set.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn selectors_are_an_algebra(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::AllCertain).leading_out(Vec::new());
    let larger = strategy::larger(random, &graph);
    let first = strategy::selector(random, &graph, 2, Hand::Nothing);
    let second = strategy::selector(random, &graph, 2, Hand::Nothing);
    let case = (&graph, &first, &second);
    let on = |graph: &Graph, selector: &Selector| {
        implementation
            .select(graph, selector)
            .map_err(|_| refused(selector))
    };
    let set = |selector: &Selector| on(&graph, selector);
    let (a, b) = (set(&first)?, set(&second)?);
    let both = |make: fn(Selector, Selector) -> Selector, one: &Selector, other: &Selector| {
        set(&make(one.clone(), other.clone()))
    };
    let union: Files = a.union(&b).cloned().collect();
    let intersection: Files = a.intersection(&b).cloned().collect();
    law(
        both(Selector::union, &first, &second)? == union,
        "selector 2.1",
        &case,
    )?;
    law(
        both(Selector::intersection, &first, &second)? == intersection,
        "selector 2.2",
        &case,
    )?;
    law(
        both(Selector::difference, &first, &second)? == a.difference(&b).cloned().collect(),
        "selector 2.3",
        &case,
    )?;
    law(
        both(Selector::union, &second, &first)? == union,
        "selector 2.4, union",
        &case,
    )?;
    law(
        both(Selector::intersection, &second, &first)? == intersection,
        "selector 2.4, intersection",
        &case,
    )?;
    for (name, operator) in [
        ("reach", Selector::reach as fn(Selector) -> Selector),
        ("dependents", Selector::dependents),
    ] {
        let of = |selector: &Selector| set(&operator(selector.clone()));
        let (of_a, of_b) = (of(&first)?, of(&second)?);
        law(a.is_subset(&of_a), &format!("selector 3.2, {name}"), &case)?;
        law(
            of(&operator(first.clone()))? == of_a,
            &format!("selector 3.3, {name}"),
            &case,
        )?;
        let fixed = Selector::Paths(a.iter().cloned().collect());
        law(
            on(&larger, &operator(fixed))?.is_superset(&of_a),
            &format!("selector 3.4, {name} on a larger graph"),
            &case,
        )?;
        let of_union = of(&Selector::union(first.clone(), second.clone()))?;
        law(
            of_union.is_superset(&of_a),
            &format!("selector 3.4, {name} of a larger set"),
            &case,
        )?;
        law(
            of_union == of_a.union(&of_b).cloned().collect(),
            &format!("selector 3.5, {name}"),
            &case,
        )?;
    }
    mirror_pairs(implementation, (&graph, &larger), (&first, &second)).map(met)
}

/// Holds 3.6, 3.13 and 3.14 of the selector page on the case of
/// [`selectors_are_an_algebra`]: reach and dependents are a mirror pair
/// (3.6); imports and importers grow with the graph, the larger graph given
/// the first selector's set as its paths, and are the union of their parts
/// (3.13); and the two are a mirror pair (3.14). Returns whether the reach
/// of the first set is more than the set, where the case could fail.
fn mirror_pairs(
    implementation: &dyn Implementation,
    (graph, larger): (&Graph, &Graph),
    (first, second): (&Selector, &Selector),
) -> Result<bool, String> {
    let case = (graph, first, second);
    let on = |graph: &Graph, selector: &Selector| {
        implementation
            .select(graph, selector)
            .map_err(|_| refused(selector))
    };
    let set = |selector: &Selector| on(graph, selector);
    let (a, b) = (set(first)?, set(second)?);
    let reach_a = set(&Selector::reach(first.clone()))?;
    let dependents_b = set(&Selector::dependents(second.clone()))?;
    law(
        reach_a.is_disjoint(&b) == a.is_disjoint(&dependents_b),
        "selector 3.6",
        &case,
    )?;
    for (name, operator) in [
        ("imports", Selector::imports as fn(Selector) -> Selector),
        ("importers", Selector::importers),
    ] {
        let of = |selector: &Selector| set(&operator(selector.clone()));
        let (of_a, of_b) = (of(first)?, of(second)?);
        let fixed = Selector::Paths(a.iter().cloned().collect());
        law(
            on(larger, &operator(fixed))?.is_superset(&of_a),
            &format!("selector 3.13, {name} on a larger graph"),
            &case,
        )?;
        law(
            of(&Selector::union(first.clone(), second.clone()))?
                == of_a.union(&of_b).cloned().collect(),
            &format!("selector 3.13, {name}"),
            &case,
        )?;
    }
    let imports_a = set(&Selector::imports(first.clone()))?;
    let importers_b = set(&Selector::importers(second.clone()))?;
    law(
        imports_a.is_disjoint(&b) == a.is_disjoint(&importers_b),
        "selector 3.14",
        &case,
    )?;
    Ok(reach_a != a)
}
