// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a dotted name gives a file: each outcome that an order of the roots gives it, over the orders that are allowed for the name and that count for the file (2.19, 2.20, 2.36, 2.54 to 2.56 and 2.59 of `docs/spec/graph.md`).
//!
//! `lookup/walk.rs` looks one name up as a tree of choices, with no order
//! gone over, and `lookup/statement.rs` reads one import on each way so
//! found.

mod statement;
mod walk;

use crate::graph::{File, Files};

use super::codebase::Codebase;
use super::names::{Named, names};
use super::order::{Allowed, Assumed, Root};
use super::roots::joined;

pub(super) use statement::Reading;
pub(super) use walk::{Kind, Walker, Way, namespace};

/// What a dotted name gives on one order of the roots (2.19, 2.20).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    /// One file: a package's `__init__.py`, or a module.
    File(File),
    /// A package with no file: a namespace package that no `__init__.py`
    /// bears.
    Package,
    /// Nothing: some part of the name is held nowhere.
    Nothing,
}

/// One outcome of a dotted name looked up for a file (2.54): what an
/// order of the roots gives it, and what was met on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looked {
    /// The file of each shorter prefix of the name that gives one, from
    /// the first part on: the packages that Python loads on the way
    /// (2.22).
    pub on_the_way: Vec<File>,
    /// What the whole name gives.
    pub gives: Given,
    /// Whether the name's first part gives something: where it gives
    /// nothing, the name is an external package's (2.26). A first part
    /// that is empty, which no statement writes, is no package's.
    pub first: bool,
    /// The external package that the name is of, where it gives nothing at
    /// a later part and fails open (2.55): every part before that one is
    /// a namespace package, so that a folder outside the codebase may
    /// hold the part. It is the dotted name down to that part, the first
    /// that the codebase lacks (2.26).
    pub outside: Option<String>,
    /// Whether the part that gives nothing is looked up in a module
    /// (2.20, 2.61), which a module that binds `__path__` while it loads
    /// would make a package.
    pub in_a_module: bool,
    /// The place among the name's parts of the first that gives nothing,
    /// where one does.
    pub lacking: Option<usize>,
}

impl Looked {
    /// Returns what the name of `parts` gives on `way`.
    pub(super) fn of(parts: &[&str], way: &Way) -> Self {
        let file = |part: &walk::Part| part.as_ref().map(|(_, file)| file.clone());
        let mut on_the_way: Vec<File> = way.taken.iter().filter_map(file).collect();
        if way.lacks {
            let at = way.taken.len();
            let open = at > 0 && way.taken.iter().all(namespace);
            let lacking: Vec<&str> = parts.iter().take(at + 1).copied().collect();
            return Self {
                on_the_way,
                gives: Given::Nothing,
                first: at > 0 || parts.first().is_some_and(|part| part.is_empty()),
                outside: open.then(|| lacking.join(".")),
                in_a_module: matches!(way.taken.last(), Some(Some((Kind::Module, _)))),
                lacking: Some(at),
            };
        }
        let gives = match way.taken.last() {
            None => Given::Nothing,
            Some(None) => Given::Package,
            Some(Some(_)) => on_the_way.pop().map_or(Given::Nothing, Given::File),
        };
        Self {
            on_the_way,
            gives,
            first: true,
            outside: None,
            in_a_module: false,
            lacking: None,
        }
    }
}

/// The lookups of one file: the orders that are allowed for it, and the
/// name by which the orders that count give it.
pub(super) struct Lookup<'c> {
    /// The codebase.
    codebase: &'c Codebase,
    /// Its files, as a set.
    files: Files,
    /// The file.
    from: &'c str,
    /// The orders that have the file's own project first, or the one
    /// order given (2.36).
    own_first: Allowed,
    /// The file's module name by its parts, with whether the file is an
    /// `__init__.py` (1.10).
    named: Option<Named<'c>>,
}

/// The outcomes of one name, with the orders that they are of.
pub(super) struct Outcomes {
    /// The orders that are allowed for the name.
    pub(super) allowed: Allowed,
    /// Each way in which one of them that counts takes the name.
    pub(super) ways: Vec<Way>,
}

impl<'c> Lookup<'c> {
    /// Returns the lookups of the file `from` of `codebase`, with its
    /// module name (1.10): its name under the deepest root by which an
    /// order that has its own project first gives that file.
    pub(super) fn of(from: &'c str, codebase: &'c Codebase) -> Self {
        let files: Files = codebase.files.iter().cloned().collect();
        let own_first = Allowed::of(from, codebase);
        let walker = Walker {
            codebase,
            files: &files,
            allowed: &own_first,
        };
        let gives = |name: &Named| {
            let ways = walker.ways(&name.0, &Assumed::new());
            ways.iter().any(|way| way.gives(from))
        };
        let named = names(from, codebase).into_iter().find(gives);
        Self {
            codebase,
            files,
            from,
            own_first,
            named,
        }
    }

    /// Returns the file's module name by its parts, with whether the file
    /// is an `__init__.py`.
    pub(super) fn named(&self) -> Option<&Named<'c>> {
        self.named.as_ref()
    }

    /// Returns the codebase's files in `allowed`.
    pub(super) fn walker<'l>(&'l self, allowed: &'l Allowed) -> Walker<'l> {
        Walker {
            codebase: self.codebase,
            files: &self.files,
            allowed,
        }
    }

    /// Returns each way in which an order of `allowed` that counts takes
    /// the name of `parts` (2.56): an order counts where it gives the
    /// file for its module name, and every order counts for a file that
    /// has none.
    fn over(&self, allowed: &Allowed, parts: &[&str]) -> Vec<Way> {
        let walker = self.walker(allowed);
        let Some((name, _)) = &self.named else {
            return walker.ways(parts, &Assumed::new());
        };
        let own = walker.ways(name, &Assumed::new());
        let counted = own.iter().filter(|way| way.gives(self.from));
        counted
            .flat_map(|way| walker.ways(parts, &way.assumed))
            .collect()
    }

    /// Returns whether the name of `parts` passes, on `way`, through a
    /// namespace package of which at least two roots hold an
    /// `__init__.py` and at least two projects give such a root (2.59):
    /// for a prefix of the name the way takes an `__init__.py` that
    /// extends its path, with no regular package and no module before
    /// it, and the roots that hold an `__init__.py` of that prefix are
    /// so many.
    fn passes_through(&self, parts: &[&str], way: &Way) -> bool {
        for (above, part) in way.taken.iter().enumerate() {
            match part {
                None => {}
                Some((Kind::Module | Kind::Regular, _)) => return false,
                Some((Kind::Extends, _)) => {
                    let prefix: Vec<&str> = parts.iter().take(above + 1).copied().collect();
                    let init = format!("{}/__init__.py", prefix.join("/"));
                    let holds = |root: &&Root| self.files.contains(&joined(&root.folder, &init));
                    let holders: Vec<&Root> = self.own_first.roots.iter().filter(holds).collect();
                    if holders.len() > 1 && Allowed::givers_of(&holders) > 1 {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Returns the outcomes of the name of `parts`, written in the file
    /// (2.36, 2.56, 2.59): over the orders that have the file's own project
    /// first, or, where on one of them that counts the name passes
    /// through a namespace package of which at least two roots hold an
    /// `__init__.py` and at least two projects give such a root, over
    /// the orders that have the projects in any order.
    pub(super) fn outcomes(&self, parts: &[&str]) -> Outcomes {
        let ways = self.over(&self.own_first, parts);
        if ways.iter().any(|way| self.passes_through(parts, way)) {
            let allowed = self.own_first.in_any_order();
            let ways = self.over(&allowed, parts);
            return Outcomes { allowed, ways };
        }
        Outcomes {
            allowed: self.own_first.clone(),
            ways,
        }
    }
}

/// Returns each outcome of the dotted `name`, written in the file `from`
/// of `codebase`, each once (2.54): what the name gives on an order of
/// the roots that is allowed for it (2.36) and counts for the file
/// (2.56), its first part looked up in the roots and each later part in
/// the package that the part before it gave (2.19, 2.20). Under given
/// roots there is one outcome. A `from` that no project holds, the empty
/// path among them, is a file of no project, for which the projects
/// stand in any order.
#[must_use]
pub fn look_up(name: &str, from: &str, codebase: &Codebase) -> Vec<Looked> {
    let parts: Vec<&str> = name.split('.').collect();
    let lookup = Lookup::of(from, codebase);
    let mut outcomes = Vec::new();
    for way in lookup.outcomes(&parts).ways {
        let looked = Looked::of(&parts, &way);
        if !outcomes.contains(&looked) {
            outcomes.push(looked);
        }
    }
    outcomes
}
