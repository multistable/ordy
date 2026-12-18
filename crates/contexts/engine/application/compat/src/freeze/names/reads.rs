// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files of the head import-linter reads: those that grimp's finder names in the folder of a root package (3.5 of `docs/spec/compat.md`), without the folders of the roots' path, which a freezing is not given.

use super::{Names, OWN, own};
use crate::table::python;

impl Names {
    /// Returns whether import-linter reads the file at `path`, of the module
    /// `module`, where its top-level package is a root package: a file of
    /// Python in folders whose names are identifiers, of which none below
    /// one that has an `__init__.py` lacks its own.
    pub(in crate::freeze) fn reads(&self, path: &str, module: &str) -> bool {
        let (mut folder, file) = path.rsplit_once('/').unwrap_or_default();
        let folders = module.split('.').count() - usize::from(!own(path));
        let mut lacking = false;
        for _ in 0..folders {
            let held = self.files.contains_key(&format!("{folder}/{OWN}"));
            let (above, name) = folder.rsplit_once('/').unwrap_or(("", folder));
            if (held && lacking) || !facts::identifier(name) {
                return false;
            }
            lacking |= !held;
            folder = above;
        }
        folders > 0 && python(file)
    }
}
