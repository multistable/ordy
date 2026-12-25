// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tree holds of a module of a root package that grimp's finder names nowhere: the package's folder or the module's file, and the folders for want of whose `__init__.py` the finder does not read it (3.5 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

/// What one folder of a root package holds of a module that grimp does not
/// name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unseen {
    /// The package's folder, or the module's file, from the top.
    pub(crate) path: String,
    /// How many modules' files stand there: one of a module's file.
    pub(crate) files: usize,
    /// Each folder between the root package's and those files that holds no
    /// `__init__.py`, inside a package, in the order of their paths, so that
    /// the highest is the first: none where grimp reads no file there for
    /// another reason, as in a folder whose name is no identifier.
    pub(crate) bare: Vec<String>,
}

/// Returns the path of the `__init__.py` of the folder `folder`.
fn init(folder: &str) -> String {
    format!("{folder}/__init__.py")
}

/// Gives `bare` each folder below `top` on the way to the file at `path`
/// that grimp's finder does not enter for want of an `__init__.py`, as it
/// enters none inside a package without one; and none from a folder whose
/// name is no identifier on, which the finder enters in no case.
fn bared(files: &BTreeSet<String>, (top, path): (&str, &str), bare: &mut BTreeSet<String>) {
    let below = path.strip_prefix(top).unwrap_or_default();
    let mut folders: Vec<&str> = below.split('/').skip(1).collect();
    folders.pop();
    let mut at = top.to_owned();
    let mut package = files.contains(&init(&at));
    for part in folders {
        if !facts::identifier(part) {
            return;
        }
        at = format!("{at}/{part}");
        let own = files.contains(&init(&at));
        if package && !own {
            bare.insert(at.clone());
        }
        package |= own;
    }
}

/// Returns what the tree of `files` holds of the module `name`, which grimp
/// names nowhere, in each of `tops`, a root package with a folder of its:
/// what Python loads by that name there, a folder with an `__init__.py`
/// before a file of the name, and such a file before a folder with none.
pub(crate) fn unseen<'r>(
    files: &BTreeSet<String>,
    tops: impl IntoIterator<Item = (&'r str, &'r str)>,
    name: &str,
) -> Vec<Unseen> {
    let held = tops.into_iter().filter_map(|(root, top)| {
        let below = name.strip_prefix(root)?.strip_prefix('.')?;
        let place = format!("{top}/{}", below.replace('.', "/"));
        let own = files.get(&format!("{place}.py"));
        let own = own.filter(|_| !files.contains(&init(&place)));
        let (path, held) = if let Some(own) = own {
            (own.clone(), vec![own])
        } else {
            let prefix = format!("{place}/");
            let inside = files.range(prefix.clone()..);
            let inside = inside.take_while(|path| path.starts_with(&prefix));
            let inside = inside.filter(|path| path.strip_suffix(".py").is_some());
            (place, inside.collect())
        };
        if held.is_empty() {
            return None;
        }
        let mut bare = BTreeSet::new();
        for path in &held {
            bared(files, (top, path), &mut bare);
        }
        Some(Unseen {
            path,
            files: held.len(),
            bare: bare.into_iter().collect(),
        })
    });
    held.collect()
}
