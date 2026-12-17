// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unit graph proves a rule kept, and nothing else (section 6 of `docs/spec/rules.md`).

use crate::graph::{Certainty, unit_graph};
use crate::rules::{Holds, OnUnits, Verdict};

use super::harness::Case;
use super::held::{law, met, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, section 6 of the rules page: of a rule of
/// [`strategy::rule`] on a graph of [`strategy::graph`] with units, and
/// certain and possible edges, a unit graph that shows the rule kept is
/// followed by the verdict kept on the graph (6.1), and a rule that holds on
/// larger graphs alone, or of which neither is known, is judged on the
/// graph alone (6.3). A case meets the law's premise where the unit graph
/// shows the rule kept, or the rule does not hold on smaller graphs; it
/// could fail where the unit graph holds an edge that the graph lacks, or
/// where the rule is to be judged on the graph alone.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn the_unit_graph_proves_kept_alone(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &graph)
    });
    let shown = implementation
        .on_units(&graph, &rule)
        .map_err(|_| refused(&rule))?;
    let verdict = implementation
        .judge(&graph, &rule)
        .map_err(|_| refused(&rule))?
        .verdict;
    let holds = implementation.holds(&rule);
    let case = (&graph, &rule, shown, verdict, holds);
    law(
        shown != OnUnits::Kept || verdict == Verdict::Kept,
        "rules 6.1",
        &case,
    )?;
    let on_smaller = matches!(holds, Holds::OnSmaller | Holds::OnBoth);
    law(
        on_smaller || shown == OnUnits::FilesAlone,
        "rules 6.3",
        &case,
    )?;
    let merged = unit_graph(&graph).view(Certainty::Possible) != graph.view(Certainty::Possible);
    Ok(if shown == OnUnits::Kept || !on_smaller {
        met(!on_smaller || merged)
    } else {
        Case::VACUOUS
    })
}
