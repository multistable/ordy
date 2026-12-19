// SPDX-License-Identifier: MIT OR Apache-2.0
//! The imports that grimp nominates to break the cycles among a package's children, or among packages named (7.15 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use super::{ModuleGraph, Unqueried};
use crate::nominate::Imports;

impl ModuleGraph {
    /// Returns the imports that grimp nominates to break the cycles among
    /// the children of `package`, or, where `additional` names packages,
    /// among `package` and those, each with every module below it: one
    /// pair of importer and imported module for each, in their order.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold a package named,
    /// and [`Unqueried::Shared`] where one named is below another.
    pub fn cycle_breakers(
        &self,
        package: &str,
        additional: &[String],
    ) -> Result<Vec<(String, String)>, Unqueried> {
        self.held(package)?;
        for one in additional {
            self.held(one)?;
        }
        let nodes: Vec<String> = if additional.is_empty() {
            self.children(package)
                .unwrap_or_default()
                .into_iter()
                .map(str::to_owned)
                .collect()
        } else {
            let named: BTreeSet<&str> = std::iter::once(package)
                .chain(additional.iter().map(String::as_str))
                .collect();
            if named
                .iter()
                .any(|node| self.below(node).any(|below| named.contains(below)))
            {
                return Err(Unqueried::Shared);
            }
            named.into_iter().map(str::to_owned).collect()
        };
        let pairs = self
            .imports
            .iter()
            .flat_map(|(from, to)| to.iter().map(|one| (from.clone(), one.clone())));
        Ok(Imports::listed(pairs.collect()).breakers(&nodes))
    }
}
