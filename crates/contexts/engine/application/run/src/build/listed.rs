// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree read through its links, listed before any file is read: which entries are the codebase's files and the projects' files, in the order of their paths, and what the codebase leaves out; and what a codebase says beside its files' facts, which a profile reads and a kept graph keeps.

use std::collections::{BTreeMap, BTreeSet};

use graph::{TOP, UnresolvedCall};
use ports::{Beside, ReadThrough, Standing, TreePath};

use super::read::Stated;
use super::reads::Reads;
use crate::profile::{LeftOut, NotThrough};

/// How the name of a codebase's file ends, after one character at least.
const ENDING: &[u8] = b".py";

/// Returns the name of the entry at `path`, its last part.
fn name(path: &[u8]) -> &[u8] {
    path.rsplit(|byte| *byte == b'/').next().unwrap_or(path)
}

/// Returns whether the entry at `path` is named as a codebase's file is: its name ends in `.py` and holds one character at least before it (1.13 of `docs/spec/graph.md`).
fn python(path: &[u8]) -> bool {
    let name = name(path);
    name.len() > ENDING.len() && name.ends_with(ENDING)
}

/// The name of the file that makes its folder a project.
const PYPROJECT: &str = "pyproject.toml";

/// Returns the folder of the project whose `pyproject.toml` stands at `path`, a text: `.` for the top; none for a file of another name.
fn project(path: &str) -> Option<String> {
    match path.rsplit_once('/') {
        Some((folder, PYPROJECT)) => Some(folder.to_owned()),
        None if path == PYPROJECT => Some(TOP.to_owned()),
        Some(_) | None => None,
    }
}

/// The name of the file that makes its folder an environment.
const PYVENV: &[u8] = b"pyvenv.cfg";

/// Returns the folders of the environments that `through` holds (1.80 of `docs/spec/graph.md`): each folder beneath the top in which a file named `pyvenv.cfg` stands, the outermost alone where one stands in another, in the order of the paths.
fn environments(through: &ReadThrough<'_>) -> Vec<Vec<u8>> {
    let folders: BTreeSet<&[u8]> = through
        .files
        .iter()
        .filter_map(|file| {
            let mut parts = file.path.as_bytes().rsplitn(2, |byte| *byte == b'/');
            let name = parts.next()?;
            parts.next().filter(|_| name == PYVENV)
        })
        .collect();
    let mut outermost: Vec<Vec<u8>> = Vec::new();
    for folder in folders {
        if !outermost.iter().any(|outer| beneath(folder, outer)) {
            outermost.push(folder.to_vec());
        }
    }
    outermost
}

/// Returns whether `path` stands beneath the folder `folder`.
fn beneath(path: &[u8], folder: &[u8]) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.first() == Some(&b'/'))
}

/// Returns whether `path` stands outside every folder of `environments`.
fn outside(environments: &[Vec<u8>], path: &TreePath) -> bool {
    !environments
        .iter()
        .any(|folder| beneath(path.as_bytes(), folder))
}

/// Returns each file that `through` holds outside its environments, the files that the codebase's reading may read, of any name, in the order of the paths (1.80 of `docs/spec/graph.md`): what a build reads and what a check reads of its local files.
pub(crate) fn standing<'r, 't>(through: &'r ReadThrough<'t>) -> Vec<&'r Standing<'t>> {
    standing_beside(through, &environments(through))
}

/// Returns each file of `through` outside every folder of `environments`, in the order of the paths.
fn standing_beside<'r, 't>(
    through: &'r ReadThrough<'t>,
    environments: &[Vec<u8>],
) -> Vec<&'r Standing<'t>> {
    through
        .files
        .iter()
        .filter(|file| outside(environments, &file.path))
        .collect()
}

/// Returns what stands beside the file of the project at `folder` once the tree is read through its links, as `read` gives it: each file that stands in that folder itself, of any ending, at its own path or at a path at which a link is read through, as a file, and each link that is left out there, as a link, each by its name where that is text, in the order of the names; the project's own file is left aside. A nested tree is neither, and nor is a link that is read through to a folder; what stands in a folder of the project's is not beside its file (1.31 and 1.78 of `docs/spec/graph.md`).
pub(super) fn beside(read: &ReadThrough<'_>, folder: &str) -> Vec<Beside> {
    let named = |path: &TreePath| -> Option<String> {
        let path = path.text()?;
        let (within, name) = path.rsplit_once('/').unwrap_or((TOP, path));
        (within == folder && name != PYPROJECT).then(|| name.to_owned())
    };
    let files = read.files.iter().filter_map(|file| named(&file.path));
    let links = read.left_out.iter().filter_map(|left| named(&left.path));
    let mut beside: Vec<(String, bool)> = files
        .map(|name| (name, true))
        .chain(links.map(|name| (name, false)))
        .collect();
    beside.sort();
    beside
        .into_iter()
        .map(|(name, file)| {
            if file {
                Beside::File(name)
            } else {
                Beside::Link(name)
            }
        })
        .collect()
}

/// Returns `why`, why the reading leaves a link out at a path, in the engine's own word for it.
const fn not_through(why: ports::NotThrough) -> NotThrough {
    match why {
        ports::NotThrough::Outside => NotThrough::Outside,
        ports::NotThrough::Nothing => NotThrough::Nothing,
        ports::NotThrough::Loop => NotThrough::Loop,
        ports::NotThrough::Bound => NotThrough::Bound,
    }
}

/// Names one file whose bytes the build reads, in the order of the paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Wanted<'t> {
    /// A file of the codebase: the path at which it stands, a text, and the path of the file whose bytes it holds.
    Code {
        /// The path at which it stands.
        path: String,
        /// The path of the file whose bytes it holds.
        of: &'t TreePath,
    },
    /// A file of the codebase whose bytes and facts this build does not read: the path at which it stands, a text, and the path of the file whose bytes it holds. It stands, and says nothing.
    Unread {
        /// The path at which it stands.
        path: String,
        /// The path of the file whose bytes it holds.
        of: &'t TreePath,
    },
    /// A project's `pyproject.toml`: the project's folder, the file's path as a text, and the path at which the tree lists it.
    Project {
        /// The project's folder: `.` for the top.
        folder: String,
        /// The file's path, as a text.
        file: String,
        /// The path at which the tree lists it.
        path: &'t TreePath,
    },
}

/// Holds a tree read through its links, listed before any file is read: each file whose bytes the build reads, in the order of the paths, and what the codebase leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Listed<'t> {
    /// Each file of the codebase and each project's file, in the order of their paths.
    pub(crate) wanted: Vec<Wanted<'t>>,
    /// The path of each file whose bytes the codebase holds, once, in the order of the paths.
    pub(crate) files: Vec<&'t TreePath>,
    /// The paths that are text of every file that stands, a project's reading is handed.
    pub(crate) standing: Vec<String>,
    /// What the tree holds and the codebase leaves out.
    pub(crate) left_out: LeftOut,
    /// Whether the reading of the tree through its links is cut at the bound.
    pub(crate) cut: bool,
    /// Each `pyproject.toml` at a path through a link, with the path at which the tree lists the file whose bytes it holds.
    pub(crate) unfounded: Vec<(TreePath, TreePath)>,
}

/// Returns what `through`, a tree read through its links, lists, as [`read`](super::read) reads it: the codebase's files and the projects' files, in the order of the paths, and what the codebase leaves out.
pub(crate) fn listed<'t>(through: &'t ReadThrough<'_>) -> Listed<'t> {
    let environments = environments(through);
    let outside = |path: &TreePath| outside(&environments, path);
    let read = standing_beside(through, &environments);
    let mut held = BTreeSet::new();
    let codebase = read.iter().filter(|file| {
        python(file.path.as_bytes()) && file.path.text().is_some() && held.insert(file.bytes_of)
    });
    let files: Vec<&TreePath> = codebase.map(|file| file.bytes_of).collect();
    let standing: Vec<String> = read
        .iter()
        .filter_map(|file| file.path.text().map(str::to_owned))
        .collect();
    let (mut wanted, mut not_text, mut unfounded) = (Vec::new(), Vec::new(), Vec::new());
    for Standing { path, bytes_of: of } in read {
        if python(path.as_bytes()) {
            match path.text() {
                Some(text) => wanted.push(Wanted::Code {
                    path: text.to_owned(),
                    of,
                }),
                None => not_text.push(path.to_string()),
            }
        } else if name(path.as_bytes()) == PYPROJECT.as_bytes() {
            if path != *of {
                unfounded.push((path.clone(), (*of).clone()));
            } else if let Some((text, folder)) =
                path.text().and_then(|text| Some((text, project(text)?)))
            {
                wanted.push(Wanted::Project {
                    folder,
                    file: text.to_owned(),
                    path,
                });
            }
        }
    }
    let links = through.left_out.iter().filter(|left| outside(&left.path));
    let links = links.map(|left| (left.path.to_string(), not_through(left.why)));
    let nested = through.nested.iter().filter(|path| outside(path));
    let nested = nested.map(ToString::to_string);
    // A folder of a path that the tree lists is a path that it may list.
    let environments = environments.iter().filter_map(|folder| {
        TreePath::new(folder.clone())
            .ok()
            .map(|path| path.to_string())
    });
    Listed {
        wanted,
        files,
        standing,
        left_out: LeftOut::new(links, nested, not_text).with_environments(environments),
        cut: through.cut,
        unfounded,
    }
}

impl<'t> Listed<'t> {
    /// Returns what a build that reads the files that `reads` holds lists: each file of the codebase that it does not hold stands unread, and the bytes of a file are read only where a file of the codebase that it holds holds them, so that a file read through a link is read whole.
    pub(crate) fn reading(self, reads: Reads<'_>) -> Self {
        let wanted: Vec<Wanted<'t>> = self
            .wanted
            .into_iter()
            .map(|wanted| match wanted {
                Wanted::Code { path, of } if !reads.reads(&path) => Wanted::Unread { path, of },
                Wanted::Code { .. } | Wanted::Unread { .. } | Wanted::Project { .. } => wanted,
            })
            .collect();
        let read: BTreeSet<&TreePath> = wanted
            .iter()
            .filter_map(|wanted| match wanted {
                Wanted::Code { of, .. } => Some(*of),
                Wanted::Unread { .. } | Wanted::Project { .. } => None,
            })
            .collect();
        let files = self.files.into_iter().filter(|path| read.contains(path));
        Self {
            wanted,
            files: files.collect(),
            ..self
        }
    }

    /// Returns each path whose bytes the build does not read, in the order of the paths, each once: each file whose bytes no file of the codebase that it reads holds.
    pub(crate) fn unread(&self) -> Vec<&'t TreePath> {
        let read: BTreeSet<&TreePath> = self.files.iter().copied().collect();
        let unread: BTreeSet<&TreePath> = self
            .wanted
            .iter()
            .filter_map(|wanted| match wanted {
                Wanted::Unread { of, .. } => Some(*of),
                Wanted::Code { .. } | Wanted::Project { .. } => None,
            })
            .filter(|of| !read.contains(of))
            .collect();
        unread.into_iter().collect()
    }

    /// Returns each path whose bytes the build reads, in the order of the paths, each once: each file whose bytes the codebase holds, and each project's file.
    pub(crate) fn needed(&self) -> Vec<&'t TreePath> {
        let needed: BTreeSet<&TreePath> =
            self.files.iter().copied().chain(self.projects()).collect();
        needed.into_iter().collect()
    }

    /// Returns the path of each project's file, at which the tree lists it.
    pub(crate) fn projects(&self) -> BTreeSet<&'t TreePath> {
        self.wanted
            .iter()
            .filter_map(|wanted| match wanted {
                Wanted::Project { path, .. } => Some(*path),
                Wanted::Code { .. } | Wanted::Unread { .. } => None,
            })
            .collect()
    }

    /// Returns each file of the codebase, by the path at which it stands, with the path of the file whose bytes it holds, in the order of the paths.
    pub(crate) fn bytes_of(&self) -> Vec<(String, TreePath)> {
        self.wanted
            .iter()
            .filter_map(|wanted| match wanted {
                Wanted::Code { path, of } | Wanted::Unread { path, of } => {
                    Some((path.clone(), (*of).clone()))
                }
                Wanted::Project { .. } => None,
            })
            .collect()
    }

    /// Returns what the codebase listed says, with `projects`, what each project's file states, the files that `unread` names, those not admitted and those capped, what `loading` names, the files that install names and the calls whose names their files do not work out, and `contents`, the content id of each file that linking reads.
    pub(crate) fn said(
        &self,
        projects: Vec<Stated>,
        unread: (Vec<String>, Vec<String>),
        loading: (Vec<String>, Vec<UnresolvedCall>),
        contents: BTreeMap<TreePath, [u8; 32]>,
    ) -> Said {
        let (not_admitted, capped) = unread;
        let (installers, unresolved) = loading;
        Said {
            bytes_of: self.bytes_of(),
            left_out: self.left_out.clone(),
            cut: self.cut,
            projects,
            unfounded: self.unfounded.clone(),
            not_admitted,
            capped,
            installers,
            unresolved,
            contents,
        }
    }
}

/// Holds what a codebase as read says beside its files' facts: what a profile reads of it with its graph, and what a kept graph keeps of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    /// Each file of the codebase with the path of the file whose bytes it holds, in the order of the paths.
    pub(crate) bytes_of: Vec<(String, TreePath)>,
    /// What the tree holds and the codebase leaves out.
    pub(crate) left_out: LeftOut,
    /// Whether the reading of the tree through its links is cut at the bound.
    pub(crate) cut: bool,
    /// Each project, with what its file states of its roots, in the order of the paths of those files.
    pub(crate) projects: Vec<Stated>,
    /// Each `pyproject.toml` at a path through a link, with the path at which the tree lists the file whose bytes it holds.
    pub(crate) unfounded: Vec<(TreePath, TreePath)>,
    /// The paths of the files that are not admitted, in the order of the paths.
    pub(crate) not_admitted: Vec<String>,
    /// The paths of the capped files, in the order of the paths.
    pub(crate) capped: Vec<String>,
    /// The paths of the files that install names (2.62 of `docs/spec/graph.md`), in the order of the paths.
    pub(crate) installers: Vec<String>,
    /// Each call that loads a module whose name its file does not work out (2.86 of `docs/spec/graph.md`), each once, in the order of the paths, then of the lines, then of what is called.
    pub(crate) unresolved: Vec<UnresolvedCall>,
    /// The content id of the bytes of each file that linking reads, by the path at which the tree lists it.
    pub(crate) contents: BTreeMap<TreePath, [u8; 32]>,
}

impl Said {
    /// Returns each file of the codebase, by its path, with the path of the file whose bytes it holds.
    pub(crate) fn files(&self) -> BTreeMap<&str, &TreePath> {
        self.bytes_of
            .iter()
            .map(|(path, of)| (path.as_str(), of))
            .collect()
    }

    /// Returns how many files of the codebase stand at paths through links: those that hold the bytes of a file at another path (1.57 and 1.58 of `docs/spec/graph.md`).
    pub(crate) fn through_links(&self) -> usize {
        self.bytes_of
            .iter()
            .filter(|(path, of)| path.as_bytes() != of.as_bytes())
            .count()
    }
}
