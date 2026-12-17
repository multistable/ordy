// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every verdict is three-valued, and a definite one holds in truth (section 5 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::graph::Certainty;
use crate::rules::{Identity, Judgment, Verdict};

use super::harness::Case;
use super::held::{has_a_possible_edge, law, met, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, section 5 of the rules page: a rule of
/// [`strategy::rule`] on a graph of [`strategy::graph`] with certain and
/// possible edges. Its verdict is broken where it has a certain breach,
/// possibly broken where it has only possible ones, and kept where it has
/// none (5.2, 5.3). Kept, it has no breach on a graph between the certain
/// and the possible one of [`strategy::between`]; every certain breach is a
/// breach there (5.4). With more learnt of the same code, by
/// [`strategy::learnt`], a kept rule stays kept and a broken rule broken
/// (5.5). A case meets the law's premise where the verdict is kept or
/// broken, and could fail where the graph holds a possible edge.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn verdicts_are_three_valued(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &graph)
    });
    let truth = strategy::between(random, &graph);
    let learnt = strategy::learnt(random, &graph);
    let judged = |graph| {
        implementation
            .judge(graph, &rule)
            .map_err(|_| refused(&rule))
    };
    let judgment = judged(&graph)?;
    let case = (&graph, &rule, &judgment);
    let certain = identities(&judgment, Some(Certainty::Certain));
    let expected = if !certain.is_empty() {
        Verdict::Broken
    } else if judgment.breaches.is_empty() {
        Verdict::Kept
    } else {
        Verdict::PossiblyBroken
    };
    law(judgment.verdict == expected, "rules 5.2 and 5.3", &case)?;
    let in_truth = identities(&judged(&truth)?, None);
    law(
        judgment.verdict != Verdict::Kept || in_truth.is_empty(),
        "rules 5.4, kept",
        &(&case, &truth),
    )?;
    law(
        certain.is_subset(&in_truth),
        "rules 5.4, broken",
        &(&case, &truth),
    )?;
    let after = judged(&learnt)?.verdict;
    let definite = matches!(judgment.verdict, Verdict::Kept | Verdict::Broken);
    law(
        !definite || after == judgment.verdict,
        "rules 5.5",
        &(&case, &learnt),
    )?;
    Ok(if definite {
        met(has_a_possible_edge(&graph))
    } else {
        Case::VACUOUS
    })
}

/// Returns the identities of the breaches of `judgment`, of `certainty`
/// alone where it is given.
fn identities(judgment: &Judgment, certainty: Option<Certainty>) -> BTreeSet<Identity> {
    judgment
        .breaches
        .iter()
        .filter(|breach| certainty.is_none_or(|certainty| breach.certainty == certainty))
        .map(|breach| breach.identity.clone())
        .collect()
}
