// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's set read as a contract writes it: a union of paths, globs and external packages as the modules, the module expressions and the external packages that they name; an `except` within it read for what it takes out of them, which a contract's own reading leaves out or does not; and anything else as what has no flat form, with why.

use std::collections::BTreeSet;

use graph::{Outline, Selector};

use super::names::{Named, Names, covers, expressed, names_alone};
use crate::modules::Scope;

/// A set read as a contract writes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Modules {
    /// The modules and module expressions, each once, in their order of
    /// names.
    pub(super) names: BTreeSet<String>,
    /// The external packages, by their dotted names.
    pub(super) external: BTreeSet<String>,
    /// Those that a path names too, each a root package of the file and no
    /// external one: a folder with no `__init__.py`, and what an installed
    /// package of its name holds beside it. Those of a whole set, as [`read`]
    /// returns it.
    pub(super) installed: BTreeSet<String>,
    /// Whether one of its paths is a package's own file alone, which a
    /// contract writes as the module without its descendants.
    pub(super) own: bool,
    /// The modules that an `except` takes out of what the rest names, which
    /// a contract's module expressions cannot take out, each one that
    /// import-linter reads.
    pub(super) taken: BTreeSet<String>,
}

impl Modules {
    /// Returns every module and package that it names, each once, in their
    /// order of names, the external packages among them.
    pub(super) fn all(&self) -> BTreeSet<String> {
        self.names.union(&self.external).cloned().collect()
    }

    /// Returns whether `module` is one that it names, or, where each stands
    /// for those below it, is below one.
    pub(super) fn holds(&self, module: &str) -> bool {
        self.names.iter().any(|name| {
            if self.own {
                names_alone(name, module)
            } else {
                covers(name, module)
            }
        })
    }

    /// Adds what `other` names.
    pub(super) fn extend(&mut self, other: Self) {
        self.names.extend(other.names);
        self.external.extend(other.external);
        self.own |= other.own;
        self.taken.extend(other.taken);
    }
}

/// How a selector's globs are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Globs {
    /// Each glob as the modules that it names at the head.
    AtHead,
    /// Each glob as its expression.
    AsWritten,
}

/// Returns `selector` read on `names` as a contract writes it.
///
/// # Errors
///
/// Why it has no flat form: a path that names no module, or a part that is
/// no path, glob, external package, union or `except`, by its text; or a set
/// that names nothing that a contract can write.
pub(super) fn read(names: &Names, selector: &Selector) -> Result<Modules, String> {
    let mut modules = reading(names, selector, Globs::AtHead)?;
    let held = &modules.names;
    modules.installed = modules.external.intersection(held).cloned().collect();
    modules.external.retain(|package| !held.contains(package));
    if modules.names.is_empty() && modules.external.is_empty() {
        return Err(unnamed(&selector.to_string()));
    }
    Ok(modules)
}

/// Returns why `set`, as it is written, has no flat form where it names
/// nothing that a contract can write.
fn unnamed(set: &str) -> String {
    format!("`{set}` names no module that a contract can write")
}

/// Returns `selector` read on `names` as a contract writes it: where
/// `globs` is [`Globs::AtHead`], each glob as what it names at the head, and a union of other
/// parts that keeps a glob as each part's expressions where, read whole,
/// they name on the head what the union does, and else as each part read
/// so; otherwise each glob as its expression. A union that keeps no glob
/// reads alike either way.
fn reading(names: &Names, selector: &Selector, globs: Globs) -> Result<Modules, String> {
    let exact = globs == Globs::AtHead;
    if exact && let Some(globbed) = globbed(names, selector, None) {
        return Ok(globbed);
    }
    match selector.outline() {
        Outline::Path(path) => read_path(names, path),
        Outline::External(name) => Ok(Modules {
            external: BTreeSet::from([name.to_owned()]),
            ..Modules::default()
        }),
        Outline::Union(operands) => {
            let joined = |globs: Globs| -> Result<Modules, String> {
                let mut read_all = Modules::default();
                for operand in &operands {
                    read_all.extend(reading(names, operand, globs)?);
                }
                Ok(read_all)
            };
            if exact
                && keeps_glob(selector)
                && let Ok(short) = joined(Globs::AsWritten)
                && exactly(names, selector, &short)
            {
                return Ok(short);
            }
            joined(globs)
        }
        Outline::Except(kept, taken) => {
            if exact && let Some(globbed) = globbed(names, &kept, Some(&taken)) {
                return Ok(globbed);
            }
            let mut held = reading(names, &kept, globs)?;
            let out = taken_out(names, &taken)?;
            let meets = |(module, scope): &(String, Scope)| {
                let takes_out = |one: &str| match scope {
                    Scope::Package => covers(module, one),
                    Scope::Module => names_alone(module, one),
                };
                let at_head = |name: &str| {
                    (name.contains('*') || module.contains('*'))
                        && names
                            .under(&[])
                            .any(|(_, one)| covers(name, one) && takes_out(one))
                };
                let mut kept = held.names.iter();
                held.external.contains(module)
                    || (names.matches(module)
                        && kept
                            .any(|name| covers(name, module) || takes_out(name) || at_head(name)))
            };
            let taken: BTreeSet<(String, Scope)> = out.into_iter().filter(meets).collect();
            held.taken
                .extend(taken.into_iter().map(|(module, _)| module));
            Ok(held)
        }
        Outline::Unit(_) | Outline::Member | Outline::Siblings | Outline::Other => Err(format!(
            "`{selector}` is no union of paths, globs and external packages, as each set of a contract is"
        )),
    }
}

/// Returns whether `selector` names the file at `file`, where it is a path,
/// a glob, an external package or a union of them; none where it is of
/// another form.
fn names_file(selector: &Selector, file: &str) -> Option<bool> {
    match selector.outline() {
        Outline::Path(_) => selector.names_path(file),
        Outline::External(_) => Some(false),
        Outline::Union(operands) => operands.iter().try_fold(false, |named, operand| {
            names_file(operand, file).map(|this| named || this)
        }),
        Outline::Except(kept, taken) => {
            Some(names_file(&kept, file)? && !names_file(&taken, file)?)
        }
        Outline::Unit(_) | Outline::Member | Outline::Siblings | Outline::Other => None,
    }
}

/// Returns the modules of the head's files that `selector` names and that
/// import-linter reads, in their order of names; none where it holds a form
/// whose files are not read here.
pub(super) fn named<'n>(names: &'n Names, selector: &Selector) -> BTreeSet<&'n str> {
    let mut paths = Vec::new();
    if kept_paths(selector, &mut paths).is_none() {
        return BTreeSet::new();
    }
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    names
        .under(&paths)
        .filter(|(file, _)| names_file(selector, file) == Some(true))
        .map(|(_, module)| module)
        .collect()
}

/// Adds to `paths` the paths and globs of `selector` that name what it
/// keeps: none where it holds a form that names no path.
pub(super) fn kept_paths(selector: &Selector, paths: &mut Vec<String>) -> Option<()> {
    match selector.outline() {
        Outline::Path(path) => paths.push(path.to_owned()),
        Outline::External(_) => {}
        Outline::Union(operands) => {
            for operand in &operands {
                kept_paths(operand, paths)?;
            }
        }
        Outline::Except(kept, _) => kept_paths(&kept, paths)?,
        Outline::Unit(_) | Outline::Member | Outline::Siblings | Outline::Other => return None,
    }
    Some(())
}

/// Returns whether `selector` keeps what a glob names, so that its parts
/// read alone may be written otherwise than they are read together.
pub(super) fn keeps_glob(selector: &Selector) -> bool {
    let mut paths = Vec::new();
    kept_paths(selector, &mut paths).is_some() && paths.iter().any(|path| path.contains('*'))
}

/// Returns whether `modules`, read of `selector`, name on the head the
/// modules of the files that `selector` names and no other; not where it
/// holds a form whose files are not read here.
fn exactly(names: &Names, selector: &Selector, modules: &Modules) -> bool {
    let mut paths = Vec::new();
    if kept_paths(selector, &mut paths).is_none() {
        return false;
    }
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let (mut asked, mut covered) = (BTreeSet::new(), BTreeSet::new());
    for (file, module) in names.under(&paths) {
        match names_file(selector, file) {
            Some(true) => {
                asked.insert(module);
            }
            Some(false) => {}
            None => return false,
        }
        if modules.holds(module) && !modules.taken.iter().any(|out| covers(out, module)) {
            covered.insert(module);
        }
    }
    asked == covered
}

/// Returns the paths and globs of `selector`, and its external packages,
/// where it is a path, a glob, an external package or a union of them;
/// none where it holds another form.
fn parts(
    selector: &Selector,
    (paths, external): (&mut Vec<String>, &mut Vec<String>),
) -> Option<()> {
    match selector.outline() {
        Outline::Path(path) => paths.push(path.to_owned()),
        Outline::External(name) => external.push(name.to_owned()),
        Outline::Union(operands) => {
            for operand in &operands {
                parts(operand, (&mut *paths, &mut *external))?;
            }
        }
        Outline::Except(..)
        | Outline::Unit(_)
        | Outline::Member
        | Outline::Siblings
        | Outline::Other => return None,
    }
    Some(())
}

/// Returns what `kept`, paths, globs and external packages of which one is
/// a glob at least, names less what `taken` names, as [`Names::globbed`]
/// writes it, so that what is taken out is written exactly where it can
/// be; none where `kept` or `taken` is of another form, or `kept` names no
/// file.
fn globbed(names: &Names, kept: &Selector, taken: Option<&Selector>) -> Option<Modules> {
    let (mut paths, mut external) = (Vec::new(), Vec::new());
    parts(kept, (&mut paths, &mut external))?;
    if let Some(taken) = taken {
        names_file(taken, "")?;
    }
    if !paths.iter().any(|path| path.contains('*')) {
        return None;
    }
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let globbed = names.globbed((&paths, taken.is_some()), |file| {
        names_file(kept, file) == Some(true)
            && taken.is_none_or(|taken| names_file(taken, file) != Some(true))
    })?;
    Some(Modules {
        names: globbed.modules,
        external: external.into_iter().collect(),
        own: globbed.own,
        taken: globbed.taken,
        ..Modules::default()
    })
}

/// Returns what the path `path` names, as a contract writes it: the module
/// of a path, or the module expression of a glob. Nothing for a glob that no
/// expression writes: it is read so only where it names nothing at the head,
/// or where what its set names is then held to what is read of it.
///
/// # Errors
///
/// Where a path names no module that a contract can write.
fn read_path(names: &Names, path: &str) -> Result<Modules, String> {
    let written = |named: &Named| !named.module.contains('*') || expressed(&named.module);
    let Some(module) = names.named(path).filter(written) else {
        return if path.contains('*') {
            Ok(Modules::default())
        } else {
            Err(unnamed(&Selector::written_path(path)))
        };
    };
    Ok(Modules {
        names: BTreeSet::from([module.module]),
        own: module.own,
        ..Modules::default()
    })
}

/// Returns the modules that `selector`, the second side of an `except`,
/// takes out, each with how much it stands for: of a path that names no
/// module none, since a contract names no such file.
///
/// # Errors
///
/// As [`read`], save that a path that names no module is passed over.
fn taken_out(names: &Names, selector: &Selector) -> Result<Vec<(String, Scope)>, String> {
    let scope = |own| if own { Scope::Module } else { Scope::Package };
    match selector.outline() {
        Outline::Path(path) if !path.contains('*') => Ok(names
            .named(path)
            .map(|named| (named.module, scope(named.own)))
            .into_iter()
            .collect()),
        Outline::Union(operands) => {
            let mut out = Vec::new();
            for operand in &operands {
                out.extend(taken_out(names, operand)?);
            }
            Ok(out)
        }
        Outline::Except(kept, _) if taken_out(names, &kept)?.is_empty() => Ok(Vec::new()),
        Outline::Path(_)
        | Outline::External(_)
        | Outline::Except(..)
        | Outline::Unit(_)
        | Outline::Member
        | Outline::Siblings
        | Outline::Other => {
            let modules = reading(names, selector, Globs::AtHead)?;
            let all = modules.all().into_iter();
            Ok(all.map(|module| (module, scope(modules.own))).collect())
        }
    }
}
