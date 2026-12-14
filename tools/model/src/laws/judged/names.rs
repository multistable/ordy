// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file names, it reaches (2.14 of `docs/spec/graph.md`, 3.15 of `docs/spec/selector.md`, 1.15 of `docs/spec/rules.md`).

use crate::graph::{Followed, IMPORT_STATEMENT, Point};
use crate::rules::{Forbids, Form, Rule};
use crate::selector::Selector;

use crate::laws::harness::Case;
use crate::laws::held::{law, met, refused};
use crate::laws::implementation::Implementation;
use crate::laws::points::grows;
use crate::laws::random::Random;
use crate::laws::strategy::{self, Hand, Mix};

/// Holds, on one case, 3.15 of the selector page and 1.15 of the rules
/// page: on a graph of [`strategy::graph`] whose edges are of each
/// certainty, hop word and mechanism, with test files, a selector of
/// [`strategy::selector`] asked outside a rule names in its imports up to a
/// point of [`strategy::followed`] only files of its reach up to that point,
/// and in its importers only files of its dependents (3.15). A forbid with
/// `direct = true`, of a subject of [`strategy::subject`] and a second set
/// of [`strategy::selector`], of a universe of [`strategy::universe`], following the edges up to
/// the point and of the mechanisms of [`strategy::followed`], with the
/// import statement among them where it names any, finds on each reading
/// only breaches that the same forbid on loads finds, each certain one
/// certain there (1.15). Every
/// case meets the law's premise, and could fail where an import, an
/// importer or a breach of the forbid with `direct = true` is found.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn what_a_file_names_it_reaches(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let set = strategy::selector(random, &graph, 1, Hand::Nothing);
    let point = strategy::followed(random).up_to;
    let case = (&graph, &set, point);
    let select = |selector: &Selector| {
        implementation
            .select(&graph, selector)
            .map_err(|_| refused(selector))
    };
    let mut found = false;
    for (name, names, loads) in [
        (
            "imports",
            Selector::imports_up_to as fn(Selector, Point) -> Selector,
            Selector::reach_following as fn(Selector, Followed) -> Selector,
        ),
        (
            "importers",
            Selector::importers_up_to,
            Selector::dependents_following,
        ),
    ] {
        let named = select(&names(set.clone(), point))?;
        let loaded = select(&loads(set.clone(), Followed::up_to(point)))?;
        law(
            named.is_subset(&loaded),
            &format!("selector 3.15, {name}"),
            &case,
        )?;
        found |= !named.is_empty();
    }
    let direct = strategy::judged(random, implementation, |random| direct(random, &graph));
    let on_loads = Rule {
        form: match direct.form.clone() {
            Form::Forbid { subject, to, .. } => Form::Forbid {
                subject,
                to,
                forbids: Forbids::Reaching,
                avoiding: None,
                granted: Vec::new(),
            },
            other @ (Form::Acyclic { .. } | Form::Bound { .. }) => other,
        },
        ..direct.clone()
    };
    let judged = |rule: &Rule| {
        implementation
            .judge(&graph, rule)
            .map_err(|_| refused(rule))
    };
    let (named, loaded) = (judged(&direct)?, judged(&on_loads)?);
    law(
        grows(&named, &loaded),
        "rules 1.15",
        &(&graph, &direct, &named, &loaded),
    )?;
    found |= !named.breaches.is_empty();
    Ok(met(found))
}

/// Returns a forbid with `direct = true` on `graph`: a subject of
/// [`strategy::subject`], a second set of [`strategy::selector`] that may
/// name the member in hand, the edges followed up to the point and of the
/// mechanisms of [`strategy::followed`], with the import statement among
/// them where it names any, and its universe that of [`strategy::universe`].
fn direct(random: &mut Random, graph: &crate::graph::Graph) -> Rule {
    let subject = strategy::subject(random, graph);
    let to = strategy::selector(random, graph, 2, Hand::Member);
    let drawn = strategy::followed(random);
    let mechanisms = drawn.mechanisms.map(|mut named| {
        if !named.is_empty() {
            named.insert(IMPORT_STATEMENT.to_owned());
        }
        named
    });
    let universe = strategy::universe(random, graph);
    Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject,
            to,
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed {
            up_to: drawn.up_to,
            mechanisms,
        },
        universe,
    }
}
