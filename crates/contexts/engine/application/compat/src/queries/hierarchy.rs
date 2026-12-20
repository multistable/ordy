// SPDX-License-Identifier: MIT OR Apache-2.0
//! The modules of the module graph, those that a module expression matches and what stands below each, its count of imports, and the ends that a query of two modules names (7.4, 7.5, 7.7 and 7.18 of `docs/spec/compat.md`).

use std::collections::BTreeSet;
use std::sync::LazyLock;

use graph::Node;
use regex::Regex;

use super::{ModuleGraph, Unqueried};
use crate::modules::Scope;
use crate::modules::names::Names;

/// grimp 3.20's pattern of a module expression, as grimp's own Rust writes
/// it: parts of word characters, `*` or `**`, joined by `.`.
const FORM: &str = r"^(\w+|\*{1,2})(\.(\w+|\*{1,2}))*$";

/// [`FORM`], compiled once by the engine that grimp runs it on, `regex`,
/// so that a word character is grimp's: one that Unicode classes as
/// alphabetic, a mark, a decimal digit, a connector punctuation or a join
/// control; none where it does not compile, which no build gives.
static PATTERN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(FORM).ok());

/// Returns whether `expression` is a module expression as grimp 3.20
/// writes one: of [`FORM`], with neither `*` nor `**` beside `**`.
fn written(expression: &str) -> bool {
    let parts = || expression.split('.');
    PATTERN
        .as_ref()
        .is_some_and(|pattern| pattern.is_match(expression))
        && !parts()
            .zip(parts().skip(1))
            .any(|pair| matches!(pair, ("*" | "**", "**") | ("**", "*")))
}

impl ModuleGraph {
    /// Returns the modules, squashed ones among them, in the order of
    /// their names.
    #[must_use]
    pub fn modules(&self) -> Vec<&str> {
        self.nodes.keys().map(String::as_str).collect()
    }

    /// Returns whether the module `name` is squashed; none where the graph
    /// does not hold it.
    #[must_use]
    pub fn squashed(&self, name: &str) -> Option<bool> {
        self.nodes
            .get(name)
            .map(|node| matches!(node, Node::External(_)))
    }

    /// Returns the modules, squashed ones among them, whose names match the
    /// module expression `expression`, in the order of their names: a part
    /// `*` matches one part, `**` one part or more, and any other part
    /// itself.
    ///
    /// # Errors
    ///
    /// [`Unqueried::InvalidExpression`] where `expression` is of another
    /// form than grimp's.
    pub fn matching(&self, expression: &str) -> Result<Vec<String>, Unqueried> {
        if !written(expression) {
            return Err(Unqueried::InvalidExpression(expression.to_owned()));
        }
        let names = Names::of(self.nodes.keys().cloned());
        let pattern: Vec<&str> = expression.split('.').collect();
        Ok(names
            .matching(&pattern)
            .into_iter()
            .filter_map(|place| names.get(place).map(str::to_owned))
            .collect())
    }

    /// Returns `Ok` where the graph holds the module `name`.
    pub(super) fn held(&self, name: &str) -> Result<(), Unqueried> {
        if self.nodes.contains_key(name) {
            Ok(())
        } else {
            Err(Unqueried::Absent(name.to_owned()))
        }
    }

    /// Returns the modules below `name`, in the order of their names.
    pub(super) fn below<'s>(&'s self, name: &str) -> impl Iterator<Item = &'s str> + use<'s> {
        // `/` is the character after `.`, so the range holds the names that
        // `name.` opens, and no other.
        let range = (format!("{name}."), format!("{name}/"));
        self.nodes
            .range(range.0..range.1)
            .map(|(held, _)| held.as_str())
    }

    /// Returns every module below the module `name`, which is no squashed
    /// one.
    fn under(&self, name: &str) -> Result<Vec<&str>, Unqueried> {
        self.held(name)?;
        if self.squashed(name) == Some(true) {
            return Err(Unqueried::Squashed(name.to_owned()));
        }
        Ok(self.below(name).collect())
    }

    /// Returns the modules one part below the module `name`, in the order
    /// of their names.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module, and
    /// [`Unqueried::Squashed`] where it is squashed.
    pub fn children(&self, name: &str) -> Result<Vec<&str>, Unqueried> {
        let depth = name.split('.').count() + 1;
        let mut below = self.under(name)?;
        below.retain(|held| held.split('.').count() == depth);
        Ok(below)
    }

    /// Returns every module below the module `name`, in the order of their
    /// names.
    ///
    /// # Errors
    ///
    /// As [`ModuleGraph::children`].
    pub fn descendants(&self, name: &str) -> Result<Vec<&str>, Unqueried> {
        self.under(name)
    }

    /// Returns how many pairs of modules an import joins.
    #[must_use]
    pub fn count_imports(&self) -> usize {
        self.imports.values().map(BTreeSet::len).sum()
    }

    /// Returns the module `name`, and every module below it where `scope`
    /// is [`Scope::Package`].
    pub(super) fn with_descendants<'s>(
        &'s self,
        name: &str,
        scope: Scope,
    ) -> Result<BTreeSet<&'s str>, Unqueried> {
        let (own, _) = self
            .nodes
            .get_key_value(name)
            .ok_or_else(|| Unqueried::Absent(name.to_owned()))?;
        let mut modules = BTreeSet::from([own.as_str()]);
        if scope == Scope::Package {
            modules.extend(self.below(name));
        }
        Ok(modules)
    }

    /// Returns the two ends, the importing module `from` and the imported
    /// one `to`, each with the modules below it where `scope` is
    /// [`Scope::Package`].
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold one, and
    /// [`Unqueried::Shared`] where the two share a module.
    pub(super) fn ends<'s>(
        &'s self,
        (from, to): (&str, &str),
        scope: Scope,
    ) -> Result<(BTreeSet<&'s str>, BTreeSet<&'s str>), Unqueried> {
        let starts = self.with_descendants(from, scope)?;
        let finishes = self.with_descendants(to, scope)?;
        if starts.intersection(&finishes).next().is_some() {
            return Err(Unqueried::Shared);
        }
        Ok((starts, finishes))
    }
}
