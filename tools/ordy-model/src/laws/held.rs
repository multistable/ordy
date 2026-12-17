// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a law says when a case breaks it, and what it says of a case that held.

use crate::graph::{Certainty, Graph};

use super::harness::Case;

/// Returns `Ok` where `holds`, and otherwise what failed: the statement of
/// the pages that `holds` states, and the case that broke it.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "a law takes the fact that it asserts first, as `assert!` does"
)]
pub(super) fn law(holds: bool, statement: &str, case: &dyn std::fmt::Debug) -> Result<(), String> {
    if holds {
        Ok(())
    } else {
        Err(format!("{statement} does not hold: {case:?}"))
    }
}

/// Returns what an implementation that refused a well-made selector or rule
/// broke.
pub(super) fn refused(what: &dyn std::fmt::Debug) -> String {
    format!("a selector or rule with no `self` out of place was refused: {what:?}")
}

/// Returns the case of one that met a premise of its law: telling where an
/// answer that broke the law would have been seen in it.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the one argument is whether the case could have failed, which each law computes as a fact"
)]
pub(super) const fn met(telling: bool) -> Case {
    Case {
        met: true,
        could_fail: telling,
    }
}

/// Returns whether `graph` holds a possible edge, so that its two readings
/// may differ.
pub(super) fn has_a_possible_edge(graph: &Graph) -> bool {
    graph.view(Certainty::Possible) != graph.view(Certainty::Certain)
}
