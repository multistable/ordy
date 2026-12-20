// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the stages of this folder read of the workspace: the crates that the
//! change affects, and of each crate every folder under it, with the Rust
//! files and the folders that sit directly in each.
//!
//! The listing is read from disk, through the one [`System`]. An entry whose
//! name ends in `.rs` is a Rust file. Any other entry that holds an entry of
//! its own is a folder, and is listed in turn. The rest, a file of another
//! kind or a folder that holds nothing, is counted and never named: the two
//! list alike. A hidden entry and `target` are left out.

use std::path::Path;

use crate::affected::{self, Scope};
use crate::context::Context;
use crate::system::System;

/// How deep the walk goes under a crate, so that a loop of links ends.
const DEPTH: usize = 32;

/// Holds one folder of a crate, as the walk found it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folder {
    /// Its path, from the repository's root.
    pub path: String,
    /// The names of the Rust files directly in it, sorted.
    pub sources: Vec<String>,
    /// The names of the folders directly in it that hold an entry, sorted.
    pub folders: Vec<String>,
    /// How many other entries sit directly in it.
    pub others: usize,
}

impl Folder {
    /// Returns the path, from the repository's root, of the entry `name` of
    /// this folder.
    #[must_use]
    pub fn entry(&self, name: &str) -> String {
        within(&self.path, name)
    }

    /// Returns the folder's own name: the last part of its path.
    #[must_use]
    pub fn name(&self) -> &str {
        self.path
            .rsplit_once('/')
            .map_or(self.path.as_str(), |(_, name)| name)
    }
}

/// Returns the path of `name` in `folder`; the root's own folder is empty.
fn within(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// Returns the folder of each crate that the change affects, from the root,
/// in the order of the workspace's members.
#[must_use]
pub fn crates(context: &Context) -> Vec<String> {
    let chosen: Vec<String> = match affected::scope(context) {
        Scope::Nothing => Vec::new(),
        Scope::Workspace => context
            .packages
            .iter()
            .map(|package| package.name.clone())
            .collect(),
        Scope::Crates(crates) => crates,
    };
    context
        .packages
        .iter()
        .filter(|package| chosen.contains(&package.name))
        .map(|package| {
            package
                .manifest
                .trim_end_matches("Cargo.toml")
                .trim_end_matches('/')
                .to_owned()
        })
        .collect()
}

/// Returns the manifest of the crate in `folder`, from the root.
#[must_use]
pub fn manifest(folder: &str) -> String {
    within(folder, "Cargo.toml")
}

/// Reads every folder of the crate in `folder`: the crate's own, and each
/// folder under it.
#[must_use]
pub fn read(system: &dyn System, root: &Path, folder: &str) -> Vec<Folder> {
    let mut found = Vec::new();
    let mut pending = vec![(folder.to_owned(), system.list(&root.join(folder)), 0)];
    while let Some((path, entries, depth)) = pending.pop() {
        let mut listed = Folder {
            path,
            ..Folder::default()
        };
        for entry in entries {
            let name = name_of(&entry);
            if name.is_empty() || name.starts_with('.') || name == "target" {
                continue;
            }
            if entry.extension().is_some_and(|extension| extension == "rs") {
                listed.sources.push(name);
                continue;
            }
            let inner = if depth < DEPTH {
                system.list(&entry)
            } else {
                Vec::new()
            };
            if inner.is_empty() {
                listed.others += 1;
            } else {
                pending.push((listed.entry(&name), inner, depth + 1));
                listed.folders.push(name);
            }
        }
        found.push(listed);
    }
    found
}

/// The last part of an entry's path, as text; empty when it has none.
fn name_of(entry: &Path) -> String {
    entry
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// Returns where a finding about a whole folder is placed: the file that
/// names the folder, which is its `mod.rs`, the `<folder>.rs` beside it, or
/// its `lib.rs` or `main.rs`, the first that `folders` holds; the folder
/// itself when it has none.
#[must_use]
pub fn own(folder: &Folder, folders: &[Folder]) -> String {
    let inside = |name: &str| {
        folder
            .sources
            .iter()
            .any(|source| source == name)
            .then(|| folder.entry(name))
    };
    let beside = || {
        let (parent, name) = folder.path.rsplit_once('/')?;
        let file = format!("{name}.rs");
        folders
            .iter()
            .find(|other| other.path == parent)
            .filter(|parent| parent.sources.contains(&file))
            .map(|parent| parent.entry(&file))
    };
    inside("mod.rs")
        .or_else(beside)
        .or_else(|| inside("lib.rs"))
        .or_else(|| inside("main.rs"))
        .unwrap_or_else(|| folder.path.clone())
}

#[cfg(test)]
mod tests {
    use super::{Folder, crates, manifest, own};
    use crate::changed::{Change, Changed};
    use crate::context::{Context, Package};
    use std::path::PathBuf;

    /// A workspace of the tool and two crates, with `change` as its change.
    fn context(change: Change) -> Context {
        let package = |name: &str, manifest: &str| Package {
            name: name.to_owned(),
            manifest: manifest.to_owned(),
            built: Vec::new(),
            needs: Vec::new(),
        };
        Context {
            root: PathBuf::from("/r"),
            target: PathBuf::from("/r/target"),
            cargo: "cargo".to_owned(),
            packages: vec![
                package("ordy-formats", "crates/formats/Cargo.toml"),
                package("ordy-cli", "crates/faces/cli/Cargo.toml"),
                package("xtask", "tools/xtask/Cargo.toml"),
            ],
            pins: Vec::new(),
            home: "tools/xtask".to_owned(),
            change,
            measured: None,
            reads: crate::affected::reads::Reads::Known(Vec::new()),
        }
    }

    fn changed(paths: &[&str]) -> Change {
        Change::Known {
            base: "main".to_owned(),
            from: "abc".to_owned(),
            paths: paths
                .iter()
                .map(|path| Changed {
                    path: (*path).to_owned(),
                    deleted: false,
                })
                .collect(),
        }
    }

    fn folder(path: &str, sources: &[&str]) -> Folder {
        Folder {
            path: path.to_owned(),
            sources: sources.iter().map(|name| (*name).to_owned()).collect(),
            ..Folder::default()
        }
    }

    /// The crates that a change affects are listed by folder, in the order
    /// of the workspace's members.
    ///
    /// Scenario: a workspace of `ordy-formats`, `ordy-cli` and the
    /// tool, in that order. The change is in turn a document alone, a file
    /// of the tool then one of `ordy-formats`, the root manifest, and
    /// unknown.
    ///
    /// Expected behavior:
    /// - the document affects no crate, and no folder is listed;
    /// - the two files give `crates/formats` then `tools/xtask`, the order
    ///   of the members and not of the changed set, and not
    ///   `crates/faces/cli`;
    /// - the root manifest and an unknown change each give all three.
    #[test]
    fn the_crates_a_change_affects_are_listed_by_folder_in_the_members_order() {
        let all = ["crates/formats", "crates/faces/cli", "tools/xtask"];

        assert_eq!(
            crates(&context(changed(&["README.md"]))),
            Vec::<String>::new()
        );
        assert_eq!(
            crates(&context(changed(&[
                "tools/xtask/src/lib.rs",
                "crates/formats/src/lib.rs"
            ]))),
            ["crates/formats", "tools/xtask"]
        );
        assert_eq!(crates(&context(changed(&["Cargo.toml"]))), all);
        assert_eq!(crates(&context(Change::Unknown(String::new()))), all);
    }

    /// A crate's manifest and a folder's entries are named from the root.
    ///
    /// Scenario: a crate in `crates/formats`, a crate at the root, and the
    /// folders `crates/formats/src/output` and the root's own.
    ///
    /// Expected behavior:
    /// - the manifests are `crates/formats/Cargo.toml` and `Cargo.toml`;
    /// - an entry of the folder is its path, a slash and the name, and an
    ///   entry of the root's own folder the name alone;
    /// - the folder's name is the last part of its path.
    #[test]
    fn a_manifest_and_an_entry_are_named_from_the_root() {
        assert_eq!(manifest("crates/formats"), "crates/formats/Cargo.toml");
        assert_eq!(manifest(""), "Cargo.toml");
        let output = folder("crates/formats/src/output", &[]);
        assert_eq!(output.entry("line.rs"), "crates/formats/src/output/line.rs");
        assert_eq!(folder("", &[]).entry("build.rs"), "build.rs");
        assert_eq!(output.name(), "output");
        assert_eq!(folder("src", &[]).name(), "src");
    }

    /// A finding about a folder is placed at the file that names the folder.
    ///
    /// Scenario: under `a/src`, the folder `one` holds `mod.rs` and
    /// `main.rs`; `two` holds `lib.rs` and `main.rs`, and `two.rs` sits
    /// beside it; `three` holds `lib.rs` and `main.rs`; `four` holds
    /// `main.rs`; `five` holds `x.rs` alone; `six` holds `mod.rs`, and
    /// `six.rs` sits beside it.
    ///
    /// Expected behavior:
    /// - `one` is placed at its `mod.rs`, before its `main.rs`, and `six` at
    ///   its `mod.rs`, before the `six.rs` beside it;
    /// - `two` at the `two.rs` beside it, before its `lib.rs`;
    /// - `three` at its `lib.rs`, before its `main.rs`; `four` at its
    ///   `main.rs`;
    /// - `five`, which no file names, at the folder itself.
    #[test]
    fn a_folder_s_finding_is_placed_at_the_file_that_names_it() {
        let folders = [
            folder("a/src", &["six.rs", "two.rs", "unrelated.rs"]),
            folder("a/src/five", &["x.rs"]),
            folder("a/src/four", &["main.rs"]),
            folder("a/src/one", &["main.rs", "mod.rs"]),
            folder("a/src/six", &["mod.rs"]),
            folder("a/src/three", &["lib.rs", "main.rs"]),
            folder("a/src/two", &["lib.rs", "main.rs"]),
        ];
        let placed: Vec<String> = folders
            .iter()
            .skip(1)
            .map(|folder| own(folder, &folders))
            .collect();

        assert_eq!(
            placed,
            [
                "a/src/five",
                "a/src/four/main.rs",
                "a/src/one/mod.rs",
                "a/src/six/mod.rs",
                "a/src/three/lib.rs",
                "a/src/two.rs",
            ]
        );
    }
}
