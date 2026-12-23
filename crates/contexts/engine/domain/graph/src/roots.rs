// SPDX-License-Identifier: MIT OR Apache-2.0
//! What finding the roots of a codebase gives: the roots as given, or each project with how it is rooted, at the roots that it states, each judged by the path that its file gives for it, at those inferred, or passed over, with the stated roots dropped and why (1.15 to 1.20 and 1.32 of `docs/spec/graph.md`).
//!
//! Nothing here reads a file: the codebase's files are given by their
//! paths, each project by its folder, and what a project's
//! `pyproject.toml` says of its roots is given with the project.
//! `roots/folders.rs` holds the judgment: which folders hold a file, the
//! root inferred for a project, and how a project is rooted.

use std::fmt;

use crate::link::TOP;

mod folders;

use folders::Folders;

/// The file that makes a folder a project, and that states its roots.
const PYPROJECT: &str = "pyproject.toml";

/// How a root was found.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// It was given, by an option or by the engine's own configuration.
    Given,
    /// A project states it, in the file at this path.
    Stated(String),
    /// It was inferred from a project's files.
    Inferred,
}

/// A root, with its source.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Root {
    /// The root: the path of a folder from the top, or [`TOP`] for the
    /// top itself.
    pub folder: String,
    /// How it was found.
    pub source: Source,
}

/// A root that a project's file states, with the path judged for it, as
/// whoever read the file gives both (1.29, 1.32). The path judged is the
/// root itself or a path under it: no value is made of any other pair.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StatedRoot {
    /// The root: the path of a folder from the tree's top, or [`TOP`].
    root: String,
    /// The path judged for it, from the tree's top: the root itself, or a
    /// path under it at which the codebase must hold a file for the root
    /// to be one, a folder or one file.
    judged: String,
}

impl StatedRoot {
    /// Returns the root `root` as a file states it where the path judged
    /// for it is the root itself.
    #[must_use]
    pub fn itself(root: &str) -> Self {
        Self {
            root: root.to_owned(),
            judged: root.to_owned(),
        }
    }

    /// Returns the root `root` as a file states it with `judged` as the
    /// path judged for it; none where `judged` is neither the root nor a
    /// path under it.
    #[must_use]
    pub fn judged_by(root: &str, judged: &str) -> Option<Self> {
        folders::at_or_under(root, judged).then(|| Self {
            root: root.to_owned(),
            judged: judged.to_owned(),
        })
    }

    /// Returns the root: the path of a folder from the tree's top, or
    /// [`TOP`].
    #[must_use]
    pub fn root(&self) -> &str {
        &self.root
    }

    /// Returns the path judged for the root, from the tree's top: the
    /// root itself, or a path under it.
    #[must_use]
    pub fn judged(&self) -> &str {
        &self.judged
    }
}

/// What a project's `pyproject.toml` says of where its modules are, as
/// whoever read the file gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum States {
    /// Nothing, or the project has no such file: its roots are inferred.
    #[default]
    Nothing,
    /// These roots, each with the path judged for it, in the order
    /// stated.
    Roots(Vec<StatedRoot>),
    /// Its layout, in a form that this version does not read (1.31).
    NotRead,
    /// The file is invalid (1.30).
    Invalid,
}

/// A root that a project's file states, dropped: the codebase holds no
/// file at the path judged for it, and nothing else changes (1.32 of
/// `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dropped {
    /// The project's folder: a path from the top, or [`TOP`] for the top
    /// itself.
    pub project: String,
    /// The root dropped: the path of a folder from the top.
    pub root: String,
    /// The path judged for it: the root itself, or a path under it.
    pub judged: String,
}

/// Why a project is passed over: its file gives no roots to judge, and
/// its roots are inferred (1.19).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// Its file is of a form that this version does not read.
    NotRead,
    /// Its file is invalid.
    Invalid,
}

/// A project passed over, with why.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Passed {
    /// The project's folder: a path from the top, or [`TOP`] for the top
    /// itself.
    pub project: String,
    /// Why it is passed over.
    pub why: Why,
}

/// How one project is rooted as the roots are found: one of three, and
/// no other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rooted {
    /// At roots that its file states: at least one of them is not
    /// dropped.
    Stated {
        /// The first root that its file states and that is not dropped.
        root: String,
        /// The other roots that it states and that are not dropped, in
        /// the order stated, each once.
        more: Vec<String>,
        /// The roots that it states and that are dropped, each with the
        /// path judged for it, in the order stated, once for each path
        /// judged, however often it is stated with that path.
        dropped: Vec<StatedRoot>,
    },
    /// At the roots inferred from its own files: its file states
    /// nothing, or each root that it states is dropped.
    Inferred {
        /// The roots inferred, in their order: the project's own folder,
        /// and then its folder `src` where a file of the project stands
        /// under it.
        roots: Vec<String>,
        /// The roots that its file states, each dropped, with the path
        /// judged for it, in the order stated, once for each path judged;
        /// none where it states nothing.
        dropped: Vec<StatedRoot>,
    },
    /// At the roots inferred from its own files, the project passed
    /// over: its file gives no roots to judge.
    PassedOver {
        /// The roots inferred, in their order, as of
        /// [`Rooted::Inferred`].
        roots: Vec<String>,
        /// Why it is passed over.
        why: Why,
    },
}

/// What finding a codebase's roots gives: the roots as they were given,
/// or each project with how it is rooted. The codebase's roots in their
/// order, the stated roots dropped and the projects passed over are each
/// read from it, by [`Found::roots`], [`Found::dropped`] and
/// [`Found::passed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The roots that were given, in the order given: nothing is stated
    /// or inferred beside them, and no project is read.
    Given(Vec<String>),
    /// Each project's folder, the top first and then in the order of
    /// their paths, with how the project is rooted.
    Projects(Vec<(String, Rooted)>),
}

/// Returns the roots that the project at `project` gives, rooted as
/// `rooted` says, in its order: those that its file states, each with
/// that file as its source, or those inferred.
fn given_by(project: &str, rooted: &Rooted) -> Vec<Root> {
    match rooted {
        Rooted::Stated { root, more, .. } => {
            let file = joined(project, PYPROJECT);
            let stated = std::iter::once(root).chain(more);
            stated
                .map(|folder| Root {
                    folder: folder.clone(),
                    source: Source::Stated(file.clone()),
                })
                .collect()
        }
        Rooted::Inferred { roots, .. } | Rooted::PassedOver { roots, .. } => roots
            .iter()
            .map(|folder| Root {
                folder: folder.clone(),
                source: Source::Inferred,
            })
            .collect(),
    }
}

impl Found {
    /// Returns the codebase's roots, in their order, each with its
    /// source: those given; or each project's in turn. A folder that
    /// stands twice, in what was given or in what the projects give, is
    /// one root, at its first place and with the source that it has
    /// there.
    #[must_use]
    pub fn roots(&self) -> Vec<Root> {
        let listed: Vec<Root> = match self {
            Self::Given(folders) => folders
                .iter()
                .map(|folder| Root {
                    folder: folder.clone(),
                    source: Source::Given,
                })
                .collect(),
            Self::Projects(projects) => projects
                .iter()
                .flat_map(|(project, rooted)| given_by(project, rooted))
                .collect(),
        };
        let mut roots: Vec<Root> = Vec::new();
        for root in listed {
            if !roots.iter().any(|held| held.folder == root.folder) {
                roots.push(root);
            }
        }
        roots
    }

    /// Returns the stated roots dropped, each with its project, in the
    /// order of the projects and then in the order stated; none where
    /// roots were given.
    #[must_use]
    pub fn dropped(&self) -> Vec<Dropped> {
        let Self::Projects(projects) = self else {
            return Vec::new();
        };
        let mut all = Vec::new();
        for (project, rooted) in projects {
            let dropped: &[StatedRoot] = match rooted {
                Rooted::Stated { dropped, .. } | Rooted::Inferred { dropped, .. } => dropped,
                Rooted::PassedOver { .. } => &[],
            };
            all.extend(dropped.iter().map(|stated| Dropped {
                project: project.clone(),
                root: stated.root.clone(),
                judged: stated.judged.clone(),
            }));
        }
        all
    }

    /// Returns the projects passed over, each with why, in the order of
    /// the projects; none where roots were given.
    #[must_use]
    pub fn passed(&self) -> Vec<Passed> {
        let Self::Projects(projects) = self else {
            return Vec::new();
        };
        let over = |(project, rooted): &(String, Rooted)| match rooted {
            Rooted::PassedOver { why, .. } => Some(Passed {
                project: project.clone(),
                why: why.clone(),
            }),
            Rooted::Stated { .. } | Rooted::Inferred { .. } => None,
        };
        projects.iter().filter_map(over).collect()
    }
}

/// A project: a folder of the tree that holds a `pyproject.toml`. The
/// tree's top is a project whether it is given as one or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project<'given> {
    /// The project's folder: a path from the top, or [`TOP`] for the top
    /// itself.
    pub folder: &'given str,
    /// What its file says of where its modules are.
    pub states: States,
}

/// Why a codebase has no roots, and is not read: nothing is inferred in
/// the place of a root that was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfound {
    /// A root that was given holds no file of the codebase.
    Given {
        /// The root.
        root: String,
    },
    /// A project's folder is given twice, so that which of the two is
    /// read would depend on the order in which they were given.
    Twice {
        /// The project's folder.
        project: String,
    },
}

impl fmt::Display for Unfound {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Given { root } => write!(
                formatter,
                "The root `{root}` was given, and no file of the codebase stands under it. Give a folder that holds a file that ends in `.py`, or give no root."
            ),
            Self::Twice { project } => write!(
                formatter,
                "The project `{project}` is given twice. Give each project of the tree once."
            ),
        }
    }
}

impl std::error::Error for Unfound {}

/// Returns the path of `part` in `folder`.
pub(super) fn joined(folder: &str, part: &str) -> String {
    if folder == TOP {
        part.to_owned()
    } else {
        format!("{folder}/{part}")
    }
}

/// Returns what finding the roots of the codebase of `files` gives.
/// Where any root is `given`, those are the roots, each once, and nothing
/// is stated or inferred beside them. Otherwise each project is rooted
/// on its own, the top first and then `projects` in the order of their
/// paths:
/// the roots that it states, or those inferred from its own files, its
/// own folder and then its folder `src` where a file of the project
/// stands under it. Each root that a project states is judged alone, by
/// the path judged for it: it is a root where a file stands under that
/// path, or, where the path is not the root itself, is that path, and
/// where it is one by any of several paths; otherwise it is dropped,
/// once for each path judged, and kept with its project, and changes
/// nothing else. A project's root is
/// inferred where each root that it states is dropped, and where its
/// file is of a form not read or invalid, which passes it over and keeps
/// it with why. The codebase's roots in
/// their order are [`Found::roots`]: a folder that is found twice is one
/// root there, at its first place.
///
/// `files` are the codebase's files, each by its path from the top.
///
/// # Errors
///
/// Returns why the codebase has no roots: the first given root under
/// which no file of the codebase stands; or, where none is given, the
/// first project in their order whose folder is given twice.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Found, Project, Root, Rooted, Source, States, roots};
///
/// let files = ["app.py", "lib/src/kit/tool.py", "lib/tests/test_tool.py"];
/// let lib = Project { folder: "lib", states: States::Nothing };
///
/// let found = roots(&files, &[], &[lib])?;
///
/// let at = |project: &str, roots: &[&str]| {
///     let roots = roots.iter().map(|root| (*root).to_owned()).collect();
///     (project.to_owned(), Rooted::Inferred { roots, dropped: Vec::new() })
/// };
/// assert_eq!(found, Found::Projects(vec![at(".", &["."]), at("lib", &["lib", "lib/src"])]));
/// let inferred = |folder: &str| Root { folder: folder.to_owned(), source: Source::Inferred };
/// assert_eq!(found.roots(), [inferred("."), inferred("lib"), inferred("lib/src")]);
/// assert!(found.passed().is_empty() && found.dropped().is_empty());
/// # Ok::<(), ordy_graph::Unfound>(())
/// ```
pub fn roots(files: &[&str], given: &[&str], projects: &[Project<'_>]) -> Result<Found, Unfound> {
    let folders = Folders::of(files, projects);
    if let Some(none) = given.iter().find(|root| !folders.holds(root)) {
        return Err(Unfound::Given {
            root: (*none).to_owned(),
        });
    }
    if !given.is_empty() {
        let mut once: Vec<String> = Vec::new();
        for root in given {
            if !once.iter().any(|held| held == root) {
                once.push((*root).to_owned());
            }
        }
        return Ok(Found::Given(once));
    }
    let top = Project {
        folder: TOP,
        states: States::Nothing,
    };
    let mut ordered: Vec<&Project<'_>> = projects.iter().collect();
    if !projects.iter().any(|project| project.folder == TOP) {
        ordered.push(&top);
    }
    ordered.sort_by_key(|project| (project.folder != TOP, project.folder));
    let twice = ordered.windows(2).find_map(|pair| match pair {
        [first, second] if first.folder == second.folder => Some(first.folder),
        _ => None,
    });
    if let Some(project) = twice {
        return Err(Unfound::Twice {
            project: project.to_owned(),
        });
    }
    let rooted = |project: &Project<'_>| (project.folder.to_owned(), folders.rooted(project));
    Ok(Found::Projects(ordered.into_iter().map(rooted).collect()))
}

#[cfg(test)]
mod tests;
