// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stood in a tree of the base, its declarations resolved on its paths as a head's are, each unit of the head paired with those of the base that hold its files there, and the additions of a change that it decides (3.12 of `docs/spec/check.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::{Added, Altered, Part, RuleChange, RuleFiles};
use crate::aside::Aside;
use crate::resolve::{Resolved, resolve};

/// The units of the head on a tree of the base, as 13.1 of
/// `docs/spec/rules.md` carries them there: each by its name, with the
/// paths of the files of the base that it holds.
pub type Carried<'c> = [(&'c str, Vec<&'c str>)];

/// What stood in a tree of the base: the ids of the rules that a check
/// judges there, the default rules that it does not decline among them,
/// the names of its units, its declarations resolved on its paths as a
/// head's are (section 13 of `docs/spec/rules.md`), and of each unit of the
/// head, the units of the base that hold a file that it holds there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stood {
    /// The ids of its rules.
    rules: BTreeSet<String>,
    /// The names of its units.
    units: BTreeSet<String>,
    /// Of each unit of the head that holds a file of one of its units
    /// there, the names of those units.
    paired: BTreeMap<String, BTreeSet<String>>,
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
    /// files are at `paths`, from its top, where the head's units are
    /// `carried`.
    #[must_use]
    pub fn on(files: &RuleFiles, paths: &[&str], carried: &Carried<'_>) -> Self {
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
        let mut holding: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for unit in &resolved.units {
            for path in unit.files.iter().filter_map(|at| paths.get(*at)) {
                holding.entry(path).or_default().push(&unit.name);
            }
        }
        let paired = carried
            .iter()
            .map(|(name, files)| {
                let held = files.iter().filter_map(|path| holding.get(path)).flatten();
                (
                    (*name).to_owned(),
                    held.map(|unit| (*unit).to_owned()).collect(),
                )
            })
            .filter(|(_, held): &(String, BTreeSet<String>)| !held.is_empty())
            .collect();
        let units = resolved.units.into_iter().map(|unit| unit.name).collect();
        Self {
            rules,
            units,
            paired,
        }
    }

    /// Returns whether the addition `decided` loosens what stood: of an
    /// exception or an accept, whether the rule that it names, as the
    /// head's declarations resolved, `made`, place it, stood, of its unit
    /// under the name of each unit of the base that the unit is paired
    /// with; of a local file's grant, whether a unit whose folder holds the
    /// file on the head stood, by its name or paired. One that the head did
    /// not place is listed.
    pub(super) fn loosened(&self, decided: Decided<'_>, made: &Resolved) -> bool {
        match decided {
            Decided::Aside(aside) => made
                .asides
                .iter()
                .find(|placed| placed.aside == *aside)
                .is_none_or(|placed| self.rule(&placed.named)),
            Decided::Local(file) => made
                .locals
                .iter()
                .find(|local| local.file == file)
                .is_none_or(|local| local.units.iter().any(|unit| self.unit(unit))),
        }
    }

    /// Returns whether the unit of the head named `name` stood: a unit of
    /// that name, or one that it is paired with.
    fn unit(&self, name: &str) -> bool {
        self.units.contains(name) || self.paired.contains_key(name)
    }

    /// Returns whether the rule of the head whose id is `id` stood: a rule
    /// of that id, or, of a rule of a unit of the head, `<unit>/` and the
    /// rest, the rule of the rest of a unit that the unit is paired with.
    fn rule(&self, id: &str) -> bool {
        self.rules.contains(id)
            || self.paired.iter().any(|(unit, pairs)| {
                let rest = id
                    .strip_prefix(unit.as_str())
                    .and_then(|rest| rest.strip_prefix('/'));
                rest.is_some_and(|rest| {
                    pairs
                        .iter()
                        .any(|pair| self.rules.contains(&format!("{pair}/{rest}")))
                })
            })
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
