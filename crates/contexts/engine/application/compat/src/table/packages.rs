// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders that grimp 3.20's modules of a check's root packages stand in, wherever a root finds them, and the files that may be among those modules (3.5 and 2.11 of `docs/spec/compat.md`).

use crate::options::Options;

/// The folder of each root package that a check names: its name, each
/// `.` a `/`, the folder that its modules stand in below whichever root
/// finds it, and beside which its own file may stand, with `.py`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packages {
    /// Each root package's folder, in the order of the root packages.
    folders: Vec<String>,
    /// For each folder that names one, what opens a path beneath it, then what a path beside it ends with, each after a `/`.
    marks: Vec<(String, String)>,
}

impl Packages {
    /// Returns the folders of the root packages that `options` names.
    #[must_use]
    pub fn of(options: &Options) -> Self {
        Self::named(&options.roots())
    }

    /// Returns the folders of the root packages `roots`.
    #[must_use]
    pub(crate) fn named(roots: &[String]) -> Self {
        let folders: Vec<String> = roots.iter().map(|root| root.replace('.', "/")).collect();
        // A root package with no name names no folder, and grimp finds none.
        let marks = folders
            .iter()
            .filter(|folder| !folder.is_empty())
            .map(|folder| (format!("/{folder}/"), format!("/{folder}.py")))
            .collect();
        Self { folders, marks }
    }

    /// Returns each root package's folder, in the order of the root
    /// packages.
    #[must_use]
    pub fn folders(&self) -> &[String] {
        &self.folders
    }

    /// Returns whether a file at `path`, from the top, may be one of
    /// grimp's modules of the root packages, on any path of roots: where
    /// a root package's folder opens `path`, or follows a `/` in it, with
    /// the file beneath it, or where the file is that folder with `.py`,
    /// at the top or after a `/`. Every file of the module table is one,
    /// since a root package is found in a folder of its name below a
    /// root, and its own file stands beside that folder (3.5).
    #[must_use]
    pub fn may_hold(&self, path: &str) -> bool {
        self.marks.iter().any(|(under, beside)| {
            let opens = under
                .strip_prefix('/')
                .is_some_and(|top| path.starts_with(top));
            let ends = beside.strip_prefix('/') == Some(path);
            opens || ends || path.contains(under.as_str()) || path.ends_with(beside.as_str())
        })
    }
}
