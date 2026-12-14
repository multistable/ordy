// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a rule's declaration matches nothing is read from the head's files, their kinds and its units, and from no edge and no base, and a rule that matches nothing has no member (1.25 and 7.5 of `docs/spec/rules.md`).

use crate::graph::Graph;
use crate::rules::Unmatched;

use crate::laws::harness::Case;
use crate::laws::held::{law, met, refused};
use crate::laws::implementation::{Implementation, Model};
use crate::laws::random::Random;
use crate::laws::strategy::{self, Mix};

/// Holds, on one case, 1.25 and 7.5 of the rules page: a rule of
/// [`strategy::beside_outside`], whose subject may hold an external package
/// or missing names at either sign, drawn on a graph of [`strategy::graph`], a head and a
/// base that [`strategy::lacking`] each make from that graph, so that
/// either may lack a file or a unit's files that the rule names, and the
/// head with other edges, of [`strategy::changed`]. What of the rule's
/// declaration matches nothing on the head is the same on the head with
/// other edges (1.25, no edge), and the same whatever base the head is
/// compared with (7.5); and where the rule itself matches nothing, its
/// judgment lists no breach, on the head and on the head with other edges
/// (1.25, no member). Every case meets the law's premise, and could fail
/// where the model finds that something matches nothing on the head, or
/// finds on the base otherwise than on the head.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn what_matches_nothing_is_read_from_the_head_and_no_edge(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let whole = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::beside_outside(random, &whole)
    });
    let head = strategy::lacking(random, &whole);
    let base = strategy::lacking(random, &whole);
    let otherwise = strategy::changed(random, &head);
    let told = |base: Option<&Graph>, head: &Graph| {
        implementation
            .declared(&rule, base, head)
            .map_err(|_| refused(&rule))
    };
    let found = told(None, &head)?;
    let case = (&rule, &head, &base, &otherwise, &found);
    law(
        found == told(None, &otherwise)?,
        "rules 1.25, no edge",
        &case,
    )?;
    law(found == told(Some(&base), &head)?, "rules 7.5", &case)?;
    if found.contains(&Unmatched::Rule) {
        for graph in [&head, &otherwise] {
            let judged = implementation
                .judge(graph, &rule)
                .map_err(|_| refused(&rule))?;
            law(
                judged.breaches.is_empty(),
                "rules 1.25, no member",
                &(&case, &judged),
            )?;
        }
    }
    let by_model = |graph: &Graph| Model.declared(&rule, None, graph);
    let (on_head, on_base) = (by_model(&head), by_model(&base));
    Ok(met(
        on_head != on_base || on_head.is_ok_and(|found| !found.is_empty())
    ))
}

/// Holds, on one case, 1.23 and 1.24 of the rules page against the model's
/// reading and never the implementation's own: a rule of
/// [`strategy::beside_outside`], whose subject may hold an external package
/// or missing names at either sign, drawn on a graph of
/// [`strategy::graph`], and a head that [`strategy::lacking`] makes from it.
/// What the implementation finds of the rule's declaration to match
/// nothing, on the graph and on the head, is what the model finds. Every
/// case meets the law's premise, and could fail where the model finds that
/// something matches nothing on either.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn finds_what_matches_nothing_as_the_model_does(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let whole = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::beside_outside(random, &whole)
    });
    let head = strategy::lacking(random, &whole);
    let mut found = false;
    for graph in [&whole, &head] {
        let told = implementation.declared(&rule, None, graph).ok();
        let model = Model.declared(&rule, None, graph).ok();
        law(
            told == model,
            "rules 1.23 and 1.24",
            &(&rule, graph, &told, &model),
        )?;
        found |= model.is_some_and(|model| !model.is_empty());
    }
    Ok(met(found))
}
