// SPDX-License-Identifier: MIT OR Apache-2.0
//! The straight hops of a forbid's breach: each edge from a file of its member into what it reaches that is alone a route of the breach (7.17 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Files, Graph};
use crate::selector::{Node, Unbound, names};

use super::super::breach::{Breach, Identity};
use super::super::cut::Cut;
use super::super::read::{avoided, grants, in_hand, proved, ungranted};
use super::super::rule::{Form, Rule};
use super::super::verdict::{lenient, strict};
use super::cause::Step;

/// Returns the straight hops of `breach`, a breach of `rule` on `head`, in
/// the order of their files' paths: each from a file of its member into
/// the file, the external package or the missing name that it reaches,
/// that is alone a route of the breach on the reading that found it, the
/// rule following the edges or, with `direct = true`, its files naming
/// them, through no grant (7.17); none of a breach of another form, nor of
/// one whose member holds the file that it reaches (1.5).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn straight(rule: &Rule, head: &Graph, breach: &Breach) -> Result<Vec<Step>, Unbound> {
    let (
        Form::Forbid {
            subject,
            forbids,
            avoiding,
            granted,
            ..
        },
        Identity::Forbid {
            member, reached, ..
        },
    ) = (&rule.form, &breach.identity)
    else {
        return Ok(Vec::new());
    };
    let graph = &rule.universe.of(head);
    let reading = match breach.certainty {
        Certainty::Certain => lenient(),
        Certainty::Possible => strict(),
    }
    .following(&rule.followed);
    let hands = in_hand(subject, graph, reading)?;
    let Some(hand) = hands.iter().find(|hand| hand.member == *member) else {
        return Ok(Vec::new());
    };
    if matches!(reached, Node::File(file) if hand.files.contains(file)) {
        return Ok(Vec::new());
    }
    let routes = graph.followed(reading.positive, &rule.followed);
    let named = names(graph, reading, None);
    let avoided = avoided(avoiding.as_ref(), graph, reading)?;
    let granted = grants(granted, graph, reading)?;
    let ways = (&routes, &named, &rule.followed, &avoided);
    let at = (graph, &Cut::default(), reading.positive);
    Ok(ungranted(&hand.files, reached, &granted)
        .into_iter()
        .filter(|file| {
            let alone = Files::from([file.clone()]);
            proved(at, (reached, *forbids), &alone, ways).is_some_and(|route| route.len() == 2)
        })
        .map(|from| Step {
            from,
            to: reached.clone(),
        })
        .collect())
}
