// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states of its roots, as an adapter reads it.

/// Names a root that a project's file states, with the path judged for it (1.29 and 1.32 of `docs/spec/graph.md`).
///
/// A reader gives both and judges neither: whether the codebase holds a
/// file at the path judged, and so whether the root is one, is the
/// graph's to say. The path judged is the root itself or a path under
/// it: no value is made of any other pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatedRoot {
    /// The root: the path of a folder from the tree's top, or `.` for the
    /// top.
    root: String,
    /// The path judged for it, from the tree's top: the root itself, or a
    /// path under it at which the codebase must hold a file for the root
    /// to be one.
    judged: String,
}

/// Returns whether `judged` is `root` or a path under it, both from the
/// tree's top, `.` for the top: under it, each part after the root's is a
/// name, none empty and none `.` or `..`.
fn at_or_under(root: &str, judged: &str) -> bool {
    let rest = if root == "." {
        Some(judged)
    } else {
        judged
            .strip_prefix(root)
            .and_then(|rest| rest.strip_prefix('/'))
    };
    judged == root
        || rest.is_some_and(|rest| rest.split('/').all(|part| !matches!(part, "" | "." | "..")))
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
        at_or_under(root, judged).then(|| Self {
            root: root.to_owned(),
            judged: judged.to_owned(),
        })
    }

    /// Returns the root: the path of a folder from the tree's top, or `.`
    /// for the top.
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

/// Names what a project's `pyproject.toml` states of its roots (1.29 to 1.31 of `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// These roots, each with the path judged for it, in their order.
    Roots(Vec<StatedRoot>),
    /// Nothing that is read: the project's roots are inferred.
    Nothing,
    /// A form that this version does not read, with which thing makes it
    /// one, in the words of what read it: the project is passed over, and
    /// its root inferred (1.19, 1.31).
    NotRead(String),
    /// The file is invalid, for this why, in the words of what read it:
    /// the project is passed over, and its root inferred (1.19, 1.30).
    Invalid(String),
}
