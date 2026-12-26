// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository, opened by its top folder, and the working tree that it
//! gives.

use std::io::ErrorKind;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use gix::bstr::BString;
use gix::config::Source;
use gix::discover::DOT_GIT_DIR as DOT_GIT;
use ports::{Revisions, TreeError, WorkingTrees};

use super::configuration::judged;
use super::disk::Links;
use super::failure::written;
use super::fold::Fold;
use super::handle::GitTree;
use super::handle::Marks;
use super::refused::{elsewhere, inside, of_a_linked_tree, refused};

/// The setting of git's that names an exclude file.
const EXCLUDES: &str = "core.excludesFile";

/// The setting of git's that says whether the system has links: true
/// where it is not stated, and false where git, as it made the
/// repository, found that the system has none.
const LINKS: &str = "core.symlinks";

/// The setting by which a repository says whether the disk's mark that a
/// file may be run is one to read.
const MODES: &str = "core.fileMode";

/// The openings of a path that a configuration states which stand for a
/// place that git finds by who runs it, and that lies outside every
/// repository: a home, the asker's own or a user's by name, and the
/// folder of a git program.
const BY_WHO_ASKS: [&str; 2] = ["~", "%(prefix)/"];

/// The library's own key that names another file as a working tree's
/// index, stated here as naming the index's own name: git has no such
/// key, and reads the index where it stands.
const INDEX_WHERE_GIT_READS_IT: &str = "gitoxide.core.indexFile=index";

/// Returns how every repository is opened, whoever owns it: with the
/// repository's own configuration alone, and with the library's full
/// trust, enforced. So what that configuration states is honoured for
/// every asker, where the library would honour it for the owner alone
/// and pass over, for anyone else, the working tree that it names: one
/// repository gives one answer whoever asks. The library then asks
/// nothing of who owns the repository or its working tree.
///
/// Full trust starts no program and reads no file outside the
/// repository in what this crate asks of the library. Opening a
/// repository, reading its configuration and its index, giving an object
/// and matching a rule start none under any trust; the library's parts
/// that run a filter, an editor, a credential helper or a signing
/// program are not built; and the one program that an opening can
/// start, git itself, asked where the configuration of its installation
/// stands, is behind a permission that is denied here. What full trust
/// adds is what the configuration states: a working tree, for which the
/// folder asked is refused where it is another, after the system is
/// asked whether a folder stands there and where it resolves to; and, by
/// the library's own key, an index. A working tree that a `gitdir` file
/// states is never the library's to take: such a folder is refused
/// before the library opens it. That key is stated here after the
/// repository's own configuration, with the index's own name, so that
/// whatever a repository states under it changes nothing: neither
/// whether the repository opens, which an empty value would refuse, nor
/// which index is read, which `index.rs` reads where git does.
fn opening() -> gix::open::Options {
    gix::open::Options::isolated()
        .with_enforced_trust(gix::sec::Trust::Full)
        .config_overrides([INDEX_WHERE_GIT_READS_IT])
}

/// Returns whether the two places are one: spelled alike, or resolved to
/// one by the system, whatever link or spelling leads to each. Two
/// spellings that the system cannot resolve, as where a resolved path
/// passes its limit, are one only where they are alike.
fn same(one: &Path, other: &Path) -> bool {
    one == other
        || std::fs::canonicalize(one)
            .is_ok_and(|one| std::fs::canonicalize(other).is_ok_and(|other| one == other))
}

/// Holds one repository, which gives its working tree.
///
/// It is opened with the repository's own configuration alone, the file
/// `config` of its own folder, with the `config.worktree` of a working
/// tree where the repository keeps one, and nothing that either includes:
/// no variable of the environment and no configuration of a user or of
/// the machine is read, so that no exclude file, hook, filter, alias,
/// credential or address of theirs takes part, and one repository gives
/// one working tree whoever asks, and whoever owns it: every repository
/// is opened in one way. Each of the two files is judged before
/// the library opens anything, as `configuration.rs` says: one that is
/// not the repository's own to read refuses the repository, and is not
/// read.
///
/// The configuration is read once, when the repository is opened. The
/// exclude file that it states is looked for afresh by each working
/// tree.
pub struct Repository {
    /// The library's handle of the repository.
    inner: gix::Repository,
    /// The folder as it was given, which a refusal names.
    named: String,
    /// The top of the working tree, as an absolute path, or as the folder
    /// was given where the system refuses that path as too long; or
    /// nothing where the repository has no working tree.
    top: Option<PathBuf>,
    /// Which spellings of a name the repository holds to be one.
    fold: Fold,
    /// The path that its own configuration states as its exclude file,
    /// where it states one: each working tree takes it as a way from its
    /// top, and judges where it leads then.
    stated: Option<PathBuf>,
    /// How its own configuration says that a link of the index stands in
    /// the working tree.
    links: Links,
    /// What says of a tracked file that it may be run.
    marks: Marks,
}

impl Repository {
    /// Returns the repository whose top `folder` is, whose working tree
    /// ignores what the repository's own files name, and no file of a
    /// user's. A folder that is not absolute is read from where the
    /// process stands now, and from there ever after, by the path that it
    /// is written from the system's root; only where the system refuses
    /// that path as too long, as for a short path from a deep folder, is it
    /// read as it was given, and the process is not to move while the
    /// repository is read. A repository with no working tree, as a bare
    /// one, is opened by its own folder, and gives none.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchFolder`], when nothing stands at `folder`;
    /// [`TreeError::NotAFolder`], when what stands there is no folder;
    /// [`TreeError::InsideRepository`], with the top as the system gives it,
    /// its links resolved, or as it was found where the system cannot
    /// resolve it, when it is a folder inside a repository and not its top:
    /// a folder beneath the top, or the repository's own folder. The top
    /// is one that the folders give, a folder above the one asked, and
    /// never a path that a file states;
    /// [`TreeError::NoWorkingTree`], when it lies inside a repository that
    /// has no working tree;
    /// [`TreeError::NoRepository`], when it can be read and neither it nor
    /// a folder above it is a repository. A `.git` that git takes for no
    /// repository, an empty folder or a file that names none, makes its
    /// folder the top of none, which is refused by what stands above it.
    /// [`TreeError::Unreadable`], when the folder or the repository in it
    /// cannot be read, with the system's or the library's own text, as
    /// where the system refuses its path as too long, whatever stands
    /// there; when
    /// a folder above it holds a `.git` that cannot be read, and no
    /// repository stands nearer, by that folder's name; and when the
    /// repository names its objects otherwise than by SHA-1, which alone
    /// is read: such a repository is refused by the name of its format,
    /// and never read wrongly; and when its `config`, or a
    /// `config.worktree` that it reads, is reached from outside the
    /// repository, cannot be placed or read, or holds no configuration,
    /// by the name of that file and with nothing of what it holds; and
    /// when a file of the repository states its working tree elsewhere
    /// than the folders give, by the place of that file, its `config`,
    /// its `config.worktree` or the `gitdir` of a linked working tree's
    /// own folder, and never with the path that it states. A folder
    /// whose working tree a `gitdir` states, as the own folder of a
    /// linked working tree, is refused so whatever that file states,
    /// the folder itself too, as git gives no working tree there:
    /// nothing is asked of the path, and the library does not open it.
    /// Where such a folder stands as a `.git`, the folder above it and
    /// each folder beneath that one is refused by what the `.git`
    /// holds, as `of_a_linked_tree` says, and is given no top.
    pub fn open(folder: impl AsRef<Path>) -> Result<Self, TreeError> {
        let named = written(folder.as_ref());
        if folder.as_ref().as_os_str().is_empty() {
            return Err(TreeError::NoSuchFolder { folder: named });
        }
        let folder = whole(folder.as_ref());
        let what = || format!("The repository `{named}`");
        if let Some(stands) = judged(&folder)?.and_then(|taken| taken.names_its_tree) {
            return Err(of_a_linked_tree(&what(), stands));
        }
        let inner = gix::open_opts(folder.clone(), opening())
            .map_err(|error| refused(&folder, &named, &error))?;
        let top = match inner.workdir() {
            Some(stands) if same(stands, &folder) => Some(folder.clone()),
            Some(stands) if above_its_own(&folder, stands) => {
                return Err(inside(named, stands));
            }
            Some(_) => return Err(elsewhere(&what(), stating(&inner))),
            None => None,
        };
        let (fold, stated, links, marks) = {
            let own = inner.config_snapshot();
            let fold = Fold {
                case: own.boolean("core.ignoreCase").unwrap_or(false),
                composed: own.boolean("core.precomposeUnicode").unwrap_or(false),
            };
            let links = if own.boolean(LINKS).unwrap_or(true) {
                Links::AsLinks
            } else {
                Links::AsText
            };
            let marks = if cfg!(unix) && own.boolean(MODES).unwrap_or(true) {
                Marks::OfTheDisk
            } else {
                Marks::OfTheIndex
            };
            (fold, stated(own.string(EXCLUDES)), links, marks)
        };
        Ok(Self {
            inner,
            named,
            top,
            fold,
            stated,
            links,
            marks,
        })
    }

    /// Returns the repository's working tree: the files as they stand on
    /// disk. Each call gives a tree that looks at the disk afresh, and that
    /// lists on as many threads as the machine runs at once.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoWorkingTree`], when the repository has none, as a
    /// bare one; [`TreeError::Unreadable`], when its index is not its
    /// own to read or cannot be read, as `index.rs` says; and when the
    /// system will not say what stands on the way to its own
    /// `info/exclude` or to the exclude file that it states, or what
    /// such a way ends at cannot be read, as a folder cannot, or holds
    /// more than a file of rules may.
    pub fn working_tree(&self) -> Result<GitTree, TreeError> {
        self.listed_on(machine())
    }

    /// Returns the repository's working tree as [`Repository::working_tree`]
    /// does, listed on `threads` threads.
    fn listed_on(&self, threads: NonZeroUsize) -> Result<GitTree, TreeError> {
        match &self.top {
            Some(top) => GitTree::working(
                &self.inner,
                top.clone(),
                self.fold,
                self.stated.as_deref(),
                (self.links, self.marks),
                threads,
            ),
            None => Err(TreeError::NoWorkingTree {
                folder: self.named.clone(),
            }),
        }
    }
}

/// Gives the tree at each revision that the repository holds, read from
/// its objects, as [`FixedTree`](crate::FixedTree) says, and the commits
/// that a check is asked between, as `revision/merged.rs` says.
impl Revisions for Repository {
    type Tree = crate::FixedTree;

    fn tree(&self, name: &str) -> Result<crate::FixedTree, TreeError> {
        crate::revision::fixed(&self.inner, name)
    }

    fn commit(&self, name: &str) -> Result<String, TreeError> {
        crate::revision::commit(&self.inner, name)
    }

    fn made(&self, name: &str) -> Result<i64, TreeError> {
        crate::revision::made(&self.inner, name)
    }

    fn merge_bases(&self, one: &str, other: &str) -> Result<Vec<String>, TreeError> {
        crate::revision::merge_bases(&self.inner, one, other)
    }

    /// A history whose cut cannot be read is taken as whole, as a name is
    /// resolved (`named.rs`).
    fn is_cut(&self) -> bool {
        self.inner.is_shallow().unwrap_or(false)
    }

    fn first_parents(
        &self,
        name: &str,
        each: &mut dyn FnMut(Vec<String>) -> std::ops::ControlFlow<()>,
    ) -> ports::Walked {
        crate::revision::first_parents(&self.inner, name, each)
    }

    fn default_base(&self) -> Result<ports::DefaultBase, TreeError> {
        crate::revision::default_base(&self.inner)
    }
}

/// Returns whether `stands`, the working tree of the repository that was
/// opened at `folder`, is the folder above it, as the folders give the
/// working tree of a repository's own folder that is named `.git`: where
/// `folder` is that name alone, kept as it was given, the folder where the
/// process stands.
fn above_its_own(folder: &Path, stands: &Path) -> bool {
    let here = |above: &Path| above.as_os_str().is_empty();
    let above = folder
        .parent()
        .map(|above| if here(above) { Path::new(".") } else { above });
    folder.ends_with(DOT_GIT) && above.is_some_and(|above| same(stands, above))
}

/// Returns `folder` written from the system's root, from where the
/// process stands, as the library and the judgment of the repository's
/// files take it; and `folder` as it was given where the system refuses
/// that path as too long, as a short path from a folder deep in the
/// system's limit, or where the process stands nowhere that the system
/// writes out.
fn whole(folder: &Path) -> PathBuf {
    let too_long = |whole: &Path| {
        std::fs::metadata(whole).is_err_and(|error| error.kind() == ErrorKind::InvalidFilename)
    };
    match std::path::absolute(folder) {
        Ok(whole) if !too_long(&whole) => whole,
        Ok(_) | Err(_) => folder.to_path_buf(),
    }
}

/// Returns the file that states the working tree of `repository`, whose
/// working tree is another folder than the folders give: of its
/// configuration, the `config.worktree` where the last statement of a
/// working tree stands in that file, and the `config` otherwise. A
/// working tree that a `gitdir` states is refused before the library
/// opens anything.
fn stating(repository: &gix::Repository) -> &'static str {
    let own = repository.config_snapshot();
    match own.plumbing().raw_value_with_section("core.worktree") {
        Ok((_, section)) if section.meta().source == Source::Worktree => {
            "its own `config.worktree`"
        }
        Ok(_) | Err(_) => "its own `config`",
    }
}

/// Returns the path that the repository's own configuration states as
/// its exclude file, from the setting's value `value`, less the mark of a
/// file that need not be there; and none where it states none, or an
/// empty one, which names no file, as for git, or one that opens with one
/// of [`BY_WHO_ASKS`], which git reads under a home or under the folder
/// of a git program, and which is not the repository's own.
///
/// The path is a way from the working tree's top. Where it leads is not
/// asked here: each working tree asks it, as `place.rs` says, and reads
/// the file only where the way stays under the top; a path written from
/// the system's root is outside at its first step, and nothing is asked
/// of it. No answer names a stated file that was not read.
fn stated(value: Option<BString>) -> Option<PathBuf> {
    let stated = gix::config::Path::from(value?).value;
    let by_who_asks = |opening: &&str| stated.starts_with(opening.as_bytes());
    if stated.is_empty() || BY_WHO_ASKS.iter().any(by_who_asks) {
        return None;
    }
    gix::path::from_bstring(stated).ok()
}

/// Gives the working tree of the repository whose top a folder is: the
/// folder that a command names is asked here.
///
/// A folder that is no repository's top is refused in the way that says
/// what to give: a folder inside a repository with its top, a repository
/// that has no working tree as such, and a folder inside no repository as
/// that. Each working tree lists on as many threads as the repositories
/// were given, and by default on as many as the machine runs at once.
#[derive(Clone, Copy, Debug)]
pub struct Repositories {
    /// How many threads each working tree lists on.
    threads: NonZeroUsize,
}

impl Default for Repositories {
    /// Returns the repositories whose working trees each list on as many
    /// threads as the machine runs at once.
    fn default() -> Self {
        Self { threads: machine() }
    }
}

impl Repositories {
    /// Returns the repositories whose working trees each list on `threads`
    /// threads, one where `threads` is 0.
    #[must_use]
    pub fn on(threads: usize) -> Self {
        Self {
            threads: NonZeroUsize::new(threads).unwrap_or(NonZeroUsize::MIN),
        }
    }
}

/// Returns how many threads the machine runs at once, one where the
/// system does not say.
fn machine() -> NonZeroUsize {
    std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN)
}

impl WorkingTrees for Repositories {
    type Tree = GitTree;
    type History = Repository;

    /// Gives the repository whose top `folder` is, or that `folder` is,
    /// with or without a working tree, as [`Repository::open`] opens it.
    fn history(&self, folder: &Path) -> Result<Repository, TreeError> {
        Repository::open(folder)
    }

    fn working_tree(&self, folder: &Path) -> Result<GitTree, TreeError> {
        Repository::open(folder)?.listed_on(self.threads)
    }

    /// Gives, for a folder inside a repository, the working tree at the
    /// top that the refusal of the folder names, and the folder's path
    /// from there: the folder resolved by the system, and the top found
    /// among the folders above it. A top that the system could not
    /// resolve, or a path from it that is no text, keeps the refusal.
    fn holding(&self, folder: &Path) -> Result<(GitTree, String), TreeError> {
        let (repository, home) = holding(folder)?;
        Ok((repository.listed_on(self.threads)?, home))
    }

    /// Gives, for a folder inside a repository's working tree, the history
    /// of the repository at the top that the refusal of the folder names,
    /// and the folder's path from there, as [`WorkingTrees::holding`] finds
    /// them; and the repository that `folder` is, or whose top it is, with
    /// or without a working tree, with an empty path.
    fn history_holding(&self, folder: &Path) -> Result<(Repository, String), TreeError> {
        holding(folder)
    }
}

/// Returns the repository that `folder` is, or whose top it is, with an
/// empty path; and, for a folder inside a repository's working tree, the
/// repository opened at the top that the refusal of the folder names, and
/// the folder's path from there: the folder resolved by the system, and
/// the top found among the folders above it. A top that the system could
/// not resolve, or a path from it that is no text, keeps the refusal.
fn holding(folder: &Path) -> Result<(Repository, String), TreeError> {
    let refused = match Repository::open(folder) {
        Ok(repository) => return Ok((repository, String::new())),
        Err(refused @ TreeError::InsideRepository { resolved: true, .. }) => refused,
        Err(refused) => return Err(refused),
    };
    let TreeError::InsideRepository { top, .. } = &refused else {
        return Err(refused);
    };
    let Ok(resolved) = std::fs::canonicalize(folder) else {
        return Err(refused);
    };
    let Some(found) = resolved.ancestors().find(|above| written(above) == *top) else {
        return Err(refused);
    };
    let names: Option<Vec<&str>> = resolved.strip_prefix(found).map_or_else(
        |_| None,
        |rest| rest.iter().map(std::ffi::OsStr::to_str).collect(),
    );
    match names {
        Some(names) => Ok((Repository::open(found)?, names.join("/"))),
        None => Err(refused),
    }
}
