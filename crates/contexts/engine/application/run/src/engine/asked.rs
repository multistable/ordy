// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which graph a question is asked of.

/// Names the graph that a question is asked of: the one of the files under a folder, as they stand or at a revision of its repository's history, with the roots that were given for it, and the cut that a profile asks of it too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    folder: String,
    roots: Vec<String>,
    revision: Option<String>,
    cut: Option<(String, String)>,
}

impl Asked {
    /// The folder that a question which names none is asked of: the current one.
    pub const HERE: &'static str = ".";

    /// Returns the graph of the current folder, [`Asked::HERE`].
    #[must_use]
    pub fn here() -> Self {
        Self::at(Self::HERE)
    }

    /// Returns the graph of the files under `folder`, a path as the caller gave it, whole.
    #[must_use]
    pub fn at(folder: impl Into<String>) -> Self {
        Self {
            folder: folder.into(),
            roots: Vec::new(),
            revision: None,
            cut: None,
        }
    }

    /// Returns the same question, with `roots` as the roots given for its graph, in their order, which is then the one order that is allowed for every file, each the path of a folder from the folder's top.
    #[must_use]
    pub fn with_roots(self, roots: impl IntoIterator<Item = String>) -> Self {
        Self {
            roots: roots.into_iter().collect(),
            ..self
        }
    }

    /// Returns the same question, asked of the files at the revision that `name` names in the history of the repository at its folder, as the history names its revisions, in place of the files as they stand.
    #[must_use]
    pub fn at_revision(self, name: impl Into<String>) -> Self {
        Self {
            revision: Some(name.into()),
            ..self
        }
    }

    /// Returns the same question, asking too what a typical change would be without what `--cut from --to to` takes, each set as it was given (13.8 of `docs/spec/profile.md`).
    #[must_use]
    pub fn with_cut(self, from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            cut: Some((from.into(), to.into())),
            ..self
        }
    }

    /// Returns the two sets of the cut asked, as they were given; none where none was.
    #[must_use]
    pub fn cut(&self) -> Option<(&str, &str)> {
        let (from, to) = self.cut.as_ref()?;
        Some((from, to))
    }

    /// Returns the name of the revision whose files are asked of; none where the files as they stand are.
    #[must_use]
    pub fn revision(&self) -> Option<&str> {
        self.revision.as_deref()
    }

    /// Returns the folder whose graph is asked of.
    #[must_use]
    pub fn folder(&self) -> &str {
        &self.folder
    }

    /// Returns the roots given for the graph, in their order; none when none was given.
    #[must_use]
    pub fn roots(&self) -> &[String] {
        &self.roots
    }
}
