// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module names of a head's paths, as a contract writes a module: each file that bears one, each folder above it, and what a selector's path or glob names among them, a glob written as a module expression whose `*` is one part and `**` one part or more.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Role};

/// The file of a package's own module.
const OWN: &str = "__init__.py";

/// What a path names, as a contract writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Named {
    /// The module, or the module expression of a glob.
    pub(super) module: String,
    /// Whether the path is a package's own file alone, `__init__.py`, and
    /// not the package's folder: the module without its descendants.
    pub(super) own: bool,
}

/// The module names of a head's paths.
#[derive(Debug, Default)]
pub(super) struct Names {
    /// The module of each path that holds one: a file's, a folder's that a
    /// file below it names, and a package's own file's.
    by_path: BTreeMap<String, String>,
    /// The modules one part below each module that a path names.
    children: BTreeMap<String, BTreeSet<String>>,
}

/// Returns `path` without the file that stands for its module: a package's
/// own file, or `.py` or `.pyi`.
fn stem(path: &str) -> &str {
    path.strip_suffix(&format!("/{OWN}"))
        .or_else(|| path.strip_suffix(".py"))
        .or_else(|| path.strip_suffix(".pyi"))
        .unwrap_or(path)
}

impl Names {
    /// Returns the names of the paths of `graph`, each file read for the
    /// module that the graph names it by, and each folder above it for the
    /// module that its parts name there.
    pub(super) fn of<R: Role>(graph: &Graph<'_, R>) -> Self {
        let mut by_path = BTreeMap::new();
        for file in graph.files() {
            let (Some(path), Some(module)) = (graph.path(file), graph.module(file)) else {
                continue;
            };
            by_path
                .entry(path.to_owned())
                .or_insert_with(|| module.to_owned());
            let mut folder = stem(path);
            let mut name = module;
            loop {
                by_path
                    .entry(folder.to_owned())
                    .or_insert_with(|| name.to_owned());
                match (folder.rsplit_once('/'), name.rsplit_once('.')) {
                    (Some((up, part)), Some((above, last))) if part == last => {
                        folder = up;
                        name = above;
                    }
                    _ => break,
                }
            }
        }
        let mut children: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for module in by_path.values() {
            if let Some((parent, _)) = module.rsplit_once('.') {
                children
                    .entry(parent.to_owned())
                    .or_default()
                    .insert(module.clone());
            }
        }
        Self { by_path, children }
    }

    /// Returns the modules one part below `module` that a path names, in
    /// their order of names.
    pub(super) fn children(&self, module: &str) -> BTreeSet<&str> {
        self.children
            .get(module)
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect()
    }

    /// Returns what the path or glob `path`, from the top, names: the module
    /// of a path, or the module expression of a glob; none where no module
    /// stands there, or where a part of the glob is no `*`, `**` or name.
    pub(super) fn named(&self, path: &str) -> Option<Named> {
        let (path, own) = match path.strip_suffix(&format!("/{OWN}")) {
            Some(folder) => (folder, true),
            None => (path, path == OWN),
        };
        if !path.contains('*') {
            let module = self
                .by_path
                .get(path)
                .or_else(|| self.by_path.get(stem(path)))?;
            return Some(Named {
                module: module.clone(),
                own,
            });
        }
        let parts: Vec<&str> = path.split('/').collect();
        let fixed = parts.iter().take_while(|part| !part.contains('*')).count();
        let top = parts.get(..fixed)?.join("/");
        let module = self.by_path.get(&top)?;
        let mut rest: Vec<&str> = parts.get(fixed..)?.to_vec();
        if let Some(last) = rest.last_mut() {
            *last = last.strip_suffix(".py").unwrap_or(last);
        }
        let mut written: Vec<&str> = Vec::new();
        for part in rest {
            match (written.last().copied(), part) {
                (Some("*"), "**") | (Some("**"), "*") => {
                    written.pop();
                    written.push("**");
                }
                (_, "*" | "**") => written.push(part),
                (_, name) if !name.contains('*') && !name.is_empty() => written.push(name),
                _ => return None,
            }
        }
        let tail = written.join(".");
        Some(Named {
            module: format!("{module}.{tail}"),
            own,
        })
    }
}

/// Returns whether the module expression `expression` names `module` or a
/// package that holds it: each `*` one part, and each `**` one part or
/// more.
pub(super) fn covers(expression: &str, module: &str) -> bool {
    let wanted: Vec<&str> = expression.split('.').collect();
    let held: Vec<&str> = module.split('.').collect();
    covered(&wanted, &held)
}

/// Returns whether the parts `wanted` name a run of `held` from its first
/// part, as [`covers`] reads it.
fn covered(wanted: &[&str], held: &[&str]) -> bool {
    match (wanted.split_first(), held.split_first()) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some((&"**", rest)), Some((_, after))) => {
            (0..=after.len()).any(|skip| after.get(skip..).is_some_and(|tail| covered(rest, tail)))
        }
        (Some((part, rest)), Some((name, after))) => {
            (*part == "*" || part == name) && covered(rest, after)
        }
    }
}
