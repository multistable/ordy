// SPDX-License-Identifier: MIT OR Apache-2.0
//! Rules whose subject holds an external package or missing names at either sign, beside its paths, units and kinds (1.24 of `docs/spec/rules.md`).

use crate::rules::{Form, Rule};
use crate::selector::Selector;

use super::{Graph, OUTSIDE, Random, rule};

/// Returns a rule of [`rule`] whose subject, where it has one, is given once
/// in two, at either sign, a package of those that [`super::graph`] draws or
/// `ext:absent`, or, once in eight of those, missing names: the package
/// joined to the subject, the subject less it, it less the subject, their intersection, the importers
/// of the package joined to the subject, those importers less the subject,
/// or the subject less them, each as likely.
#[must_use]
pub fn beside_outside(random: &mut Random, graph: &Graph) -> Rule {
    let mut rule = rule(random, graph);
    if random.one_in(2) {
        return rule;
    }
    let package = if random.one_in(8) {
        Selector::missing(None)
    } else {
        Selector::external(random.pick(&OUTSIDE).copied().unwrap_or_default())
    };
    let choice = random.below(7);
    let (Form::Forbid { subject, .. }
    | Form::Acyclic { subject, .. }
    | Form::Bound {
        subject: Some(subject),
        ..
    }) = &mut rule.form
    else {
        return rule;
    };
    let set = subject.set.clone();
    subject.set = match choice {
        0 => Selector::union(set, package),
        1 => Selector::difference(set, package),
        2 => Selector::difference(package, set),
        3 => Selector::intersection(set, package),
        4 => Selector::union(Selector::importers(package), set),
        5 => Selector::difference(Selector::importers(package), set),
        _ => Selector::difference(set, Selector::importers(package)),
    };
    rule
}
