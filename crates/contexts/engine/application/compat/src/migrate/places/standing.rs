// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tree itself holds of a name that import-linter does not read as a module: of one outside the root packages, which it reads as an external package, the folder or the module's file that an import statement of the name loads, by the name that the graph gives each file, since a rule sees an import of them at their path and none of a package named `ext:`; and of one inside them, what it does not see there.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Role, Selector};
use rules::Forbidden;

use super::{folder_of, under};
use crate::migrate::homes::within;
use crate::migrate::sets::union;
use crate::translate;

/// A folder or a module's file of the tree that a name outside the root
/// packages names, or one inside them that import-linter does not see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::migrate) struct Standing {
    /// Its path.
    path: String,
    /// The highest paths below it whose files each go by another name, as
    /// those of a folder below it that is on Python's path itself.
    less: Vec<String>,
    /// The name, where an import of it may go outside the tree too.
    outside: Option<String>,
    /// Whether it is inside a root package, whose folder holds it.
    unseen: bool,
}

impl Standing {
    /// Returns what stands at `path` inside a root package, where
    /// import-linter does not see it.
    pub(super) const fn unseen(path: String) -> Self {
        Self {
            path,
            less: Vec::new(),
            outside: None,
            unseen: true,
        }
    }

    /// Returns whether it is one inside a root package that import-linter
    /// does not see.
    pub(in crate::migrate) const fn is_unseen(&self) -> bool {
        self.unseen
    }

    /// Returns the selectors' texts that name all that an import of its name
    /// reaches.
    pub(in crate::migrate) fn texts(&self) -> Vec<String> {
        let outside = self.outside.iter().map(|name| format!("ext:{name}"));
        std::iter::once(self.text()).chain(outside).collect()
    }

    /// Returns whether `reached`, the far end of a breach, is among what
    /// [`Self::texts`] name.
    pub(in crate::migrate) fn holds(&self, reached: &Forbidden) -> bool {
        match reached {
            Forbidden::File(path) => {
                within(path, &self.path) && !self.less.iter().any(|less| within(path, less))
            }
            Forbidden::Package(name) => self
                .outside
                .as_ref()
                .is_some_and(|outside| translate::within(name, outside)),
            Forbidden::Missing(_) => false,
        }
    }

    /// Returns it as a selector's text.
    pub(in crate::migrate) fn text(&self) -> String {
        let path = Selector::written_path(&self.path);
        if self.less.is_empty() {
            return path;
        }
        let less: Vec<String> = self.less.iter().map(|path| format!("//{path}")).collect();
        format!("({} except {})", union(&[path]), union(&less))
    }

    /// Returns its path where it is outside the root packages and a file of
    /// it stands in one of the folders `tops`, or one of them in it.
    pub(super) fn meeting(&self, tops: &[String]) -> Option<&str> {
        let holds = |top: &String| {
            within(top, &self.path) && !self.less.iter().any(|less| within(top, less))
        };
        let meets = |top: &String| within(&self.path, top) || holds(top);
        let met = !self.unseen && tops.iter().any(meets);
        met.then_some(self.path.as_str())
    }
}

/// The files of the tree by the names that the graph gives them.
#[derive(Debug, Default)]
pub(super) struct Named {
    /// The name of each file that has one, by its path.
    by_path: BTreeMap<String, String>,
    /// The paths of the files of each name.
    by_name: BTreeMap<String, Vec<String>>,
}

impl Named {
    /// Returns the files of `graph` by their names.
    pub(super) fn of<R: Role>(graph: &Graph<'_, R>) -> Self {
        let mut named = Self::default();
        for file in graph.files() {
            if let (Some(path), Some(name)) = (graph.path(file), graph.module(file)) {
                named.by_path.insert(path.to_owned(), name.to_owned());
                let paths = named.by_name.entry(name.to_owned()).or_default();
                paths.push(path.to_owned());
            }
        }
        named
    }

    /// Returns whether `name` names a file: a module, or a package with an
    /// `__init__.py`, past which Python looks no further for what is below
    /// the name.
    pub(super) fn closed(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// Returns what the tree holds of `name`: the folder of the package or
    /// the file of the module that it names; else each folder with no
    /// `__init__.py` that holds a module below it.
    pub(super) fn standing(&self, name: &str) -> Vec<Standing> {
        let below = format!("{name}.");
        let paths: BTreeSet<String> = match self.by_name.get(name) {
            Some(own) => own
                .iter()
                .map(|path| folder_of(path, name, name).unwrap_or(path).to_owned())
                .collect(),
            None => self
                .by_name
                .range(below.clone()..)
                .take_while(|(held, _)| held.starts_with(&below))
                .flat_map(|(held, paths)| paths.iter().map(move |path| (held, path)))
                .filter_map(|(held, path)| folder_of(path, held, name).map(str::to_owned))
                .collect(),
        };
        let standing = paths.into_iter().map(|path| Standing {
            less: self.less(&path, name),
            outside: (!self.closed(name)).then(|| name.to_owned()),
            path,
            unseen: false,
        });
        standing.collect()
    }

    /// Returns the highest paths below the folder `folder` that hold a file
    /// of another name than `name` and those below it, and none of theirs.
    fn less(&self, folder: &str, name: &str) -> Vec<String> {
        let prefix = format!("{folder}/");
        let files = self.by_path.range(prefix.clone()..);
        let files = files.take_while(|(path, _)| path.starts_with(&prefix));
        let (own, others): (Vec<_>, Vec<_>) =
            files.partition(|(_, held)| translate::within(held, name));
        let holds = |at: &str| own.iter().any(|(path, _)| under(path, at));
        let mut less: Vec<String> = Vec::new();
        for (path, _) in others {
            if less.iter().any(|kept| under(path, kept)) {
                continue;
            }
            let ends = path.match_indices('/').map(|(end, _)| end);
            let above = ends.filter(|end| *end > folder.len());
            let mut above = above.filter_map(|end| path.get(..end));
            let highest = above.find(|at| !holds(at)).unwrap_or(path);
            less.push(highest.to_owned());
        }
        less
    }
}
