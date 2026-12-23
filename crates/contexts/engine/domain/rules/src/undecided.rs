// SPDX-License-Identifier: MIT OR Apache-2.0
//! The missing imports that a rule leaves undecided: those of the files of its subject, in its universe, that write no missing name, each with why (3.4 of `docs/spec/record.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Declared, Graph, Role};

use crate::judge::{Reading, universe_files};
use crate::rule::{Form, Rule};

/// The missing imports that a rule leaves undecided, each import of a file,
/// by its file and its name, counted once in `total` and under each reason
/// that holds of it at some hop word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Undecided {
    /// How many imports are left undecided.
    pub total: usize,
    /// How many have a file on their way that reaches a file that installs
    /// names (2.62 of `docs/spec/graph.md`).
    pub installed: usize,
    /// How many are caught (2.60 there).
    pub caught: usize,
    /// How many are looked up in a module (2.61 there).
    pub in_a_module: usize,
    /// How many the tree declares an extension module (2.90 there).
    pub extension_module: usize,
    /// How many are written by a file that has no module name (1.10 there).
    pub no_module_name: usize,
}

/// Why one import writes no missing name, at any of its hop words.
#[derive(Clone, Copy, Debug, Default)]
struct Reasons {
    /// Whether a file on its way reaches one that installs names.
    installed: bool,
    /// Whether it is caught.
    caught: bool,
    /// Whether it is looked up in a module.
    in_a_module: bool,
    /// What the tree declares it.
    declared: Declared,
}

/// Returns the missing imports that `rule` leaves undecided on `graph`,
/// where its second set holds missing names: each import, by its file and
/// its name, of a file of the rule's subject in its universe, that writes
/// no missing name at any hop word, with each reason that holds of it at
/// one; none for a rule whose second set holds none, or whose subject names
/// the member in hand.
#[must_use]
pub fn undecided<R: Role>(graph: &Graph<'_, R>, rule: &Rule) -> Option<Undecided> {
    let Form::Forbid { subject, to, .. } = &rule.form else {
        return None;
    };
    if !to.holds_missing() {
        return None;
    }
    let universe = graph::Set::of_files(universe_files(graph, &rule.universe), []);
    let signs = Reading::Strict.signs(&rule.followed);
    let members = subject.set.set_within(graph, signs, None, &universe).ok()?;
    let mut counted = Undecided::default();
    for file in members.files(graph) {
        let named = graph.module(file).is_some();
        let mut imports: BTreeMap<&str, Reasons> = BTreeMap::new();
        // The imports that write a missing name at some hop word.
        let mut writing: BTreeSet<&str> = BTreeSet::new();
        for missing in graph.missing_from(file) {
            let fails = graph.missing_fails(missing).unwrap_or_default();
            let writes = !fails.caught && !fails.in_a_module && !fails.installed;
            if named && writes && fails.declared == Declared::Nothing {
                writing.insert(missing.name);
            }
            let reasons = imports.entry(missing.name).or_default();
            reasons.installed |= fails.installed;
            reasons.caught |= fails.caught;
            reasons.in_a_module |= fails.in_a_module;
            if let Declared::ExtensionModule = fails.declared {
                reasons.declared = fails.declared;
            }
        }
        let left = imports
            .iter()
            .filter(|(name, _)| !writing.contains(*name))
            .map(|(_, reasons)| reasons);
        for reasons in left {
            counted.total += 1;
            counted.installed += usize::from(reasons.installed);
            counted.caught += usize::from(reasons.caught);
            counted.in_a_module += usize::from(reasons.in_a_module);
            counted.extension_module += match reasons.declared {
                Declared::Nothing => 0,
                Declared::ExtensionModule => 1,
            };
            counted.no_module_name += usize::from(!named);
        }
    }
    Some(counted)
}

#[cfg(test)]
mod tests;
