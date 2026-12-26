// SPDX-License-Identifier: MIT OR Apache-2.0
//! The traits of a tree: [`Tree`], a tree of files at a revision;
//! [`WorkingTrees`], which gives the working tree that stands at a folder;
//! and [`Revisions`], which gives the tree at a revision that a caller
//! names.

use std::path::Path;

use super::changes::{Changes, Moved};
use super::entry::{Entry, Token};
use super::error::TreeError;
use super::ignoring::Ignoring;
use super::path::TreePath;
use super::place::{Place, Stamp};
use super::revision::Revision;
use super::walked::Walked;

/// Is a tree of files at a revision: what stands in it, each file's token
/// and bytes, and what changed in it since another tree.
///
/// An adapter follows no link and enters no nested tree, so nothing that it
/// answers comes from outside the tree: beneath a link, a nested tree or a
/// file the tree holds nothing, whatever a disk would give there. A caller
/// that asks for paths alone pays for no token: [`Tree::entries`] reads no
/// file's bytes.
///
/// A path names an entry by its exact bytes. Another spelling of an entry's
/// name, by case or by Unicode normalisation, names nothing, whatever the
/// file system beneath an adapter folds. An adapter that reads a disk also
/// guards what its own system reads otherwise than part by part by `/`: a
/// path with a part that the system would take for a climb, a drive or
/// another root names nothing, and is never handed to the system.
pub trait Tree {
    /// Returns which revision the tree is.
    ///
    /// A tree that [`Revisions`] gave is a fixed revision, under the
    /// history's own id for it, whichever name was asked: two names of one
    /// revision give one id.
    fn revision(&self) -> Revision;

    /// Returns every entry of the tree, in the order of their paths, byte
    /// by byte, each path once.
    ///
    /// A tree read from a disk lists what its place's own ignore rules
    /// leave, and its adapter says which rules those are: what they name,
    /// a virtual environment or a build's output beneath the folder, is no
    /// entry. Which of the entries are the codebase's files is no
    /// adapter's to say: an adapter only lists.
    ///
    /// # Errors
    ///
    /// [`TreeError::Unreadable`], when what holds the tree cannot be read,
    /// and [`TreeError::Outside`], when it holds a name that would leave
    /// the tree.
    fn entries(&self) -> Result<Vec<Entry>, TreeError>;

    /// Returns the token of the file at each of `paths`: one for each path
    /// asked, in the order asked, a path asked twice answered twice.
    ///
    /// The paths are asked together, so that an adapter may read them as it
    /// reads fastest, and may answer for a file that it knows to be as it
    /// was without reading it. A token is its tree's own: it is compared
    /// with a token of this tree, or of another tree that the same adapter
    /// gave of the same place, and with no other; and it decides only
    /// whether bytes changed, as [`Token`] says.
    ///
    /// # Errors
    ///
    /// For the first of `paths`, in the order asked, that is no file of
    /// the tree: [`TreeError::NoSuchFile`], or [`TreeError::NotAFile`] for
    /// a link or a nested tree. [`TreeError::Unreadable`], when a file
    /// cannot be read.
    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError>;

    /// Returns the bytes of the file at `path`.
    ///
    /// The listing says what the tree holds, and this answers for any path
    /// inside the tree at which a file stands: a tree read from a disk
    /// gives the bytes of a file that its listing leaves out as ignored.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchFile`], when the tree holds nothing there, or a
    /// folder, or when a part above the path's last is no folder;
    /// [`TreeError::NotAFile`], for a link or a nested tree;
    /// [`TreeError::Unreadable`], when it cannot be read.
    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError>;

    /// Returns where the tree stands, by which a cache of what an earlier
    /// run read of it is found: none, as for a tree in memory that was
    /// given no place, where no cache is kept of it.
    fn place(&self) -> Option<Place> {
        None
    }

    /// Returns the id under which the history holds this fixed revision's
    /// files, every entry and every file's bytes: one id for every
    /// revision that holds the same files, as a revision and its revert's
    /// revert do. Where a tree gives one, beside a place, what an earlier
    /// run kept of its graph is found by its place's repository and this
    /// id, and nothing that the history does not hold under it may take
    /// part in what the tree gives. None for a tree whose files no history
    /// holds, as the working tree, and by default.
    fn files_id(&self) -> Option<String> {
        None
    }

    /// Returns which of the repository's own ignore rules ignores `path`,
    /// a path at which the tree need hold nothing, as [`Ignoring`] says;
    /// none where no rule ignores it. The rules are the repository's own
    /// alone, and never a user's: at a fixed revision, those of the
    /// `.gitignore` files that the revision holds; in the working tree,
    /// those of the `.gitignore` files that stand on disk, and of the files
    /// of rules outside its folders, as [`Tree::rules_read`] gives them.
    /// Where the tree holds the path, the rules are asked of it all the
    /// same. None by default, as for a tree that holds no rules.
    ///
    /// # Errors
    ///
    /// [`TreeError::Unreadable`], when a file of rules on the way to the
    /// path cannot be read; a tree that cannot read one refuses as its
    /// listing would.
    fn ignored(&self, path: &TreePath) -> Result<Option<Ignoring>, TreeError> {
        let _ = path;
        Ok(None)
    }

    /// Returns the bytes of the repository's own ignore rules that
    /// [`Tree::ignored`] reads, so that what is kept under them can be
    /// keyed by them: in the working tree, the files of rules outside its
    /// folders, each after its name and its length, and then each
    /// folder's own file of rules that the last listing read, after its
    /// path and its token, whether the listing holds that file or its
    /// rules leave it out. The rules that a tree in memory states are
    /// given too. None for a tree whose rules are its own files, as a
    /// fixed revision, whose id covers them, and by default.
    fn rules_read(&self) -> Vec<u8> {
        Vec::new()
    }

    /// Returns the stamp of the file at `path`, what the system says of it
    /// without reading it: none where the tree gives no stamps, or where
    /// no file stands there.
    ///
    /// A caller that finds the stamp that it kept for the path, in a cache
    /// of this tree's place, may take what it kept for the file's bytes
    /// without reading them, as [`Stamp`] says.
    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        let _ = path;
        None
    }

    /// Takes `memory`, the bytes of the memory of its folders that this
    /// tree's [`Tree::memory`] gave to an earlier run of its place, before
    /// it is listed, for a run that began at `begun`, in nanoseconds since
    /// the Unix epoch: a folder that the memory holds and whose own stamp
    /// is the one kept, settled as [`Stamp::settled`] says, may be taken
    /// from it without being read, and every other folder is read. The
    /// listing is the one that a tree given no memory lists. By default a
    /// tree keeps no memory, and takes none.
    fn recall(&self, memory: &[u8], begun: i128) {
        let _ = (memory, begun);
    }

    /// Returns the bytes of the memory of the folders that the last listing
    /// read, for the next run of the tree's place, kept by a run that began
    /// at `begun`: none where the listing read no folder anew, so that an
    /// unchanged tree writes nothing, and none by default.
    fn memory(&self, begun: i128) -> Option<Vec<u8>> {
        let _ = begun;
        None
    }

    /// Returns the token of the nested tree at `path`, by which a
    /// comparison tells whether something moved in it: two nested trees
    /// that one adapter gave of one place carry equal tokens only where
    /// they hold the same files. None where the tree cannot tell what the
    /// nested tree holds, which a comparison takes for other than any
    /// token, where no nested tree stands there, and by default.
    fn nested(&self, path: &TreePath) -> Option<Token> {
        let _ = path;
        None
    }

    /// Returns whether the file at `path` is one that may be run, the one
    /// bit of a file's mode that a history keeps. False where no file stands
    /// there, and by default.
    fn executable(&self, path: &TreePath) -> bool {
        let _ = path;
        false
    }

    /// Returns what changed from `base` to this tree: what was added,
    /// removed, changed and moved.
    ///
    /// The two trees are one adapter's, of one place, whatever their types:
    /// a revision's tree and a working tree of one repository among them.
    /// Their tokens are compared with each other, which the tokens of two
    /// adapters, or of two places, never are.
    ///
    /// A working tree reads the disk when it is asked, so two working
    /// trees of one place give the same bytes for a path whenever they
    /// were made, and an edit between the two is told by neither: what
    /// changed in a folder since an earlier run is told by the tokens that
    /// the run recorded, and not by this comparison.
    ///
    /// A move is the adapter's best knowledge, and each says how it is
    /// known ([`Carried`](super::changes::Carried)): the same bytes at
    /// another path, or other bytes that the adapter takes for the same
    /// file's, which is a guess. [`Changes::with_no_guess`] gives the same
    /// changes with no guess in them, and [`Changes::with_no_move`] with
    /// no move at all. Unless an adapter knows better, the answer is the
    /// plain comparison of the two trees, entry by entry and token by
    /// token ([`Changes::between`]).
    ///
    /// # Errors
    ///
    /// As [`Tree::entries`] and [`Tree::tokens`], of either tree.
    fn changed_since<B: Tree>(&self, base: &B) -> Result<Changes, TreeError>
    where
        Self: Sized,
    {
        Changes::between(base, self)
    }

    /// Returns the moves from `base` to this tree, as
    /// [`Tree::changed_since`] tells them, in the order of the paths that
    /// they left.
    ///
    /// An adapter may find them from the files that one of the two trees
    /// holds at a path that the other does not, and read no token of a
    /// path that both hold: a working tree, which reads a file to give its
    /// token, then reads only the files that the change added. Each tree is
    /// still listed as [`Tree::entries`] lists it, so a working tree lists
    /// the disk again, whatever listing came before.
    ///
    /// # Errors
    ///
    /// As [`Tree::changed_since`].
    fn moved_since<B: Tree>(&self, base: &B) -> Result<Vec<Moved>, TreeError>
    where
        Self: Sized,
    {
        Ok(self.changed_since(base)?.moved)
    }
}

/// Gives the working tree that stands at a folder.
pub trait WorkingTrees {
    /// The tree that a working tree is given as.
    type Tree: Tree;

    /// The history that a repository is given as.
    type History: Revisions;

    /// Returns the working tree that stands at `folder`: the files as they
    /// stand there, with work that no history holds. The tree says that it
    /// is the working tree, and its paths are from the folder down.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchFolder`], when nothing stands at `folder`;
    /// [`TreeError::NotAFolder`], when what stands there is no folder;
    /// [`TreeError::Unreadable`], when the folder is there and cannot be
    /// read. An adapter that reads a repository's working tree also
    /// refuses a folder that it can read and that is no repository's top,
    /// each in the way that says what to give:
    /// [`TreeError::InsideRepository`], with the top, for a folder inside
    /// a repository; [`TreeError::NoWorkingTree`], for a repository that
    /// has none; and [`TreeError::NoRepository`], where no repository is
    /// there or above.
    fn working_tree(&self, folder: &Path) -> Result<Self::Tree, TreeError>;

    /// Returns the working tree of the repository that holds `folder`, and
    /// the folder's path from that tree's top, its names joined by `/`:
    /// empty where `folder` is the top. A question reads its paths from
    /// there, so that it may be asked from any folder of a repository.
    ///
    /// By default it is the working tree at `folder` itself, as
    /// [`WorkingTrees::working_tree`] gives it, with an empty path; an
    /// adapter that can find the top of the repository that holds a folder
    /// gives that top's tree instead.
    ///
    /// # Errors
    ///
    /// Those of [`WorkingTrees::working_tree`], save that a folder inside a
    /// repository is given, and not refused: an adapter refuses one as
    /// [`TreeError::InsideRepository`] only where it cannot write the
    /// folder's path from the top as text.
    fn holding(&self, folder: &Path) -> Result<(Self::Tree, String), TreeError> {
        self.working_tree(folder).map(|tree| (tree, String::new()))
    }

    /// Returns the history of the repository whose top `folder` is, or
    /// that `folder` is where the repository has no working tree, which
    /// gives the tree at each revision that it holds.
    ///
    /// By default no folder holds a history, and each is refused as one
    /// in no repository.
    ///
    /// # Errors
    ///
    /// Those of [`WorkingTrees::working_tree`], save that a repository
    /// with no working tree is given: [`TreeError::NoWorkingTree`] is
    /// never the answer.
    fn history(&self, folder: &Path) -> Result<Self::History, TreeError> {
        let folder = written::Written(folder.as_os_str().as_encoded_bytes()).to_string();
        Err(TreeError::NoRepository { folder })
    }

    /// Returns the history of the repository that holds `folder`, with or
    /// without a working tree, and the folder's path from the top of that
    /// repository's working tree, its names joined by `/`: empty where
    /// `folder` is the top, or the repository's own folder where it has no
    /// working tree. A question asked at a revision reads its paths from
    /// there, as [`WorkingTrees::holding`] gives them for the working tree.
    ///
    /// By default it is the history at `folder` itself, as
    /// [`WorkingTrees::history`] gives it, with an empty path; an adapter
    /// that can find the top of the repository that holds a folder gives
    /// that top's history instead.
    ///
    /// # Errors
    ///
    /// Those of [`WorkingTrees::history`], save that a folder inside a
    /// repository's working tree is given, and not refused: an adapter
    /// refuses one as [`TreeError::InsideRepository`] only where it cannot
    /// write the folder's path from the top as text.
    fn history_holding(&self, folder: &Path) -> Result<(Self::History, String), TreeError> {
        self.history(folder).map(|history| (history, String::new()))
    }
}

/// Gives the tree at a revision that a caller names.
pub trait Revisions {
    /// The tree that these revisions are given as.
    type Tree: Tree;

    /// Returns the tree at the revision that `name` names, in whatever form
    /// the history behind this value names its revisions.
    ///
    /// A history that is cut, as a shallow clone's is, still gives each
    /// revision that it holds.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchRevision`], when no revision of that name is
    /// there and the history is whole; [`TreeError::Shallow`], when none
    /// is there and the history is cut, so that the revision may stand
    /// before the cut or the name may be wrong;
    /// [`TreeError::MissingObjects`], when the revision is there and a
    /// tree or a file's bytes beneath it are not, which may be told when
    /// the tree is given or only when it is read;
    /// [`TreeError::InvalidPath`], when the revision is there and records
    /// a path that no checkout can hold;
    /// [`TreeError::Unreadable`], when the history cannot be read.
    fn tree(&self, name: &str) -> Result<Self::Tree, TreeError>;

    /// Returns the history's own id of the commit that `name` names, as
    /// [`Revisions::tree`] resolves a name: `HEAD` names the commit that
    /// the current branch, or a detached head, stands at.
    ///
    /// By default the history names no commit, so a whole one refuses
    /// every name.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchRevision`] and [`TreeError::Shallow`], as
    /// [`Revisions::tree`] gives them, a repository whose `HEAD` names no
    /// commit yet among them; [`TreeError::Unreadable`], when the history
    /// cannot be read.
    fn commit(&self, name: &str) -> Result<String, TreeError> {
        Err(TreeError::NoSuchRevision {
            revision: name.to_owned(),
        })
    }

    /// Returns when the commit that `name` names was made, as the history
    /// records its committer's time, in seconds from the start of 1970 in
    /// UTC, as [`Revisions::commit`] resolves a name; the same on every
    /// machine and on any day, so that an answer that reads it is too.
    ///
    /// By default it refuses every name, whatever [`Revisions::commit`]
    /// gives, so that an adapter that does not say when a commit was made
    /// never makes a recording of it fresh.
    ///
    /// # Errors
    ///
    /// Those of [`Revisions::commit`]; [`TreeError::Unreadable`], when the
    /// commit cannot be read.
    fn made(&self, name: &str) -> Result<i64, TreeError> {
        Err(TreeError::NoSuchRevision {
            revision: name.to_owned(),
        })
    }

    /// Returns each merge base of the commits that `one` and `other` name,
    /// by the history's ids, in the order of the ids: each commit that both
    /// reach through their parents, itself among them, that no other such
    /// commit reaches, as `git merge-base --all` gives them. None where the
    /// two share no commit that the history holds, whether the history is
    /// whole or cut ([`Revisions::is_cut`]).
    ///
    /// By default the history holds no commit, as [`Revisions::commit`].
    ///
    /// # Errors
    ///
    /// Those of [`Revisions::commit`], of either name.
    fn merge_bases(&self, one: &str, other: &str) -> Result<Vec<String>, TreeError> {
        self.commit(one)?;
        self.commit(other)?;
        Ok(Vec::new())
    }

    /// Returns whether the history is cut, as a shallow clone's is: a commit
    /// that it holds may have parents that it does not.
    ///
    /// By default it is whole.
    fn is_cut(&self) -> bool {
        false
    }

    /// Walks back from the commit that `name` names along the first parents, giving `each`, commit
    /// by commit, the paths that are text of the files that the commit added or whose bytes it
    /// changed, against its first parent or against no file where it has none, in their order;
    /// until `each` breaks, or the history holds nothing further.
    ///
    /// It ends [`Walked::Cut`] where the history cannot be read further here: at a commit whose
    /// first parent it does not hold, which it gives nothing for, at an object that it lacks or
    /// that does not read, and at a name that a cut history does not hold. A name that a whole
    /// history does not hold, as an unborn `HEAD`, gives nothing and ends [`Walked::Whole`], as a
    /// commit with no parent does. By default it gives nothing, and ends as [`Revisions::is_cut`]
    /// says.
    fn first_parents(
        &self,
        name: &str,
        each: &mut dyn FnMut(Vec<String>) -> std::ops::ControlFlow<()>,
    ) -> Walked {
        let _ = (name, each);
        if self.is_cut() {
            Walked::Cut
        } else {
            Walked::Whole
        }
    }

    /// Returns the default branch of the history's remote, the remote of the
    /// current branch's upstream where it has one and `origin` otherwise: the
    /// branch that `refs/remotes/<remote>/HEAD` names, or what the history
    /// holds of that remote where that name is absent, the nearest branch
    /// first ([`DefaultBase::Absent`]).
    ///
    /// By default the history records no remote: the default branch of
    /// `origin` is absent, and no branch of it is held.
    ///
    /// # Errors
    ///
    /// [`TreeError::Unreadable`], when the history cannot be read.
    fn default_base(&self) -> Result<DefaultBase, TreeError> {
        Ok(DefaultBase::Absent {
            remote: ORIGIN.to_owned(),
            branches: Vec::new(),
        })
    }
}

/// The remote that a history's default branch is looked for under, where
/// the current branch has no upstream.
pub const ORIGIN: &str = "origin";

/// What a history records of its remote's default branch
/// ([`Revisions::default_base`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefaultBase {
    /// `refs/remotes/<remote>/HEAD` names a branch.
    Found {
        /// The name that resolves to it, as [`Revisions::commit`] takes a
        /// name.
        name: String,
        /// The branch, as git shows it, such as `origin/main`.
        shown: String,
    },
    /// The history holds no such name.
    Absent {
        /// The remote whose default branch was looked for.
        remote: String,
        /// The branches of that remote named `main`, `master` or `dev`
        /// that the history holds, as git shows them, the nearest first:
        /// by the fewest commits that `HEAD` reaches and a merge base of
        /// the branch and `HEAD` does not, so that a branch that the head
        /// left last comes before a stale one; a branch that shares no
        /// commit with `HEAD`, or each where `HEAD` names none, after them;
        /// and branches as near as each other in that order.
        branches: Vec<String>,
    },
}

/// The names of a remote's branches that a check offers as a base where
/// the remote records no default branch, in the order offered.
pub const OFFERED: [&str; 3] = ["main", "master", "dev"];
