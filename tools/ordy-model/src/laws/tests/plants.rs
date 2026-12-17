// SPDX-License-Identifier: MIT OR Apache-2.0
//! The plants that are no implementation: a reading of the pages that takes its lists from the model, a law that miscounts, and a strategy whose member stands at a positive place in a negative shape.

use crate::graph::Graph;
use crate::laws::{self, Case, Implementation, Mix, Random};
use crate::rules::{self, Form, Grain, Rule, Side};
use crate::selector::Selector;

/// A brute force planted wrong: it takes the lists that it holds the
/// implementation to from the model's own code, and so can see no fault that
/// the model carries.
pub(super) fn listed_by_the_model_itself(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let base = laws::graph(random, Mix::Mixed);
    let head = laws::changed(random, &base);
    let rule = laws::rule(random, &base);
    let defined = rules::judge(&rule, &base).map_err(|_| "refused")?;
    let answered = implementation.judge(&base, &rule).map_err(|_| "refused")?;
    if answered != defined {
        return Err("the judgment differs".to_owned());
    }
    if implementation.compare(&rule, &base, &head).ok() != rules::compare(&rule, &base, &head).ok()
    {
        return Err("the comparison differs".to_owned());
    }
    let lacking = laws::lacking(random, &head);
    for graph in [&head, &lacking] {
        if implementation.declared(&rule, None, graph).ok() != rules::declared(&rule, graph).ok() {
            return Err("what matches nothing differs".to_owned());
        }
    }
    Ok(if defined.breaches.is_empty() {
        Case::VACUOUS
    } else {
        Case::TELLING
    })
}

/// A law planted wrong: the sign's law, but a case that meets no premise
/// says that it could fail.
pub(super) fn signs_miscounted(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let case = laws::a_rule_holds_where_its_sign_says(implementation, random)?;
    Ok(if case.met {
        case
    } else {
        Case {
            met: false,
            could_fail: true,
        }
    })
}

/// A strategy planted wrong: `strategy::rule`, but its rule with the member
/// in hand at a negative place is always a lower side whose count is a set
/// less the name, where the name stands at a positive place.
pub(super) fn rule_with_the_member_at_a_positive_place(random: &mut Random, graph: &Graph) -> Rule {
    let mut rule = laws::rule(random, graph);
    if let Form::Forbid {
        subject,
        to: Selector::Difference(other, named),
        ..
    }
    | Form::Bound {
        subject: Some(subject),
        count: Selector::Difference(other, named) | Selector::Union(other, named),
        ..
    } = &rule.form
        && subject.grain == Grain::Units
        && matches!(**named, Selector::Member | Selector::Siblings)
    {
        let form = Form::Bound {
            subject: Some(subject.clone()),
            count: Selector::Difference(other.clone(), named.clone()),
            side: Side::Lower,
            limit: 1,
        };
        rule.form = form;
    }
    rule
}
