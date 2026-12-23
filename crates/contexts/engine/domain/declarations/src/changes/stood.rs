// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stood in a tree of the base, its declarations resolved on its paths as a head's are, and the additions of a change that it decides (3.12 of `docs/spec/check.md`).

use std::collections::BTreeSet;

use super::{Added, Altered, Part, RuleChange, RuleFiles};
use crate::aside::Aside;
use crate::resolve::{Resolved, resolve};

/// What stood in a tree of the base: the ids of the rules that a check
/// judges there, the default rules that it does not decline among them,
/// and the names of its units, its declarations resolved on its paths as a
/// head's are (section 13 of `docs/spec/rules.md`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stood {
    /// The ids of its rules.
    rules: BTreeSet<String>,
    /// The names of its units.
    units: BTreeSet<String>,
}

/// An addition whose listing what stood in the base decides.
#[derive(Clone, Copy, Debug)]
pub(super) enum Decided<'c> {
    /// An exception or an accept, listed where the rule that it names stood.
    Aside(&'c Aside),
    /// A grant or `open` of the local file at this path, listed where its
    /// unit stood.
    Local(&'c str),
}

impl Stood {
    /// Returns what stood in a tree whose rule files are `files` and whose
    /// files are at `paths`, from its top.
    #[must_use]
    pub fn on(files: &RuleFiles, paths: &[&str]) -> Self {
        let declarations = &files.declarations;
        let resolved = resolve(declarations, paths);
        let refused = resolved.refused.iter().map(|refused| &refused.declaration);
        let rules = declarations
            .judged()
            .iter()
            .chain(&resolved.rules)
            .chain(&resolved.declared)
            .chain(refused)
            .map(|declaration| declaration.rule.id.clone())
            .collect();
        let units = resolved.units.into_iter().map(|unit| unit.name).collect();
        Self { rules, units }
    }

    /// Returns whether the addition `decided` loosens what stood: of an
    /// exception or an accept, whether the rule that it names, as the
    /// head's declarations resolved, `made`, place it, stood; of a local
    /// file's grant, whether a unit whose folder holds the file on the head
    /// stood. One that the head did not place is listed.
    pub(super) fn loosened(&self, decided: Decided<'_>, made: &Resolved) -> bool {
        match decided {
            Decided::Aside(aside) => made
                .asides
                .iter()
                .find(|placed| placed.aside == *aside)
                .is_none_or(|placed| self.rules.contains(&placed.named)),
            Decided::Local(file) => made
                .locals
                .iter()
                .find(|local| local.file == file)
                .is_none_or(|local| local.units.iter().any(|unit| self.units.contains(unit))),
        }
    }
}

/// Returns the addition that `change` is where what stood in the base
/// decides its listing: an exception or an accept, and a local file's grant
/// or `open`. A `[[units]]`'s grant and a template's are compared only
/// where the base declares the same table, so its documents decide them.
pub(super) const fn decided(change: &RuleChange) -> Option<Decided<'_>> {
    match &change.altered {
        Altered::Added(Added::Aside(aside)) => Some(Decided::Aside(aside)),
        Altered::Added(Added::Grant { .. } | Added::Open) => match &change.of {
            Part::Local(file) => Some(Decided::Local(file.as_str())),
            Part::Top
            | Part::Rule(_)
            | Part::Units
            | Part::Template(_)
            | Part::TemplateRule(..)
            | Part::LocalRule(..) => None,
        },
        Altered::Removed | Altered::Changed(_) | Altered::Declined => None,
    }
}
