// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a configuration declares: a grant of it loosens, the default rules stay held beside it, and no answer depends on the order in which it is written (12.8 to 12.10 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::declarations::{Declaration, Entry, Mode, Table, Value, defaults, judged};
use crate::graph::{Certainty, Graph};
use crate::rules::{Breach, Identity};

use crate::laws::harness::Case;
use crate::laws::held::{law, met};
use crate::laws::implementation::Implementation;
use crate::laws::random::Random;
use crate::laws::strategy::{self, Mix};

/// What a check says of one rule: its mode, why and fix, and its breaches.
type Said = (Mode, Option<String>, Option<String>, Vec<Breach>);

/// Returns what `implementation` says of each rule of `rules` on `graph`,
/// by the rule's id; a rule that it refuses to judge has no breach.
fn said(
    implementation: &dyn Implementation,
    graph: &Graph,
    rules: &[Declaration],
) -> BTreeMap<String, Said> {
    rules
        .iter()
        .map(|declared| {
            let breaches = implementation
                .judge(graph, &declared.rule)
                .map_or_default(|judgment| judgment.breaches);
            let words = (declared.why.clone(), declared.fix.clone());
            let said = (declared.mode, words.0, words.1, breaches);
            (declared.rule.id.clone(), said)
        })
        .collect()
}

/// Returns the rules that a check judges with the configuration `document`.
fn judged_with(
    implementation: &dyn Implementation,
    document: &Table,
) -> Result<Vec<Declaration>, String> {
    implementation
        .declarations(document)
        .map(|declared| judged(&declared))
        .map_err(|faults| format!("a configuration with no fault was refused: {faults:?}"))
}

/// Returns `document` with one grant more, and whether it has one: the
/// other default declined, or a default where none is; or a set to avoid,
/// of one file of `graph`, given to a forbid that has none.
fn granted(random: &mut Random, graph: &Graph, document: &Table) -> Table {
    let mut granted = document.clone();
    let mut forbids: Vec<&mut Table> = granted
        .entries
        .iter_mut()
        .filter(|entry| entry.key == "forbid")
        .filter_map(|entry| match &mut entry.value {
            Value::List(items) => Some(items),
            Value::Text(_)
            | Value::Whole(_)
            | Value::Boolean(_)
            | Value::Table(_)
            | Value::Other => None,
        })
        .flatten()
        .filter_map(|(_, item)| match item {
            Value::Table(table) => Some(table),
            Value::Text(_)
            | Value::Whole(_)
            | Value::Boolean(_)
            | Value::List(_)
            | Value::Other => None,
        })
        .filter(|table| table.entry("avoiding").is_none())
        .collect();
    let at = random.below(forbids.len());
    let file = random.pick(graph.files()).cloned();
    if let (Some(table), Some(file), false) = (forbids.get_mut(at), file, random.one_in(4)) {
        table.entries.push(Entry {
            key: "avoiding".to_owned(),
            line: 0,
            value: Value::Text(file),
        });
    } else {
        let ids = defaults()
            .into_iter()
            .map(|default| (0, Value::Text(default.rule.id)));
        let ids = Value::List(ids.collect());
        granted.entries.retain(|entry| entry.key != "decline");
        granted.entries.push(Entry {
            key: "decline".to_owned(),
            line: 0,
            value: ids,
        });
    }
    strategy::lined(&granted)
}

/// Holds, on one case, 12.9 of the rules page: a configuration of
/// [`strategy::document`] on a graph of [`strategy::graph`], and the same
/// with one grant more, a default rule declined or a set to avoid given to
/// a forbid, are judged on the graph; with the grant each breach is one that
/// was there without it, found no more surely. A case could fail where the
/// configuration has a breach without the grant.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_grant_of_a_configuration_adds_no_breach(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let document = strategy::document(random, implementation, &graph);
    let more = granted(random, &graph, &document);
    let before = said(
        implementation,
        &graph,
        &judged_with(implementation, &document)?,
    );
    let after = said(implementation, &graph, &judged_with(implementation, &more)?);
    let sureness = |said: &BTreeMap<String, Said>| -> BTreeMap<Identity, Certainty> {
        said.values()
            .flat_map(|(.., breaches)| breaches)
            .map(|breach| (breach.identity.clone(), breach.certainty))
            .collect()
    };
    let (were, are) = (sureness(&before), sureness(&after));
    let loosened = are.iter().all(|(identity, certainty)| {
        were.get(identity)
            .is_some_and(|was| *was == Certainty::Certain || *certainty == Certainty::Possible)
    });
    law(
        loosened,
        "rules 12.9",
        &(&graph, &document, &more, &were, &are),
    )?;
    Ok(met(!were.is_empty()))
}

/// Holds, on one case, 12.8 of the rules page: with a configuration of
/// [`strategy::document`], each default rule that it does not decline is
/// judged, held, and has on a graph of [`strategy::graph`] the breaches that
/// it has with no configuration; and one that it declines is not judged. A
/// case could fail where the configuration declares a rule, or where a
/// default rule has a breach.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn the_default_rules_stay_held_beside_a_configuration(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let document = strategy::document(random, implementation, &graph);
    let rules = judged_with(implementation, &document)?;
    let with = said(implementation, &graph, &rules);
    let alone = said(implementation, &graph, &defaults());
    let declined = document.texts("decline");
    for (id, (_, _, _, breaches)) in &alone {
        let found = with.get(id).map(|(mode, _, _, found)| (*mode, found));
        let expected = (!declined.contains(&id.as_str())).then_some((Mode::Hold, breaches));
        law(
            found == expected,
            "rules 12.8",
            &(&graph, &document, id, &found),
        )?;
    }
    let breached = alone.values().any(|(.., breaches)| !breaches.is_empty());
    Ok(met(breached || rules.len() > alone.len()))
}

/// Holds, on one case, 12.10 of the rules page: a configuration of
/// [`strategy::document`] and the same with its keys, its rules and the
/// values of its lists in another order, of [`strategy::reordered`], say the
/// same of each rule on a graph of [`strategy::graph`]. A case could fail
/// where the configuration declares a rule.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn no_answer_depends_on_the_order_of_a_configuration(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let document = strategy::document(random, implementation, &graph);
    let otherwise = strategy::reordered(random, &document);
    let rules = judged_with(implementation, &document)?;
    let one = said(implementation, &graph, &rules);
    let other = said(
        implementation,
        &graph,
        &judged_with(implementation, &otherwise)?,
    );
    law(
        one == other,
        "rules 12.10",
        &(&graph, &document, &otherwise),
    )?;
    Ok(met(rules.iter().any(|rule| rule.line.is_some())))
}
