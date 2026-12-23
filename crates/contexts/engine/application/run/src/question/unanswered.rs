// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a question has no answer: what the folder asked of, its working tree or its graph gives.

use std::fmt;

use ports::TreeError;

/// Names why a question has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unanswered {
    /// The folder asked of is not there, or is no folder.
    NoSuchFolder {
        /// The folder that was asked of, as it was given.
        folder: String,
    },
    /// The folder asked of is in no repository.
    NoRepository {
        /// The folder that was asked of, as it was given.
        folder: String,
    },
    /// The folder asked of lies inside a repository and is not its top.
    InsideRepository {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The top folder of the repository.
        top: String,
        /// Whether `top` is the folder as the system gives it, every link
        /// resolved; where the system could not resolve it, it is the
        /// folder as it was found, which may hold the words by which the
        /// caller reached it.
        resolved: bool,
    },
    /// The folder asked of is a repository with no working tree, or lies inside one.
    BareRepository {
        /// The folder that was asked of, as it was given.
        folder: String,
    },
    /// The folder asked of, or what it holds, could not be read.
    Unreadable {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// Why it could not be read, in the words of what refused.
        why: String,
    },
    /// The entries that the tree at the folder asked of lists are no tree's.
    NotATree {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The first path, in the order of paths, that is listed twice or beneath a path at which an entry stands, as the tree writes a path.
        path: String,
        /// Whether the path is listed twice; where it is not, it is listed beneath a path at which an entry stands.
        twice: bool,
    },
    /// No revision of the name asked is in the repository's history, which is whole.
    NoSuchRevision {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The name of the revision, as it was given.
        revision: String,
    },
    /// No revision of the name asked is in the repository's history, which is cut, as a shallow clone's is: the revision may stand before the cut.
    ShallowHistory {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The name of the revision, as it was given.
        revision: String,
    },
    /// The repository holds the revision asked, and not every object beneath it, as a clone made with a filter does not.
    MissingObjects {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The history's own id of the revision.
        revision: String,
        /// The path whose object is absent, as the tree writes a path; none for the top's own tree.
        path: Option<String>,
    },
    /// The repository holds the revision asked, and it records a path that no checkout can hold, as git refuses to check one out.
    InvalidPath {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The history's own id of the revision.
        revision: String,
        /// The path, as the tree writes a path, each byte that is no UTF-8 written as `\x` and its two hexadecimal digits.
        path: String,
        /// Why no checkout can hold it, with no full stop.
        why: String,
    },
    /// The top holds both an `ordy.toml` and a `[tool.ordy]` table, so that no one configuration gives the codebase's roots.
    TwoConfigurations {
        /// The folder that was asked of, as it was given.
        folder: String,
    },
    /// The configuration at the top gives no roots to read the codebase under: its file is no TOML, holds `tool.ordy` in another shape than a table, or is a link left out, `ordy.toml` is a folder, or its key `roots` is at fault (1.16 of `docs/spec/graph.md`).
    InvalidConfiguration {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The file, by its path from the top.
        file: String,
        /// The line of the file at which it is at fault, from 1; none where the fault is the file's own, as a link's.
        line: Option<u32>,
        /// Why, in the reader's words, which quote the file's texts.
        why: crate::Because,
    },
    /// The graph of the files that were read could not be built, or their roots could not be found: a fault of the engine's own, and none of the files.
    Unbuilt {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// What made no graph.
        why: String,
    },
}

impl fmt::Display for Unanswered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchFolder { folder } => write!(
                formatter,
                "`{folder}` names no folder. Ask of a folder that is there."
            ),
            Self::NoRepository { folder } => write!(
                formatter,
                "`{folder}` is in no repository. Ask of the top of a repository's working tree."
            ),
            Self::InsideRepository { folder, top, .. } => write!(
                formatter,
                "`{folder}` lies inside the repository whose top is `{top}`. Ask of that top."
            ),
            Self::BareRepository { folder } => write!(
                formatter,
                "`{folder}` is a repository with no working tree, or lies inside one. Ask of the top of a working tree."
            ),
            Self::Unreadable { folder, why } => write!(
                formatter,
                "`{folder}`, or what it holds, could not be read: {why}. Mend what refused, and ask again."
            ),
            Self::NotATree {
                folder,
                path,
                twice,
            } => write!(
                formatter,
                "The tree at `{folder}` lists `{path}` {}. Mend what lists it, and ask again.",
                if *twice {
                    "twice"
                } else {
                    "beneath a file, a link or a nested tree"
                }
            ),
            Self::NoSuchRevision { folder, revision } => write!(
                formatter,
                "The repository at `{folder}` holds no revision `{revision}`. Name a revision that it holds."
            ),
            Self::ShallowHistory { folder, revision } => write!(
                formatter,
                "The history of the repository at `{folder}` is cut and holds no revision `{revision}`. Fetch the history back to it, or check the name."
            ),
            Self::MissingObjects {
                folder,
                revision,
                path,
            } => write!(
                formatter,
                "The repository at `{folder}` holds revision `{revision}` and not the object at `{}`. Fetch its objects, and ask again.",
                path.as_deref().unwrap_or(".")
            ),
            Self::InvalidPath {
                folder,
                revision,
                path,
                why,
            } => write!(
                formatter,
                "Revision `{revision}` of the repository at `{folder}` records `{path}`, which no checkout can hold: {why}. Name another revision."
            ),
            Self::TwoConfigurations { folder } => write!(
                formatter,
                "The top of `{folder}` holds both an `ordy.toml` and a `[tool.ordy]` table. Keep one of the two."
            ),
            Self::InvalidConfiguration {
                file, line, why, ..
            } => match line {
                Some(line) => write!(formatter, "`{file}`, line {line}: {why}"),
                None => write!(formatter, "`{file}`: {why}"),
            },
            Self::Unbuilt { folder, why } => write!(
                formatter,
                "The graph of `{folder}` could not be built. {why} Report it with what was asked."
            ),
        }
    }
}

impl std::error::Error for Unanswered {}

/// Returns why the question of the graph under `folder` has no answer, when its tree refused as `refused` says.
pub(crate) fn unanswered(folder: &str, refused: TreeError) -> Unanswered {
    let folder = folder.to_owned();
    match refused {
        TreeError::NoSuchFolder { .. } | TreeError::NotAFolder { .. } => {
            Unanswered::NoSuchFolder { folder }
        }
        TreeError::NoRepository { .. } => Unanswered::NoRepository { folder },
        TreeError::InsideRepository { top, resolved, .. } => Unanswered::InsideRepository {
            folder,
            top,
            resolved,
        },
        TreeError::NoWorkingTree { .. } => Unanswered::BareRepository { folder },
        TreeError::Unreadable { what, why } => Unanswered::Unreadable {
            folder,
            why: format!("{what}: {why}"),
        },
        TreeError::NoSuchRevision { revision } => Unanswered::NoSuchRevision { folder, revision },
        TreeError::Shallow { revision } => Unanswered::ShallowHistory { folder, revision },
        TreeError::MissingObjects { revision, path } => Unanswered::MissingObjects {
            folder,
            revision,
            path: path.map(|path| path.to_string()),
        },
        TreeError::InvalidPath {
            revision,
            path,
            why,
        } => Unanswered::InvalidPath {
            folder,
            revision,
            path,
            why,
        },
        refused @ (TreeError::Outside { .. }
        | TreeError::NoSuchFile { .. }
        | TreeError::NotAFile { .. }
        | TreeError::Beneath { .. }) => Unanswered::Unreadable {
            folder,
            why: refused.to_string(),
        },
    }
}
