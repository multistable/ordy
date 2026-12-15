// SPDX-License-Identifier: MIT OR Apache-2.0
//! No answer depends on order, and a chain is the one route that the page names, with the strategy that gives a rule in another order (8.1 of `docs/spec/rules.md`; 3.5 to 3.7 of `docs/spec/graph.md`).

use crate::graph::{Edges, File, Graph};
use crate::rules::{
    Breach, Forbids, Form, Grant, Identity, Member, Moves, Plain, Proof, Rule, Subject, Universe,
};
use crate::selector::{Node, Own, Selector};

use super::harness::Case;
use super::held::{law, met, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, 8.1 of the rules page, and 3.5 to 3.7 of the graph page: a rule of [`strategy::rule`] on a graph of
/// [`strategy::graph`] with certain and possible edges gives the same
/// judgment, sign and showing on the unit graph, and has the same of its
/// declaration matching nothing, as the same rule and graph
/// given in another order by [`shuffled_rule`] and
/// [`strategy::shuffled`], and, once in two, the same comparison with a
/// head changed from the graph, by `compared_alike` (rules 8.1); and the
/// chain of each breach of a
/// forbid whose member is a file is the shortest route from the member to
/// the file reached, of the graph of the rule's universe that its certainty
/// reads, on the edges that the forbid follows or, with `direct = true`,
/// that its files name, and of the shortest
/// the first, as a search of every route finds (graph 3.5, 3.6). A case
/// meets the law's premise where the rule has a breach, and could fail
/// where a breach's proof is a route of at least one edge, which an order
/// of the edges could change.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn no_answer_depends_on_order(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &graph)
    });
    let graph_otherwise = strategy::shuffled(random, &graph);
    let rule_otherwise = shuffled_rule(random, &rule);
    let judgment = implementation
        .judge(&graph, &rule)
        .map_err(|_| refused(&rule))?;
    let otherwise = implementation
        .judge(&graph_otherwise, &rule_otherwise)
        .map_err(|_| refused(&rule))?;
    let case = (&graph, &rule, &graph_otherwise, &rule_otherwise);
    law(
        judgment == otherwise,
        "rules 8.1, the judgment",
        &(&case, &judgment, &otherwise),
    )?;
    law(
        implementation.holds(&rule) == implementation.holds(&rule_otherwise),
        "rules 8.1, the sign",
        &case,
    )?;
    let shown = implementation
        .on_units(&graph, &rule)
        .map_err(|_| refused(&rule))?;
    let shown_otherwise = implementation
        .on_units(&graph_otherwise, &rule_otherwise)
        .map_err(|_| refused(&rule))?;
    law(shown == shown_otherwise, "rules 8.1, the unit graph", &case)?;
    let matched = implementation
        .declared(&rule, None, &graph)
        .map_err(|_| refused(&rule))?;
    let matched_otherwise = implementation
        .declared(&rule_otherwise, None, &graph_otherwise)
        .map_err(|_| refused(&rule))?;
    law(
        matched == matched_otherwise,
        "rules 8.1, what matches nothing",
        &(&case, &matched, &matched_otherwise),
    )?;
    if random.one_in(2) {
        compared_alike(
            implementation,
            random,
            (&rule, &graph),
            (&rule_otherwise, &graph_otherwise),
        )?;
    }
    for breach in &judgment.breaches {
        if let Some((chain, first)) = chains(&graph, &rule, breach) {
            law(
                Some(chain) == first.as_ref(),
                "graph 3.6, the chain",
                &(&graph, breach, &first),
            )?;
        }
    }
    let routed = judgment.breaches.iter().any(|breach| match &breach.proof {
        Proof::Chain(chain) => chain.len() > 1,
        Proof::Cycle { .. } => true,
        Proof::Over { .. } | Proof::Under { .. } => false,
    });
    Ok(if judgment.breaches.is_empty() {
        Case::VACUOUS
    } else {
        met(routed)
    })
}

/// Holds 8.1 of the rules page of a comparison: `graph`, as a base,
/// compared under `rule` with a head that [`strategy::changed`] makes of
/// it, each file left out once in four by [`strategy::lacking`] and, once
/// in two, its files moved by [`strategy::moved`], gives the same states,
/// paid breaches and causes as `graph_otherwise` compared under
/// `rule_otherwise` with that head given in another order by
/// [`strategy::shuffled`] and its moves given in another order.
fn compared_alike(
    implementation: &dyn Implementation,
    random: &mut Random,
    (rule, graph): (&Rule, &Graph),
    (rule_otherwise, graph_otherwise): (&Rule, &Graph),
) -> Result<(), String> {
    let changed = strategy::changed(random, graph);
    let lacking = strategy::lacking(random, &changed);
    let (head, moves) = if random.one_in(2) {
        strategy::moved(random, &lacking)
    } else {
        (lacking, Moves::default())
    };
    let head_otherwise = strategy::shuffled(random, &head);
    let mut order: Vec<usize> = (0..moves.len()).collect();
    random.shuffle(&mut order);
    let moves_otherwise = moves.in_order(&order);
    let compared = implementation
        .compared(rule, graph, &head, &moves)
        .map_err(|_| refused(rule))?;
    let otherwise = implementation
        .compared(
            rule_otherwise,
            graph_otherwise,
            &head_otherwise,
            &moves_otherwise,
        )
        .map_err(|_| refused(rule))?;
    law(
        compared == otherwise,
        "rules 8.1, the comparison",
        &(
            graph,
            rule,
            &head,
            &head_otherwise,
            &moves,
            &compared,
            &otherwise,
        ),
    )
}

/// Returns, for a forbid's breach whose member is a file, its chain and the
/// chain that a search of every route finds on the graph of the rule's
/// universe that its certainty reads, following the edges that `rule`
/// follows, or, with `direct = true`, on the edges that its files name.
fn chains<'b>(
    graph: &Graph,
    rule: &Rule,
    breach: &'b Breach,
) -> Option<(&'b Vec<File>, Option<Vec<File>>)> {
    let (
        Identity::Forbid {
            member: Member::File(member),
            reached: Node::File(reached),
            ..
        },
        Proof::Chain(chain),
    ) = (&breach.identity, &breach.proof)
    else {
        return None;
    };
    let judged = rule.universe.of(graph);
    let edges = match &rule.form {
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        } => judged.named(breach.certainty, rule.followed.up_to),
        Form::Forbid { .. } | Form::Acyclic { .. } | Form::Bound { .. } => {
            judged.followed(breach.certainty, &rule.followed)
        }
    };
    Some((chain, first_shortest(&edges, member, reached)))
}

/// Returns, of every route from `from` to `to` on `edges` that passes no
/// file twice, the shortest, and of the shortest the first by its paths:
/// each route is found and compared, with no search of distances.
fn first_shortest(edges: &Edges, from: &File, to: &File) -> Option<Vec<File>> {
    let mut best: Option<Vec<File>> = None;
    let mut route = vec![from.clone()];
    extend(edges, to, &mut route, &mut best);
    best
}

/// Extends `route` by every edge out of its last file to a file it does not
/// hold, keeping in `best` the shortest and first route that ends at `to`.
fn extend(edges: &Edges, to: &File, route: &mut Vec<File>, best: &mut Option<Vec<File>>) {
    let Some(last) = route.last().cloned() else {
        return;
    };
    if last == *to {
        let better = best
            .as_ref()
            .is_none_or(|best| (route.len(), &*route) < (best.len(), best));
        if better {
            *best = Some(route.clone());
        }
        return;
    }
    for (_, after) in edges.iter().filter(|(before, _)| *before == last) {
        if !route.contains(after) {
            route.push(after.clone());
            extend(edges, to, route, best);
            route.pop();
        }
    }
}

/// Returns `rule` with each list of paths of its selectors, and of the
/// selector that names its universe, put in a random order: the same rule,
/// given otherwise.
#[must_use]
pub fn shuffled_rule(random: &mut Random, rule: &Rule) -> Rule {
    let mut shuffle = |selector: &Selector| shuffled_selector(random, selector);
    let form = match &rule.form {
        Form::Forbid {
            subject,
            to,
            forbids,
            avoiding,
            granted,
        } => Form::Forbid {
            subject: Subject {
                set: shuffle(&subject.set),
                grain: subject.grain,
            },
            to: shuffle(to),
            forbids: *forbids,
            avoiding: avoiding.as_ref().map(&mut shuffle),
            granted: granted
                .iter()
                .map(|grant| Grant {
                    path: shuffle(&grant.path),
                    to: shuffle(&grant.to),
                })
                .collect(),
        },
        Form::Acyclic { subject, avoiding } => Form::Acyclic {
            subject: Subject {
                set: shuffle(&subject.set),
                grain: subject.grain,
            },
            avoiding: avoiding.as_ref().map(&mut shuffle),
        },
        Form::Bound {
            subject,
            count,
            side,
            limit,
        } => Form::Bound {
            subject: subject.as_ref().map(|subject| Subject {
                set: shuffle(&subject.set),
                grain: subject.grain,
            }),
            count: shuffle(count),
            side: *side,
            limit: *limit,
        },
    };
    Rule {
        id: rule.id.clone(),
        form,
        followed: rule.followed.clone(),
        universe: match &rule.universe {
            Universe::Sources => Universe::Sources,
            Universe::WithTests => Universe::WithTests,
            Universe::Named(set) => Universe::Named(shuffled_plain(random, set)),
        },
    }
}

/// Returns `plain` with each of its lists of paths in a random order.
fn shuffled_plain(random: &mut Random, plain: &Plain) -> Plain {
    let mut part = |inner: &Plain| Box::new(shuffled_plain(random, inner));
    match plain {
        Plain::Paths(paths) => {
            let mut paths = paths.clone();
            random.shuffle(&mut paths);
            Plain::Paths(paths)
        }
        Plain::Unit(_) | Plain::Kind(_) => plain.clone(),
        Plain::Union(first, second) => Plain::Union(part(first), part(second)),
        Plain::Intersection(first, second) => Plain::Intersection(part(first), part(second)),
        Plain::Difference(first, second) => Plain::Difference(part(first), part(second)),
        Plain::Units(set) => Plain::Units(part(set)),
        Plain::Files(set) => Plain::Files(part(set)),
    }
}

/// Returns `selector` with each of its lists of paths in a random order.
pub(super) fn shuffled_selector(random: &mut Random, selector: &Selector) -> Selector {
    match selector {
        Selector::Paths(paths) => {
            let mut paths = paths.clone();
            random.shuffle(&mut paths);
            Selector::Paths(paths)
        }
        Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => selector.clone(),
        Selector::Union(first, second) => Selector::Union(
            Box::new(shuffled_selector(random, first)),
            Box::new(shuffled_selector(random, second)),
        ),
        Selector::Intersection(first, second) => Selector::Intersection(
            Box::new(shuffled_selector(random, first)),
            Box::new(shuffled_selector(random, second)),
        ),
        Selector::Difference(first, second) => Selector::Difference(
            Box::new(shuffled_selector(random, first)),
            Box::new(shuffled_selector(random, second)),
        ),
        Selector::Reach(set, own) => {
            let set = Box::new(shuffled_selector(random, set));
            Selector::Reach(set, shuffled_own(random, own))
        }
        Selector::Dependents(set, own) => {
            let set = Box::new(shuffled_selector(random, set));
            Selector::Dependents(set, shuffled_own(random, own))
        }
        Selector::Imports(set, own) => {
            Selector::Imports(Box::new(shuffled_selector(random, set)), *own)
        }
        Selector::Importers(set, own) => {
            Selector::Importers(Box::new(shuffled_selector(random, set)), *own)
        }
        Selector::Units(set) => Selector::Units(Box::new(shuffled_selector(random, set))),
        Selector::Files(set) => Selector::Files(Box::new(shuffled_selector(random, set))),
    }
}

/// Returns `own` with each list of paths of its set to avoid in a random
/// order.
fn shuffled_own(random: &mut Random, own: &Own) -> Own {
    Own {
        avoiding: own
            .avoiding
            .as_ref()
            .map(|set| Box::new(shuffled_selector(random, set))),
        ..own.clone()
    }
}
