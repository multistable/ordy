// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders of a codebase as its roots are found: which hold a file, whether the codebase holds a file at the path judged for a stated root, the roots inferred for a project, and how a project is rooted (1.17 to 1.19 and 1.32 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::{Project, Rooted, StatedRoot, States, Why, joined};
use crate::link::TOP;

/// The files and the folders of a codebase: its files, the folders under
/// which one stands, and, for each project, whether a file of its own
/// stands under its `src`.
pub(super) struct Folders<'given> {
    /// Every file of the codebase, by its path.
    files: BTreeSet<&'given str>,
    /// Every folder under which a file of the codebase stands.
    holding: BTreeSet<&'given str>,
    /// Whether the codebase holds a file.
    any: bool,
    /// For each project's folder, whether a file of the project stands
    /// under its folder `src`.
    with_src: BTreeMap<&'given str, bool>,
}

/// Returns whether `judged` is `root` or a path under it, both from the
/// tree's top: under it, each part after the root's is a name, none
/// empty and none `.` or `..`.
pub(super) fn at_or_under(root: &str, judged: &str) -> bool {
    let rest = if root == TOP {
        Some(judged)
    } else {
        judged
            .strip_prefix(root)
            .and_then(|rest| rest.strip_prefix('/'))
    };
    judged == root
        || rest.is_some_and(|rest| rest.split('/').all(|part| !matches!(part, "" | "." | "..")))
}

impl<'given> Folders<'given> {
    /// Returns the folders of the codebase of `files`, with `projects`
    /// and the top as its projects. A file is of the deepest project that
    /// it stands under.
    pub(super) fn of(files: &[&'given str], projects: &[Project<'given>]) -> Self {
        let mut with_src: BTreeMap<&str, bool> = projects
            .iter()
            .map(|project| (project.folder, false))
            .collect();
        with_src.entry(TOP).or_insert(false);
        let mut holding = BTreeSet::new();
        for file in files {
            let above: Vec<&str> = file
                .match_indices('/')
                .filter_map(|(at, _)| file.get(..at))
                .collect();
            holding.extend(above.iter().copied());
            let project = above
                .iter()
                .rev()
                .find(|folder| with_src.contains_key(*folder))
                .map_or(TOP, |folder| *folder);
            let src = joined(project, "src");
            let under_src = above.iter().any(|folder| *folder == src);
            if let Some(found) = with_src.get_mut(project) {
                *found |= under_src;
            }
        }
        Self {
            files: files.iter().copied().collect(),
            holding,
            any: !files.is_empty(),
            with_src,
        }
    }

    /// Returns whether a file of the codebase stands under `folder`.
    pub(super) fn holds(&self, folder: &str) -> bool {
        if folder == TOP {
            self.any
        } else {
            self.holding.contains(folder)
        }
    }

    /// Returns whether the codebase holds a file at the path judged for
    /// `stated`: a file stands under that path, or, where the path is not
    /// the root itself, is that path. A root is a folder, so the path of
    /// a file that is judged as a root holds none.
    fn judged(&self, stated: &StatedRoot) -> bool {
        self.holds(&stated.judged)
            || (stated.judged != stated.root && self.files.contains(stated.judged.as_str()))
    }

    /// Returns the roots inferred for the project at `folder`, in their
    /// order: the project's own folder, and then its folder `src`, where a
    /// file of the project stands under it.
    fn inferred(&self, folder: &str) -> Vec<String> {
        let mut roots = vec![folder.to_owned()];
        if self.with_src.get(folder).copied().unwrap_or(false) {
            roots.push(joined(folder, "src"));
        }
        roots
    }

    /// Returns how `project` is rooted: each root that it states is
    /// judged alone, by the path judged for it, a root of its own, once,
    /// where the codebase holds a file there by any of the paths that it
    /// is stated with, and dropped otherwise, once for each path judged,
    /// however often it is stated with that path; where each root that it
    /// states is dropped, its roots are those inferred from its own
    /// files; and it is passed over where its file is of a form not read
    /// or invalid.
    pub(super) fn rooted(&self, project: &Project<'_>) -> Rooted {
        let roots = self.inferred(project.folder);
        let stated = match &project.states {
            States::Roots(stated) => stated.as_slice(),
            States::Nothing => &[],
            States::NotRead => {
                return Rooted::PassedOver {
                    roots,
                    why: Why::NotRead,
                };
            }
            States::Invalid => {
                return Rooted::PassedOver {
                    roots,
                    why: Why::Invalid,
                };
            }
        };
        let is_root = |root: &str| {
            stated
                .iter()
                .any(|one| one.root == root && self.judged(one))
        };
        let (mut held, mut dropped): (Vec<String>, Vec<StatedRoot>) = (Vec::new(), Vec::new());
        for one in stated {
            if !is_root(&one.root) {
                if !dropped.contains(one) {
                    dropped.push(one.clone());
                }
            } else if !held.contains(&one.root) {
                held.push(one.root.clone());
            }
        }
        let mut held = held.into_iter();
        match held.next() {
            Some(first) => Rooted::Stated {
                root: first,
                more: held.collect(),
                dropped,
            },
            None => Rooted::Inferred { roots, dropped },
        }
    }
}
