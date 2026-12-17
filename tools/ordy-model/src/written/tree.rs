// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's entries read into the codebase's files and what is left out (1.12 to 1.14 and 1.67 to 1.78 of `docs/spec/graph.md`).
//!
//! The entries are taken as the tree lists them, whichever tree it is:
//! the files as they stand, or a fixed revision, whose entries are those
//! that its history records (1.79 there), each read here as any entry.
//!
//! `tree/links.rs` reads the entries through their links (1.33 to 1.66),
//! and this file takes the codebase from what then stands: its files,
//! each with the path of the file whose bytes it holds, what is left out,
//! whether the reading is cut at the bound, the folders that are
//! projects, and each `pyproject.toml` that founds none.

use std::collections::BTreeSet;

use super::{Beside, TOP};
use crate::graph::File;

mod links;

pub use links::{NotATree, NotThrough, Through, through};

/// The name of the file that founds a project (1.15).
const PROJECT_FILE: &[u8] = b"pyproject.toml";

/// What stands at a place of a tree (1.12).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stands {
    /// A file.
    File,
    /// A link, with its target as the link holds it (1.34): the reading
    /// of the tree reads it through or leaves it out, at each path at
    /// which it stands.
    Link(Vec<u8>),
    /// A nested tree: another repository's tree, which is not entered.
    Nested,
}

/// One entry of a tree: its path from the top, as the tree gives it, and
/// what stands there. A path is bytes, since a name need not be text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    /// The path from the tree's top, its parts joined by `/`.
    pub path: Vec<u8>,
    /// What stands there.
    pub stands: Stands,
}

impl Entry {
    /// Returns the entry at the text `path`, at which `stands` stands.
    #[must_use]
    pub fn at(path: &str, stands: Stands) -> Self {
        Self {
            path: path.as_bytes().to_vec(),
            stands,
        }
    }
}

/// Why something that stands at a path is left out of the codebase
/// (1.14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Left {
    /// It is a link that the reading leaves out at that path, with why
    /// (1.70).
    Link(NotThrough),
    /// It is a nested tree, at its own path or at a path through a link
    /// (1.72).
    Nested,
    /// It is a file that 1.13 would take, whose path is no text.
    NotText,
    /// It is the folder of an environment, the outermost where one stands
    /// in another (1.80).
    Environment,
}

/// A `pyproject.toml` at a path through a link: it founds no project, and
/// is kept as passed over, the why being that it stands there (1.75,
/// 1.76).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unfounded {
    /// The path through a link at which it stands.
    pub path: Vec<u8>,
    /// The path at which the tree lists the file whose bytes it holds.
    pub stands_at: Vec<u8>,
}

/// A tree as read: the codebase's files and what is kept beside them,
/// each list in the order of its paths (1.13, 1.14, 1.67 to 1.78).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// The codebase's files: the files that stand once the tree is read
    /// through its links, each at each path at which it stands, whose
    /// name there ends in `.py` and holds at least one character before
    /// it, and whose path is text (1.13).
    pub files: Vec<File>,
    /// Each link, nested tree and file left out, by the path at which it
    /// stands, a link with why (1.14, 1.70, 1.72).
    pub left_out: Vec<(Vec<u8>, Left)>,
    /// Each of the codebase's files with the path of the file whose
    /// bytes it holds: its own, for a file that the tree lists (1.69).
    pub bytes_of: Vec<(File, Vec<u8>)>,
    /// Whether the reading of the tree is cut at the bound (1.73).
    pub cut: bool,
    /// The folders that are projects, the top first, as [`TOP`], and then
    /// each folder in which the tree lists a file `pyproject.toml`, in
    /// the order of their paths (1.15, 1.75).
    pub projects: Vec<String>,
    /// Each `pyproject.toml` at a path through a link (1.76).
    pub passed_over: Vec<Unfounded>,
    /// The path of every file that stands, of any ending, where it is
    /// text: what a project's file is read against (1.78).
    pub standing: Vec<String>,
}

impl Held {
    /// Returns what stands beside the `pyproject.toml` of the project at
    /// `folder`, in that folder itself: each file that stands there, of
    /// any ending, at its own path or at a path at which a link is read
    /// through, as a file, and each link that is left out there, as a
    /// link (1.31, 1.78). The project's own file is not beside itself.
    #[must_use]
    pub fn beside(&self, folder: &str) -> Vec<Beside> {
        let named = |path: &String| -> Option<String> {
            let name = match folder {
                TOP => path.as_str(),
                folder => path.strip_prefix(folder)?.strip_prefix('/')?,
            };
            let own = name.as_bytes() == PROJECT_FILE;
            (!name.contains('/') && !own).then(|| name.to_owned())
        };
        let files = self.standing.iter().filter_map(named).map(Beside::File);
        let left = self.left_out.iter().filter_map(|(path, left)| match left {
            Left::Link(_) => String::from_utf8(path.clone()).ok(),
            Left::Nested | Left::NotText | Left::Environment => None,
        });
        let links: Vec<String> = left.filter_map(|path| named(&path)).collect();
        files.chain(links.into_iter().map(Beside::Link)).collect()
    }
}

/// The name of the file that makes the folder in which it stands an
/// environment (1.80).
const PYVENV: &[u8] = b"pyvenv.cfg";

/// Returns the environments among `files`, each a path at which a file
/// stands: each folder beneath the top in which one named `pyvenv.cfg`
/// stands, the outermost alone where one stands in another, in the order
/// of their paths (1.80).
fn environments<'p>(files: impl Iterator<Item = &'p Vec<u8>>) -> Vec<Vec<u8>> {
    let folders: BTreeSet<&[u8]> = files
        .filter_map(|path| {
            let mut parts = path.rsplitn(2, |byte| *byte == b'/');
            let name = parts.next()?;
            parts.next().filter(|_| name == PYVENV)
        })
        .collect();
    let mut outermost: Vec<Vec<u8>> = Vec::new();
    for folder in folders {
        if !outermost.iter().any(|outer| under(folder, outer)) {
            outermost.push(folder.to_vec());
        }
    }
    outermost
}

/// Returns whether `path` stands under the folder `folder`, at any depth.
fn under(path: &[u8], folder: &[u8]) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.first() == Some(&b'/'))
}

/// Returns `path` as the folder in which it stands, [`TOP`] for a path of
/// one name, and its own name; nothing where the folder is no text.
fn parted(path: &[u8]) -> Option<(&str, &[u8])> {
    let mut parts = path.rsplitn(2, |byte| *byte == b'/');
    let name = parts.next()?;
    let folder = parts.next().map_or(Ok(TOP), std::str::from_utf8).ok()?;
    Some((folder, name))
}

/// Returns `entries` read as a codebase, the tree read through its links
/// (1.33): the files that then stand whose name ends in `.py` and holds at
/// least one character before it, and whose path is text, as the
/// codebase's files, each by the path at which it stands (1.13) and with
/// the path of the file whose bytes it holds (1.69); each link that the
/// reading leaves out, with why, each nested tree, and each file that 1.13
/// would take whose path is no text, as left out at the path at which it
/// stands (1.14, 1.70 to 1.72); whether the reading is cut at the bound
/// (1.73); and the folders that are projects, with each `pyproject.toml`
/// at a path through a link, which founds none (1.75, 1.76). A file of
/// another ending, or named `.py` alone, is neither a file of the codebase
/// nor left out. Each environment is left out by its folder, the outermost
/// alone, and nothing under it is read: no file, project, link or nested
/// tree there is the codebase's or left out on its own (1.80).
///
/// # Errors
///
/// [`NotATree`], where the entries are no tree's (1.74).
pub fn held(entries: &[Entry]) -> Result<Held, NotATree> {
    let read = through(entries)?;
    let environments = environments(read.files.iter().map(|(path, _)| path));
    let outside = |path: &[u8]| !environments.iter().any(|folder| under(path, folder));
    let (mut files, mut left_out) = (BTreeSet::new(), BTreeSet::new());
    let (mut bytes_of, mut standing) = (BTreeSet::new(), BTreeSet::new());
    let (mut projects, mut passed_over) = (BTreeSet::new(), BTreeSet::new());
    for (path, of) in read.files.iter().filter(|(path, _)| outside(path)) {
        let text = std::str::from_utf8(path);
        let name = path.rsplit(|byte| *byte == b'/').next().unwrap_or(path);
        let python = name.len() > b".py".len() && name.ends_with(b".py");
        match text {
            Ok(text) if python => {
                files.insert(text.to_owned());
                bytes_of.insert((text.to_owned(), of.clone()));
            }
            Err(_) if python => {
                left_out.insert((path.clone(), Left::NotText));
            }
            Ok(_) | Err(_) => {}
        }
        standing.extend(text.map(str::to_owned));
        if name == PROJECT_FILE && path != of {
            passed_over.insert(Unfounded {
                path: path.clone(),
                stands_at: of.clone(),
            });
        } else if name == PROJECT_FILE {
            let founded = parted(path).filter(|(folder, _)| *folder != TOP);
            projects.extend(founded.map(|(folder, _)| folder.to_owned()));
        }
    }
    let nested = read.nested.iter().filter(|path| outside(path));
    left_out.extend(nested.map(|path| (path.clone(), Left::Nested)));
    let links = read.left_out.iter().filter(|(path, _)| outside(path));
    left_out.extend(links.map(|(path, why)| (path.clone(), Left::Link(*why))));
    left_out.extend(
        environments
            .into_iter()
            .map(|folder| (folder, Left::Environment)),
    );
    Ok(Held {
        files: files.into_iter().collect(),
        left_out: left_out.into_iter().collect(),
        bytes_of: bytes_of.into_iter().collect(),
        cut: read.cut,
        projects: std::iter::once(TOP.to_owned()).chain(projects).collect(),
        passed_over: passed_over.into_iter().collect(),
        standing: standing.into_iter().collect(),
    })
}
