// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a reading under given roots gives where it reads as Python does: from one recorded answer and its tree, the edges of the file asked and what its statement writes, by 2.17, 2.21 to 2.23, 2.25 to 2.27, 2.37 and 2.51 of `docs/spec/graph.md`.
//!
//! **Loaded.** Each file that Python holds for a prefix of the name asked
//! for, and the module that a `from` statement imports where Python holds
//! one, is the target of a certain edge of the file asked, the file named
//! and each package's file on the way alike (2.21, 2.22), save the file
//! asked itself (2.25); and no other edge leaves the file.
//!
//! **Fails.** `ModuleNotFoundError` names the dotted name down to the part
//! that Python did not find. Where each package above that part is a
//! namespace package, one that Python holds with no file or whose
//! `__init__.py` assigns to `__path__` as 2.37 reads it, the statement
//! names the external package of that dotted name (2.26); otherwise it
//! writes a missing import of the name that was looked up (2.27, 2.51).
//! `ImportError` with a `name_from` says that the module found gives no
//! such name: an external package where that module and each package above
//! it are namespace packages and its file makes no such name (2.21); else
//! nothing, where the module is a file, which the statement then names
//! (2.17); else a missing import (2.27). `ImportError` with no name is a
//! level that names nothing: a missing import by its dots (2.23, 2.27).
//!
//! Nothing here calls the lookup of `crate::written`: its types alone are
//! read.

use std::collections::BTreeSet;

use crate::written::{Imported, Origin};

use super::statement::by_its_dots;
use super::text::{Answer, Fails};
use super::tree::{Text, Tree};

/// What one file's statement gives, as Python's answer says it or as a
/// reading of the codebase does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gives {
    /// The file's module name, or none.
    pub module: Option<String>,
    /// The files that a certain edge of the file goes to.
    pub certain: BTreeSet<String>,
    /// The files that a possible edge of the file goes to: none in what
    /// Python says, which loads a file or does not.
    pub possible: BTreeSet<String>,
    /// The external packages that the file's statement names, each by its
    /// dotted name.
    pub external: BTreeSet<String>,
    /// The missing imports that it writes, each by its name.
    pub missing: BTreeSet<String>,
}

/// Returns whether what Python holds for a package, `held`, is a
/// namespace package of `tree`: no file, or an `__init__.py` that extends
/// its path.
pub(super) fn namespace(tree: &Tree, held: Option<&String>) -> bool {
    let Some(path) = held else {
        return true;
    };
    let extends = |text: &&Text| match text {
        Text::Path(assigned) => assigned.extends(),
        Text::Nothing | Text::Import(_) | Text::Binds(_) | Text::Defines(_) | Text::Two(..) => {
            false
        }
    };
    let statements = tree.text(path).map_or_default(Text::statements);
    path.ends_with("__init__.py") && statements.iter().any(extends)
}

/// Returns whether the file at `path` may make the name `name` at its top
/// level, as 2.24 says: it binds it, holds a star import, or binds
/// `__getattr__`.
fn makes(tree: &Tree, path: &str, name: &str) -> bool {
    let makes = |text: &&Text| match text {
        Text::Binds(bound) | Text::Defines(bound) => bound == name || bound == "__getattr__",
        Text::Import(Imported::Star { .. }) => true,
        Text::Import(Imported::Module { module }) => module.split('.').next() == Some(name),
        Text::Import(Imported::Name { name: bound, .. }) => bound == name,
        Text::Path(assigned) => assigned.beside() == Some(name),
        Text::Nothing | Text::Two(..) => false,
    };
    let statements = tree.text(path).map_or_default(Text::statements);
    statements.iter().any(makes)
}

/// Returns the dotted name that the statement `imported` of the file at
/// `file`, run as `module`, looks up: for a level, from the file's
/// package (2.23); none where the level names nothing.
fn looked_up(file: &str, imported: &Imported, module: Option<&str>) -> Option<String> {
    let (origin, name) = match imported {
        Imported::Module { module } => return Some(module.clone()),
        Imported::Name { origin, name } => (origin, Some(name.as_str())),
        Imported::Star { origin } => (origin, None),
    };
    let mut parts: Vec<&str> = match origin {
        Origin::Absolute { module } => module.split('.').collect(),
        Origin::Relative {
            level,
            module: after,
        } => {
            let mut package: Vec<&str> = module?.split('.').collect();
            if !file.ends_with("__init__.py") {
                package.pop();
            }
            let dropped = usize::try_from(level.get()).ok()?.checked_sub(1)?;
            let kept = package
                .len()
                .checked_sub(dropped)
                .filter(|kept| *kept > 0)?;
            package.truncate(kept);
            package.extend(
                after
                    .as_deref()
                    .into_iter()
                    .flat_map(|after| after.split('.')),
            );
            package
        }
    };
    parts.extend(name);
    Some(parts.join("."))
}

/// Returns what a reading of `tree` under the roots of an order gives for
/// the statement of `file` where it reads as Python does, from `answer`,
/// Python's answer on that order: the module's doc says how.
#[must_use]
pub fn expected(tree: &Tree, file: &str, answer: &Answer) -> Gives {
    let loaded = answer.loaded.iter().flatten();
    let mut reading = Gives {
        module: answer.module.clone(),
        certain: loaded.filter(|path| *path != file).cloned().collect(),
        possible: BTreeSet::new(),
        external: BTreeSet::new(),
        missing: BTreeSet::new(),
    };
    let Some(imported) = tree.statement(file) else {
        return reading;
    };
    let whole = looked_up(file, imported, answer.module.as_deref());
    let open = |packages: usize| {
        let above = answer.loaded.iter().take(packages);
        answer.loaded.len() >= packages
            && above.into_iter().all(|held| namespace(tree, held.as_ref()))
    };
    match &answer.fails {
        None => {}
        Some(Fails::Refused(_)) => reading.missing.extend(by_its_dots(imported)),
        Some(Fails::NoModule(name)) => {
            if open(name.split('.').count().saturating_sub(1)) {
                reading.external.insert(name.clone());
            } else {
                reading.missing.extend(whole);
            }
        }
        Some(Fails::NoName { from, name }) => {
            let packages = from.split('.').count();
            let held = answer.loaded.get(packages.saturating_sub(1));
            let file_of = held.and_then(Option::as_ref);
            let made = file_of.is_some_and(|path| makes(tree, path, name));
            if open(packages) && !made {
                reading.external.insert(format!("{from}.{name}"));
            } else if file_of.is_none() {
                reading.missing.insert(format!("{from}.{name}"));
            }
        }
    }
    reading
}
