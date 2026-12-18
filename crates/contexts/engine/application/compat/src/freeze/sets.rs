// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's set read as a contract writes it: a union of paths, globs and external packages as the modules, the module expressions and the external packages that they name; an `except` within it read for what it takes out of them, which a contract's own reading leaves out or does not; and anything else as what has no flat form, with why.

use std::collections::BTreeSet;

use graph::{Outline, Selector};

use super::names::{Names, covers};

/// A set read as a contract writes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Modules {
    /// The modules and module expressions, each once, in their order of
    /// names.
    pub(super) names: BTreeSet<String>,
    /// The external packages, by their dotted names.
    pub(super) external: BTreeSet<String>,
    /// Whether one of its paths is a package's own file alone, which a
    /// contract writes as the module without its descendants.
    pub(super) own: bool,
    /// The modules that an `except` takes out of what the rest names, which
    /// a contract's module expressions cannot take out.
    pub(super) taken: BTreeSet<String>,
}

impl Modules {
    /// Returns every module and package that it names, each once, in their
    /// order of names, the external packages among them.
    pub(super) fn all(&self) -> BTreeSet<String> {
        self.names.union(&self.external).cloned().collect()
    }

    /// Adds what `other` names.
    fn extend(&mut self, other: Self) {
        self.names.extend(other.names);
        self.external.extend(other.external);
        self.own |= other.own;
        self.taken.extend(other.taken);
    }
}

/// Returns `selector` read on `names` as a contract writes it.
///
/// # Errors
///
/// Why it has no flat form: a path that names no module, a glob that no
/// module expression writes, or a part that is no path, glob, external
/// package, union or `except`, by its text.
pub(super) fn read(names: &Names, selector: &Selector) -> Result<Modules, String> {
    match selector.outline() {
        Outline::Path(path) => {
            let module = names.named(path).ok_or_else(|| {
                format!(
                    "`{}` names no module that a contract can write",
                    Selector::written_path(path)
                )
            })?;
            Ok(Modules {
                names: BTreeSet::from([module.module]),
                own: module.own,
                ..Modules::default()
            })
        }
        Outline::External(name) => Ok(Modules {
            external: BTreeSet::from([name.to_owned()]),
            ..Modules::default()
        }),
        Outline::Union(operands) => {
            let mut read_all = Modules::default();
            for operand in &operands {
                read_all.extend(read(names, operand)?);
            }
            Ok(read_all)
        }
        Outline::Except(kept, taken) => {
            let mut held = read(names, &kept)?;
            let out = taken_out(names, &taken)?;
            let within = |module: &String| {
                held.names.iter().any(|name| covers(name, module)) || held.external.contains(module)
            };
            let taken: BTreeSet<String> = out.into_iter().filter(|module| within(module)).collect();
            held.taken.extend(taken);
            Ok(held)
        }
        Outline::Unit(_) | Outline::Member | Outline::Siblings | Outline::Other => Err(format!(
            "`{selector}` is no union of paths, globs and external packages, which alone a contract writes"
        )),
    }
}

/// Returns the modules that `selector`, the second side of an `except`,
/// takes out: of a path that names no module none, since a contract names
/// no such file.
///
/// # Errors
///
/// As [`read`], save that a path that names no module is passed over.
fn taken_out(names: &Names, selector: &Selector) -> Result<BTreeSet<String>, String> {
    match selector.outline() {
        Outline::Path(path) => Ok(names
            .named(path)
            .map(|named| named.module)
            .into_iter()
            .collect()),
        Outline::Union(operands) => {
            let mut out = BTreeSet::new();
            for operand in &operands {
                out.extend(taken_out(names, operand)?);
            }
            Ok(out)
        }
        Outline::External(_)
        | Outline::Except(..)
        | Outline::Unit(_)
        | Outline::Member
        | Outline::Siblings
        | Outline::Other => read(names, selector).map(|modules| modules.all()),
    }
}
