// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each breach is named by its identity in its canonical form, as the table of 2.1 of `docs/spec/rules.md` gives it.

use crate::graph::Graph;
use crate::rules::{Form, Identity, Member, Rule};
use crate::selector::Node;

use super::harness::Case;
use super::held::{law, met, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, the identities of section 2's table of the rules
/// page, on every size of graph that [`strategy::graph`] draws: each breach
/// of a rule of [`strategy::rule`] names the rule's id, the form of its
/// rule, a bound's side, members and files of the graph, a forbid's
/// external package one that a file of the graph names, and an acyclic
/// pair with the member whose name comes first by code point first. No
/// brute force is asked. A case meets the law's premise where the rule has
/// a breach, and could fail where a breach is an acyclic pair or a bound's,
/// whose order or side could be wrong.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn names_each_breach_in_its_canonical_form(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &graph)
    });
    let judgment = implementation
        .judge(&graph, &rule)
        .map_err(|_| refused(&rule))?;
    let mut ordered = false;
    for breach in &judgment.breaches {
        let case = (&graph, &rule, breach);
        let (form, side) = canonical(&breach.identity, &rule, &graph);
        law(
            form,
            "rules 2.1, the identity of the rule's form, its id and its ends",
            &case,
        )?;
        law(side, "rules 2.1, the side of a bound", &case)?;
        if let Identity::Acyclic { first, second, .. } = &breach.identity {
            law(
                first < second,
                "rules 2.1, the acyclic pair in the order of its names",
                &case,
            )?;
        }
        ordered |= matches!(
            breach.identity,
            Identity::Acyclic { .. } | Identity::Bound { .. }
        );
    }
    Ok(if judgment.breaches.is_empty() {
        Case::VACUOUS
    } else {
        met(ordered)
    })
}

/// Returns whether `identity` is of `rule`'s form with its id and ends of
/// `graph`, and whether a bound's identity names the rule's side.
fn canonical(identity: &Identity, rule: &Rule, graph: &Graph) -> (bool, bool) {
    let of_graph = |member: &Member| match member {
        Member::File(file) => graph.files().contains(file),
        Member::Unit(name) => graph.units().iter().any(|unit| unit.name == *name),
    };
    match (identity, &rule.form) {
        (
            Identity::Forbid {
                rule: id,
                member,
                reached,
            },
            Form::Forbid { .. },
        ) => (
            *id == rule.id
                && of_graph(member)
                && match reached {
                    Node::File(file) => graph.files().contains(file),
                    Node::External(package) => graph
                        .externals()
                        .iter()
                        .any(|edge| edge.package == *package),
                    Node::Missing(name) => graph.writing_names().any(|import| import.name == *name),
                },
            true,
        ),
        (
            Identity::Acyclic {
                rule: id,
                first,
                second,
            },
            Form::Acyclic { .. },
        ) => (*id == rule.id && of_graph(first) && of_graph(second), true),
        (
            Identity::Bound {
                rule: id,
                side,
                member,
            },
            Form::Bound { side: stated, .. },
        ) => (
            *id == rule.id && member.as_ref().is_none_or(of_graph),
            side == stated,
        ),
        (
            Identity::Forbid { .. } | Identity::Acyclic { .. } | Identity::Bound { .. },
            Form::Forbid { .. } | Form::Acyclic { .. } | Form::Bound { .. },
        ) => (false, true),
    }
}
