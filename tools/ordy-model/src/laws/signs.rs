// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's sign says on which graphs it stays kept (4.5 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Graph};
use crate::rules::{Holds, Rule, Verdict};

use super::harness::Case;
use super::held::{law, met, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, 4.5 of the rules page: a rule of [`strategy::rule`]
/// kept on a graph of [`strategy::graph`] whose edges are all certain is
/// kept on the smaller graph of [`strategy::smaller`] where its sign says
/// that it holds on smaller graphs, on the larger graph of
/// [`strategy::larger`] where it says larger, and on both where it says
/// both. A case meets the law's premise where the rule is kept and its sign
/// is known, and could fail where a graph it is compared on has other edges
/// than the graph.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_rule_holds_where_its_sign_says(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    holds_where_it_says(implementation, random, strategy::rule)
}

/// Holds, on one case, what [`a_rule_holds_where_its_sign_says`] holds, of a
/// rule of [`strategy::wide_rule`], whose sets hold globs, units, files and
/// sets to avoid, each of which takes the sign that 4.4 of the rules page
/// gives its place.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_rule_of_wider_sets_holds_where_its_sign_says(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    holds_where_it_says(implementation, random, strategy::wide_rule)
}

/// Holds 4.5 of the rules page of a rule that `draw` draws.
fn holds_where_it_says(
    implementation: &dyn Implementation,
    random: &mut Random,
    draw: fn(&mut Random, &Graph) -> Rule,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::AllCertain);
    let rule = strategy::judged(random, implementation, |random| draw(random, &graph));
    let smaller = strategy::smaller(random, &graph);
    let larger = strategy::larger(random, &graph);
    let kept = |graph| {
        implementation
            .judge(graph, &rule)
            .map(|judgment| judgment.verdict == Verdict::Kept)
            .map_err(|_| refused(&rule))
    };
    let holds = implementation.holds(&rule);
    if !kept(&graph)? || holds == Holds::Unknown {
        return Ok(Case::VACUOUS);
    }
    let on_smaller = matches!(holds, Holds::OnSmaller | Holds::OnBoth);
    let on_larger = matches!(holds, Holds::OnLarger | Holds::OnBoth);
    if on_smaller {
        law(
            kept(&smaller)?,
            "rules 4.5, on smaller graphs",
            &(&rule, holds, &graph, &smaller),
        )?;
    }
    if on_larger {
        law(
            kept(&larger)?,
            "rules 4.5, on larger graphs",
            &(&rule, holds, &graph, &larger),
        )?;
    }
    let other =
        |compared: &Graph| compared.view(Certainty::Certain) != graph.view(Certainty::Certain);
    Ok(met(
        (on_smaller && other(&smaller)) || (on_larger && other(&larger))
    ))
}
