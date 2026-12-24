// SPDX-License-Identifier: MIT OR Apache-2.0
//! What grimp 3.20 makes of a dotted name that an import statement names: a module of its table, an external package, or nothing (3.5 and 3.6 of `docs/spec/compat.md`).

use super::Table;
use graph::Role;

/// What a name that a statement names is to grimp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// A module of grimp's table, by its name.
    Module(String),
    /// An external package, by the name that grimp squashes it to.
    External(String),
    /// Nothing: grimp gives the statement no import.
    Nothing,
}

/// Returns the parts that the dotted names `one` and `other` share from
/// their start.
fn shared(one: &[&str], other: &[&str]) -> usize {
    one.iter().zip(other).take_while(|(a, b)| a == b).count()
}

/// What grimp reads a name on: its modules, the folders of its path, the
/// root packages, and whether external packages are read.
pub(crate) struct Reader<'table, R: Role> {
    /// grimp's modules.
    pub(crate) table: &'table Table<R>,
    /// The folders that stand for Python's path, the graph's roots.
    pub(crate) folders: &'table [String],
    /// The root packages.
    pub(crate) roots: &'table [String],
    /// Whether external packages are read.
    pub(crate) external: bool,
}

impl<R: Role> Reader<'_, R> {
    /// Returns what grimp makes of `name`: the name itself where grimp
    /// holds it, else the module above it where grimp holds that, else the
    /// name squashed as [`Reader::squashed`] says.
    pub(crate) fn resolved(&self, name: &str) -> Target {
        if name.is_empty() || name.starts_with('.') {
            return Target::Nothing;
        }
        if self.table.holds(name) {
            return Target::Module(name.to_owned());
        }
        if let Some((above, _)) = name.rsplit_once('.')
            && self.table.holds(above)
        {
            return Target::Module(above.to_owned());
        }
        let parts: Vec<&str> = name.split('.').collect();
        self.squashed(&parts)
    }

    /// Returns what grimp makes of a name that a statement takes from the
    /// module `module`, as `from a.b import c` takes `c` from `a.b`: the
    /// module where grimp holds it, else the name squashed as
    /// [`Reader::squashed`] says, the name taken standing below the module.
    /// An edge into a file keeps no statement, so an edge into a file that
    /// grimp does not hold is read so, in the commonest form.
    pub(crate) fn taken_from(&self, module: &str) -> Target {
        if self.table.holds(module) {
            return Target::Module(module.to_owned());
        }
        let mut parts: Vec<&str> = module.split('.').collect();
        parts.push("");
        self.squashed(&parts)
    }

    /// Returns what grimp makes of the name of `parts`, which grimp holds
    /// neither itself nor the module above it: nothing where external
    /// packages are left out; and where they are not, the name squashed:
    /// within a root package, to its first part, which is the root itself
    /// where the root is one part; outside, to its part past the parts that
    /// it shares with a dotted root, the deepest such, or else to its first
    /// part. A squashed name that stands above a root package is nothing,
    /// and so is one that holds an empty part; one that grimp holds is that
    /// module.
    fn squashed(&self, parts: &[&str]) -> Target {
        if !self.external {
            return Target::Nothing;
        }
        let rooted: Vec<Vec<&str>> = self
            .roots
            .iter()
            .map(|root| root.split('.').collect())
            .collect();
        let within = rooted.iter().any(|root| shared(root, parts) == root.len());
        let deepest = rooted
            .iter()
            .filter(|root| !within && root.len() > 1)
            .map(|root| shared(root, parts))
            .filter(|taken| *taken > 0 && *taken < parts.len())
            .max();
        let taken = deepest.map_or(1, |taken| taken + 1);
        let kept = parts.get(..taken).unwrap_or_default();
        let above = rooted
            .iter()
            .any(|root| root.len() > taken && shared(root, parts) >= taken);
        let squashed = kept.join(".");
        if above || kept.contains(&"") {
            Target::Nothing
        } else if self.table.holds(&squashed) {
            Target::Module(squashed)
        } else {
            Target::External(squashed)
        }
    }
}
