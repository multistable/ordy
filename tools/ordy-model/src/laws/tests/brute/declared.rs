// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a rule's declaration matches nothing, read a second time from the page's two definitions (1.23 and 1.24 of the rules page).

use crate::graph::Graph;
use crate::rules::{Declared, Form, Rule, Subject, Universe, Unmatched};

use super::super::sets::{Sign, an_atom_names, naming, patterns, standing};
use super::spelled::{globbed, stands};
use super::universe;

/// Returns what of the declaration of `rule` matches nothing on `graph`,
/// from the page's two definitions: each path of its sets at which the
/// graph has no file, and each unit of them that holds no file there,
/// whatever the rule's universe (1.23); and the rule, where it has a
/// subject whose set holds, at the places of its own sign, a path, a unit
/// or a kind and no external package or missing names, and no file of its
/// universe is named by a path, a unit or a kind at one of those places
/// (1.24).
pub(super) fn unmatched(rule: &Rule, graph: &Graph) -> Declared {
    let (subject, other) = match &rule.form {
        Form::Forbid { subject, to, .. } => (Some(subject), Some(to)),
        Form::Acyclic { subject, .. } => (Some(subject), None),
        Form::Bound { subject, count, .. } => (subject.as_ref(), Some(count)),
    };
    let mut held: Vec<Unmatched> = match &rule.universe {
        Universe::Named(set) => naming(set),
        Universe::Sources | Universe::WithTests => Vec::new(),
    };
    held.extend(
        subject
            .into_iter()
            .flat_map(|subject| patterns(&subject.set)),
    );
    held.extend(other.into_iter().flat_map(patterns));
    if let Form::Forbid {
        avoiding: Some(set),
        ..
    }
    | Form::Acyclic {
        avoiding: Some(set),
        ..
    } = &rule.form
    {
        held.extend(patterns(set));
    }
    let nothing = |pattern: &Unmatched| match pattern {
        Unmatched::Path(path) => !graph.files().iter().any(|file| stands(path, file)),
        Unmatched::Unit(name) => !graph
            .units()
            .iter()
            .any(|unit| globbed(name, &unit.name) && !unit.files.is_empty()),
        Unmatched::Rule => false,
    };
    let mut found: Declared = held.into_iter().filter(nothing).collect();
    let named = |subject: &Subject| {
        universe(rule, graph)
            .iter()
            .any(|file| an_atom_names(&subject.set, Sign::Own, graph, file))
    };
    if subject.is_some_and(|subject| {
        standing(&subject.set, Sign::Own) == (true, false) && !named(subject)
    }) {
        found.insert(Unmatched::Rule);
    }
    found
}
