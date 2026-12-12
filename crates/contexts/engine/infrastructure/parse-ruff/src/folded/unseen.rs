// SPDX-License-Identifier: MIT OR Apache-2.0
//! What lets a file bind names where its text does not say, as the walk
//! of `gather.rs` meets it, read by its name or its chain of attributes.
//!
//! The names of the module's scope and of a class's body may be bound so by
//! a star import, a statement that is not read, and a read of `globals`,
//! `locals`, `vars`, `exec` or `eval`, bare or as an attribute of
//! `builtins` (or `__builtins__`), save a call of `exec` or `eval` that
//! gives the code a namespace built in place (`gather/expressions.rs`); by a
//! write through a module that `sys.modules` gives, by a subscript or
//! `.get(…)`: an attribute assigned or deleted on it, `setattr` or
//! `delattr` given it, or its `__dict__` read; and by a function's
//! `__globals__` or a frame's `f_globals`, read on any object. Any other
//! use of `sys.modules`, a read, `in`, `.pop`, a patch of the mapping
//! itself, keeps the file's names. A frame's `f_locals` may bind every
//! scope's names: a function's too. `sys` and `builtins` are also each name
//! that an import of the module binds, `sys.modules` each name that an
//! import of it from `sys` binds, and an import of one of those five from
//! `builtins` is itself such a write.

use std::collections::HashSet;

use super::scopes::Unseen;

/// The names that, called or read, may bind a module's names where the
/// text does not say.
const WRITERS: [&str; 5] = ["eval", "exec", "globals", "locals", "vars"];

/// What a name may be, through which a write reaches a module's names.
#[derive(Clone, Copy)]
pub(super) enum Through {
    /// `sys`, whose `modules` holds the module itself.
    System,
    /// `sys.modules`, imported under this name.
    Modules,
    /// `builtins`, whose writers are the bare names'.
    Builtins,
}

/// What lets a file bind names unseen, met so far.
#[derive(Default)]
pub(super) struct Writes<'a> {
    /// Which names may be bound so, by what was met for certain.
    unseen: Option<Unseen>,
    /// The names that an import binds to `sys`.
    systems: HashSet<&'a str>,
    /// The names that an import binds to `builtins`.
    builtins: HashSet<&'a str>,
    /// The names that an import binds to `sys.modules`.
    modules: HashSet<&'a str>,
    /// Each name whose attribute was read, where the attribute writes
    /// through the module that the name may be.
    reached: Vec<(&'a str, Through)>,
}

impl<'a> Writes<'a> {
    /// Keeps that the file may bind names that `unseen` names.
    pub(super) fn may(&mut self, unseen: Unseen) {
        self.unseen = self.unseen.max(Some(unseen));
    }

    /// Keeps the read of the bare name `name`.
    pub(super) fn name(&mut self, name: &str) {
        if WRITERS.contains(&name) {
            self.may(Unseen::Namespaces);
        }
    }

    /// Keeps the read of the attribute `attribute`, of the name `owner`
    /// where it is read on a name.
    pub(super) fn attribute(&mut self, owner: Option<&'a str>, attribute: &str) {
        match attribute {
            "f_locals" => self.may(Unseen::Every),
            "f_globals" | "__globals__" => self.may(Unseen::Namespaces),
            _ if WRITERS.contains(&attribute) => {
                self.reached
                    .extend(owner.map(|owner| (owner, Through::Builtins)));
            }
            _ => {}
        }
    }

    /// Keeps an import of `module` that binds `bound`.
    pub(super) fn import(&mut self, module: &str, bound: &'a str) {
        match (module, bound) {
            ("sys", _) | (_, "sys") => {
                self.systems.insert(bound);
            }
            ("builtins", _) | (_, "builtins") => {
                self.builtins.insert(bound);
            }
            _ => {}
        }
    }

    /// Keeps a write through a module that `sys.modules` gives, the mapping
    /// read on the name `owner`, which may be `through`.
    pub(super) fn module(&mut self, owner: &'a str, through: Through) {
        self.reached.push((owner, through));
    }

    /// Keeps an import of `name` from the module `module`, which binds
    /// `bound`.
    pub(super) fn import_from(&mut self, module: &str, name: &str, bound: &'a str) {
        match module {
            "sys" if name == "modules" => {
                self.modules.insert(bound);
            }
            "builtins" if WRITERS.contains(&name) => self.may(Unseen::Namespaces),
            _ => {}
        }
    }

    /// Returns which names the file may bind unseen, all being met.
    pub(super) fn settled(&self) -> Unseen {
        let reached = self.reached.iter().any(|(owner, through)| match through {
            Through::System => *owner == "sys" || self.systems.contains(owner),
            Through::Modules => self.modules.contains(owner),
            Through::Builtins => {
                matches!(*owner, "builtins" | "__builtins__") || self.builtins.contains(owner)
            }
        });
        let reached = reached.then_some(Unseen::Namespaces);
        self.unseen.max(reached).unwrap_or(Unseen::Nothing)
    }
}
