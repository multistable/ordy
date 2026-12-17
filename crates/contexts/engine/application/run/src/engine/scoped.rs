// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules of a check sorted out: those that the program, the configuration and its local files declare and those that units make, each id once, and each rule that speaks for one unit held to it on the head (sections 13 to 15 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use declarations::{Declarations, Held, Refused, Resolved, Why};
use graph::{Atoms, Head};
use rules::Place;

use crate::Because;
use crate::check::Unjudged;

/// The rules of a check sorted out: those declared, by the program, the root
/// and the local files, and those that units make, each judged; those
/// judged on no graph, with why; and each rule that speaks for one unit held
/// to it, with the findings `outside` (15.5 of `docs/spec/rules.md`).
pub(super) type Scoped = (
    Vec<rules::Declaration>,
    Vec<rules::Declaration>,
    Vec<(rules::Declaration, String)>,
    Held,
);

/// Returns the rules of `declarations`, read from the file `file`, and of
/// `made`, what they make on the head whose atoms are `head`, sorted out as
/// [`Scoped`] says.
///
/// # Errors
///
/// As [`ids_once`].
pub(super) fn scoped(
    head: &Atoms<'_, Head>,
    declarations: &Declarations,
    made: &Resolved,
    file: Option<&str>,
) -> Result<Scoped, Unjudged> {
    let declared = declarations
        .judged()
        .into_iter()
        .chain(made.declared.clone());
    let declared: Vec<_> = declared.collect();
    let mut refused = ids_once(&declared, made, file)?;
    let speaking: Vec<_> = made.rules.iter().chain(&made.declared).cloned().collect();
    let scope = declarations::within(head, &made.within, &speaking);
    let outside = scope.refused.iter().map(|(rule, _)| rule.rule.id.as_str());
    let outside: BTreeSet<&str> = outside.collect();
    let kept = |rules: &[rules::Declaration]| -> Vec<rules::Declaration> {
        let kept = rules
            .iter()
            .filter(|rule| !outside.contains(rule.rule.id.as_str()));
        kept.cloned().collect()
    };
    let (rules, made_rules) = (kept(&declared), kept(&made.rules));
    refused.extend(scope.refused.iter().cloned());
    Ok((rules, made_rules, refused, scope))
}

/// Returns the rules of units that share a name, judged on no graph, each
/// once (see [`once_each`]), and refuses a configuration two of whose rules
/// have one id, of `declared`, the rules that it declares and the default
/// rules, and of `made`, those that its units and their templates make and
/// those refused: a record carries each rule's id once (6.1 of
/// `docs/spec/record.md`), as two declared rules never share one. Two units
/// of other names make one id where a name holds a `/`, a layer is a path
/// or a template's rule has the name of another unit's structural rule, as
/// `x/layers` beside the layer `reads` of `x`, whether one table makes both
/// or two do.
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`] at the later line of the two, which
/// names the id and both lines.
fn ids_once(
    declared: &[rules::Declaration],
    made: &Resolved,
    file: Option<&str>,
) -> Result<Vec<(rules::Declaration, String)>, Unjudged> {
    let kept = once_each(&made.refused);
    let refused = kept.iter().map(|(rule, _)| rule);
    let root = file.unwrap_or_default();
    let mut seen: BTreeMap<&str, Option<&Place>> = BTreeMap::new();
    for rule in declared.iter().chain(&made.rules).chain(refused) {
        let place = rule.place.as_ref();
        let Some(other) = seen.insert(&rule.rule.id, place) else {
            continue;
        };
        // Of two places, the later is the one of a local file, beneath the
        // top, else the one of the later line.
        let order = |place: Option<&Place>| place.map(|place| (place.file != root, place.line));
        let (first, second) = if order(other) <= order(place) {
            (other, place)
        } else {
            (place, other)
        };
        let at = |place: Option<&Place>| {
            place.map_or_else(
                || "the program".to_owned(),
                |place| {
                    if place.file == root {
                        format!("line {}", place.line)
                    } else {
                        format!("line {} of `{}`", place.line, place.file)
                    }
                },
            )
        };
        let local = [first, second]
            .into_iter()
            .any(|place| place.is_some_and(|place| place.file != root));
        let spelled = if local {
            "two units' names, with a layer's path, a template's rule or a local file's rule after one of them, spell it alike"
        } else {
            "two units' names, with a layer's path or a template's rule after one of them, spell it alike"
        };
        let why = Why::words("The rule id `")
            .quoting(&rule.rule.id)
            .then(&format!(
                "` is made twice, at {} and at {}: {spelled}. Give one of the units another name, with the `name` of its `[[units]]` or, where one `match` makes both, with a `[[units]]` for each; or give the layer or the rule another name.",
                at(first),
                at(second)
            ));
        return Err(Unjudged::InvalidConfiguration {
            file: second.map_or(root, |place| place.file.as_str()).to_owned(),
            line: second.map(|place| place.line),
            why: Because::of(why),
        });
    }
    Ok(kept)
}

/// Returns `refused`, the rules judged on no graph with why, each id of
/// each unit's name once: units that share a name make each of their
/// rules alike, and the record carries a rule's id once (6.1 of
/// `docs/spec/record.md`); rules of one id that units of other names make
/// are each kept, so that [`ids_once`] refuses them. Of those of one id and
/// one unit's name, the first by mode, words and place is kept, whatever
/// the order of the `[[units]]`.
fn once_each(refused: &[Refused]) -> Vec<(rules::Declaration, String)> {
    let mut kept: Vec<&Refused> = refused.iter().collect();
    let key = |refused: &&Refused| {
        let declared = &refused.declaration;
        (
            declared.rule.id.clone(),
            refused.unit.clone(),
            declared.mode,
            declared.why.clone(),
            declared.fix.clone(),
            declared.place.clone(),
        )
    };
    kept.sort_by_key(key);
    kept.dedup_by(|one, other| {
        one.declaration.rule.id == other.declaration.rule.id && one.unit == other.unit
    });
    kept.into_iter()
        .map(|refused| (refused.declaration.clone(), refused.why.clone()))
        .collect()
}
