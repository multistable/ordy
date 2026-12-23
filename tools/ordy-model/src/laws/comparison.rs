// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head's breaches are compared with its base's by identity, on one reading, under the head's rule, a forbid's straight hop that the base does not hold making its owed breach new (section 7 of `docs/spec/rules.md`); `paid.rs` holds what the head pays and causes (7.6 to 7.10).

use std::collections::BTreeMap;

use crate::graph::Certainty;
use crate::graph::Graph;
use crate::rules::{self, Breach, Identity, Moves, Proof, Rule, Side, State};

use super::harness::Case;
use super::held::{law, met, refused};
use super::implementation::{Implementation, Model};
use super::random::Random;
use super::strategy::{self, Mix};

mod paid;

pub use paid::paid_and_caused_breaches_balance;

/// Holds, on one case, section 7 of the rules page, against the model's
/// lists and never the implementation's own: a rule of [`strategy::rule`],
/// a base of [`strategy::graph`] with certain and possible edges, and a head
/// that [`strategy::changed`] makes from it. The comparison gives the
/// breaches that the model's judgment of the head lists, in its order
/// (7.1). Each has the state that the model's two readings of the base give
/// it: new where the base's breaches on the same reading lack its identity
/// (7.2), or where an upper side's count has risen above the base's on that
/// reading (7.3), or, of a forbid, where the head has a straight hop of it
/// that the base does not hold, or where the model's comparison of the rule
/// by imports calls its breach of that identity and certainty new (7.17);
/// owed otherwise, whatever its proof on the base (7.4). A head compared
/// with itself owes every breach (7.2). A
/// case meets the law's premise where the head has a breach, and could fail
/// where the state of one is decided by a breach of the base.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_head_is_compared_with_its_base_by_identity(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let base = strategy::graph(random, Mix::Mixed);
    let head = strategy::changed(random, &base);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &base)
    });
    let compared = implementation
        .compare(&rule, &base, &head)
        .map_err(|_| refused(&rule))?;
    let listed = Model
        .judge(&head, &rule)
        .map_err(|_| refused(&rule))?
        .breaches;
    let on_strict = rules::read(&rule, &base, rules::strict()).map_err(|_| refused(&rule))?;
    let on_lenient = rules::read(&rule, &base, rules::lenient()).map_err(|_| refused(&rule))?;
    let case = (&rule, &base, &head, &compared);
    let breaches: Vec<&Breach> = compared.iter().map(|(breach, _)| breach).collect();
    law(
        breaches == listed.iter().collect::<Vec<_>>(),
        "rules 7.1",
        &case,
    )?;
    let mut decided = false;
    for (breach, state) in &compared {
        let same_reading = match breach.certainty {
            Certainty::Certain => &on_lenient,
            Certainty::Possible => &on_strict,
        };
        let (expected, statement) = expected(&rule, (&base, &head), breach, same_reading)?;
        decided |= same_reading.contains_key(&breach.identity);
        law(*state == expected, statement, &(&case, breach, state))?;
    }
    let with_itself = implementation
        .compare(&rule, &head, &head)
        .map_err(|_| refused(&rule))?;
    law(
        with_itself.iter().all(|(_, state)| *state == State::Owed),
        "rules 7.2, a head compared with itself",
        &(&case, &with_itself),
    )?;
    Ok(if compared.is_empty() {
        Case::VACUOUS
    } else {
        met(decided)
    })
}

/// Returns the state that the page gives `breach`, a head's breach of
/// `rule`, against the base's breaches on the same reading, with the
/// statement that gives it: a forbid's breach that the base owes is new
/// where the head has a straight hop of it that the base does not hold,
/// as the model finds those hops, or where the model's comparison of the
/// rule by imports calls its breach of that identity and certainty new.
///
/// # Errors
///
/// Returns the statement that a refusal of the rule broke.
fn expected(
    rule: &Rule,
    (base, head): (&Graph, &Graph),
    breach: &Breach,
    same_reading: &BTreeMap<Identity, Proof>,
) -> Result<(State, &'static str), String> {
    let Some(before) = same_reading.get(&breach.identity) else {
        return Ok((State::New, "rules 7.2"));
    };
    let (packages, files) = (
        rules::paired(base, head),
        rules::moved(base, head, &Moves::default()),
    );
    let added =
        rules::added(rule, (base, head), breach, (&packages, &files)).map_err(|_| refused(rule))?;
    if added.is_some() {
        return Ok((State::New, "rules 7.17"));
    }
    if let Some(by_imports) = rule.by_imports([base, head]) {
        let compared = rules::compared(&by_imports, base, head, &Moves::default())
            .map_err(|_| refused(rule))?;
        let new = compared.head.iter().any(|stated| {
            stated.state == State::New
                && stated.breach.identity == breach.identity
                && stated.breach.certainty == breach.certainty
        });
        if new {
            return Ok((State::New, "rules 7.17"));
        }
    }
    let upper = matches!(
        breach.identity,
        Identity::Bound {
            side: Side::Upper,
            ..
        }
    );
    let risen = matches!((&breach.proof, before), (Proof::Over { count: now, .. }, Proof::Over { count: then, .. }) if now > then);
    Ok(if upper && risen {
        (State::New, "rules 7.3")
    } else if *before == breach.proof {
        (State::Owed, "rules 7.2")
    } else {
        (State::Owed, "rules 7.4")
    })
}
