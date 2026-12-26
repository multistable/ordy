// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree read into the codebase as read: the tree read through its links and listed, each file of the codebase by each path at which it stands, with its facts, each project's file read, and what the tree holds and the codebase leaves out.

use std::borrow::Cow;
use std::collections::BTreeMap;

use facts::{ContentId, Extractor, Facts, Header, ParseStatus};
use ports::{Cache, NotATree, Parser, Projects, ReadThrough, Reading, Tree, TreeError, TreePath};

use super::facts::{Hashed, Read, ahead, kept_unread};
use super::listed::{Listed, Said, Wanted, beside};
use super::readers::{NoReader, Readers};
#[cfg(test)]
use super::threads::Threads;
use crate::profile::LeftOut;

/// Holds a codebase as read from a tree: each of its files by path, with its facts, in the order of the paths; and what the tree holds and the codebase leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AsRead {
    /// Each file of the codebase, by the path at which it stands, its own or a path through a link, with what it says.
    pub(crate) files: Vec<(String, Facts)>,
    /// Each file of the codebase with the path of the file whose bytes it holds: its own, for a file that the tree lists (1.69 of `docs/spec/graph.md`), in the order of `files`.
    pub(crate) bytes_of: Vec<(String, TreePath)>,
    /// What the tree holds and the codebase leaves out.
    pub(crate) left_out: LeftOut,
    /// Whether the reading of the tree through its links is cut at the bound, as that reading says it (1.73 there).
    pub(crate) cut: bool,
    /// Each project, a folder in which the tree lists a file `pyproject.toml`, with what its file states of its roots, in the order of the paths of those files.
    pub(crate) projects: Vec<Stated>,
    /// Each `pyproject.toml` at a path through a link, which founds no project, with the path at which the tree lists the file whose bytes it holds (1.76 there), in the order of their paths.
    pub(crate) unfounded: Vec<(TreePath, TreePath)>,
    /// The content id of the bytes of each path that was read, each file of the codebase's and each project's file's, by the path at which the tree lists it: those of the bytes that the facts and the reading were taken from.
    pub(crate) contents: BTreeMap<TreePath, ContentId>,
}

/// Says why a tree is not read into a codebase.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotRead {
    /// The tree refused: its entries, or the bytes of a file, cannot be read.
    Tree(TreeError),
    /// The entries that the tree lists are no tree's (1.74 of `docs/spec/graph.md`).
    NotATree(NotATree),
    /// The system gave no thread to read the files on.
    NoReader(NoReader),
}

impl From<TreeError> for NotRead {
    fn from(refused: TreeError) -> Self {
        Self::Tree(refused)
    }
}

impl From<NotATree> for NotRead {
    fn from(refused: NotATree) -> Self {
        Self::NotATree(refused)
    }
}

/// Holds a project of the codebase as read: its folder, the path of its file, and what the file states of its roots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stated {
    /// The project's folder, a path from the top: `.` for the top.
    pub(crate) folder: String,
    /// The path of its `pyproject.toml`, from the top.
    pub(crate) file: String,
    /// What the file states of its roots.
    pub(crate) reading: Reading,
}

impl AsRead {
    /// Returns the paths of the files that are not admitted: their bytes are not UTF-8, they declare an encoding other than UTF-8, or the grammar refuses them at one place or more.
    pub(crate) fn not_admitted(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|(_, facts)| !matches!(facts.header.parse, ParseStatus::Valid))
            .map(|(path, _)| path.clone())
            .collect()
    }

    /// Returns the paths of the capped files, each read but for its part past a cap.
    pub(crate) fn capped(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|(_, facts)| !facts.header.caps.is_empty())
            .map(|(path, _)| path.clone())
            .collect()
    }

    /// Returns the paths of the files that install names (2.62 of `docs/spec/graph.md`).
    pub(crate) fn installers(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|(_, facts)| facts.installs)
            .map(|(path, _)| path.clone())
            .collect()
    }

    /// Returns what the codebase as read says beside its files' facts, with `unresolved`, the calls that load a module whose name their file does not work out, as linking read them (2.86 of `docs/spec/graph.md`).
    pub(crate) fn said(&self, unresolved: Vec<graph::UnresolvedCall>) -> Said {
        Said {
            bytes_of: self.bytes_of.clone(),
            left_out: self.left_out.clone(),
            cut: self.cut,
            projects: self.projects.clone(),
            unfounded: self.unfounded.clone(),
            not_admitted: self.not_admitted(),
            capped: self.capped(),
            installers: self.installers(),
            unresolved,
            contents: self
                .contents
                .iter()
                .map(|(path, content)| (path.clone(), *content.bytes()))
                .collect(),
        }
    }
}

/// Returns the facts of a file that the build does not read, under `extractor`: a file admitted whole that imports, defines and says nothing, as linking reads a file that it is given no facts of.
fn nothing(extractor: Extractor) -> Facts {
    Facts {
        header: Header {
            extractor,
            content: ContentId::of(&[]),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

/// Returns the codebase that `tree` holds, read through its links and listed, and read as [`read_listed`] reads it: the one reading of a tree, as the build's tests ask for it.
///
/// # Errors
///
/// [`NotRead::Tree`], the tree's own refusal, when its entries, or the
/// bytes of one of the codebase's files or of a project's file, cannot be
/// read; [`NotRead::NotATree`], when the entries that it lists are no
/// tree's (1.74); [`NotRead::NoReader`], where the system gives no thread
/// to read on.
#[cfg(test)]
pub(crate) fn read(
    tree: &(impl Tree + Sync),
    parser: &(impl Parser + Sync),
    projects: &impl Projects,
    threads: Threads,
    cache: Option<&impl Cache>,
) -> Result<AsRead, NotRead> {
    let entries = tree.entries()?;
    let through = ports::read_through(&entries)?;
    let readers = Readers::new(threads, parser.stack());
    read_listed(
        &super::listed::listed(&through),
        &through,
        tree,
        parser,
        projects,
        &readers,
        (cache, Read::new()),
    )
}

/// Returns the codebase that `listed` lists of `through`, the tree `tree` read through its links, each of its files read by `parser` on `readers`, or taken from `cache` where one is given and holds it, and each project's file by `projects`, where `before` is `cache` and `hashed`; a file that `hashed` holds was read before, for the key of a kept graph, and is not read again where what it gave is enough.
///
/// The tree's entries are read through their links by
/// [`read_through`](ports::read_through), from the entries alone (1.33 of
/// `docs/spec/graph.md`), and the codebase is what then stands (1.12).
/// Its files are the files that stand, each at each path at which it
/// stands, whose name there ends in `.py` and holds one character at least
/// before it, and whose path is text (1.13, 1.67); each is kept with the
/// path of the file whose bytes it holds (1.69). A link that the reading
/// leaves out, with why, a nested tree, and such a file whose path is no
/// text are left out, each at each path at which it stands, by that path
/// as the tree writes a path (1.14, 1.70 to 1.72); every other file is no
/// file of the codebase, and is neither read nor left out. The codebase
/// says whether the reading is cut at the bound (1.73).
///
/// The bytes of a file are asked of the tree by the path at which the
/// tree lists it, never by a path through a link, which no tree answers
/// for; and they are read, and their facts extracted, once for each file
/// whose bytes are held, at however many paths it stands, and never again
/// where `hashed` holds what they gave: its content id, which takes the
/// facts kept for it, and the bytes where they were kept, each let go once
/// its facts are made; a file that `hashed` holds without its bytes, as a
/// key's hashing keeps a file whose bytes a kept record holds, is read a
/// second time where the cache holds no facts for its content id. They are read
/// ahead, on `readers`, and kept by path: the codebase,
/// and the refusal where one file's bytes cannot be read, are the same
/// however many readers read them, and the refusal is the one for the
/// first such file in the order of the paths, as one thread meets it.
/// Each file's facts are kept in `cache`, those that it gave or those
/// read, so that what is kept is what this codebase holds; and what the
/// cache gives is taken only where it is the parser's, so that the
/// codebase is the same whatever the cache holds. A file that `listed`
/// leaves unread is not read: it stands, with facts that say nothing, and
/// no content id; and the facts that the cache trusts for its stamp are
/// kept again, on `readers`, so that the next run that reads it reads no
/// file whose bytes did not change.
///
/// A folder in which the tree lists a file `pyproject.toml`, and whose
/// path is text, is a project (1.15, 1.75), and its file is read for what
/// it states of its roots, with the paths that are text of every file
/// that stands, and with what stands beside it in its folder: which of
/// them a reading asks of is the reader's own (1.23 to 1.31, 1.78). A
/// `pyproject.toml` at a path through a link founds no project, is not
/// read, and is kept with the path at which the tree lists the file whose
/// bytes it holds (1.76).
///
/// # Errors
///
/// [`NotRead::Tree`], the tree's own refusal, when the bytes of one of
/// the codebase's files or of a project's file cannot be read;
/// [`NotRead::NoReader`], where the system gave no thread to read them on.
pub(crate) fn read_listed(
    listed: &Listed<'_>,
    through: &ReadThrough<'_>,
    tree: &(impl Tree + Sync),
    parser: &(impl Parser + Sync),
    projects: &impl Projects,
    readers: &Readers,
    before: (Option<&impl Cache>, Read<'_>),
) -> Result<AsRead, NotRead> {
    let (cache, mut hashed) = before;
    let mut ahead = ahead(tree, parser, &listed.files, readers, cache, &mut hashed)
        .map_err(NotRead::NoReader)?;
    if let Some(cache) = cache {
        let unread = listed.unread();
        readers
            .each(&unread, &|path| kept_unread(tree, cache, path))
            .map_err(NotRead::NoReader)?;
    }
    // The place in `files` of the first file read that holds the bytes of each listed file: a second path of those bytes takes its facts from there.
    let mut first: BTreeMap<&TreePath, usize> = BTreeMap::new();
    let mut files: Vec<(String, Facts)> = Vec::new();
    let (mut bytes_of, mut stated, mut contents) = (Vec::new(), Vec::new(), BTreeMap::new());
    for wanted in &listed.wanted {
        match wanted {
            Wanted::Code { path, of } => {
                let read = first.get(*of).and_then(|place| files.get(*place));
                let facts = match (read, ahead.remove(*of)) {
                    (Some((_, facts)), _) => facts.clone(),
                    (None, Some(read)) => read?,
                    // Every file that the codebase holds was read ahead; one that was not is read here, as it would be by one thread.
                    (None, None) => parser.facts(&tree.bytes(of)?),
                };
                contents.insert((*of).clone(), facts.header.content);
                first.entry(*of).or_insert(files.len());
                files.push((path.clone(), facts));
                bytes_of.push((path.clone(), (*of).clone()));
            }
            Wanted::Unread { path, of } => {
                files.push((path.clone(), nothing(parser.extractor())));
                bytes_of.push((path.clone(), (*of).clone()));
            }
            Wanted::Project { folder, file, path } => {
                let beside = beside(through, folder);
                let (content, bytes) = if let Some(Hashed {
                    content,
                    bytes: Some(bytes),
                }) = hashed.get(*path)
                {
                    (*content, Cow::Borrowed(bytes.as_slice()))
                } else {
                    let bytes = tree.bytes(path)?;
                    (ContentId::of(&bytes), Cow::Owned(bytes))
                };
                contents.insert((*path).clone(), content);
                let reading = projects.reading(folder, &bytes, &listed.standing, &beside);
                stated.push(Stated {
                    folder: folder.clone(),
                    file: file.clone(),
                    reading,
                });
            }
        }
    }
    Ok(AsRead {
        files,
        bytes_of,
        left_out: listed.left_out.clone(),
        cut: listed.cut,
        projects: stated,
        unfounded: listed.unfounded.clone(),
        contents,
    })
}
