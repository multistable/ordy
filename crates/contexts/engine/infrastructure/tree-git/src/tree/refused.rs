// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a folder was not opened as a repository's top, said in the way
//! that tells a caller what to give.
//!
//! A folder is unreadable where a `.git` there or above, through a link,
//! the folder that a `.git` file names, or the `HEAD` in either cannot be
//! read, or where the library cannot open the repository there, as with
//! `objects` that cannot be read; a `commondir` that cannot be read makes
//! no repository, where git refuses. A path that the system says is too
//! long names nothing where the folder that would hold its last name does
//! not hold it, as the folder's, a `.git`'s or what a `.git` file names;
//! where that folder holds it, or cannot be listed, it is not read, as
//! `failure.rs` says. So a `.git` that is a link to a name too long is
//! unreadable, since its folder holds it, where git takes it for none and
//! answers by what stands above. The table of
//! `tests/it/dot_git.rs` holds each way, at the folder and beneath it, and
//! `tests/it/repository.rs` the folder and the file that cannot be read,
//! and the folder past the limit.

use std::path::{Path, PathBuf};

use gix::discover::repository::Path as Found;
use gix::discover::upwards::{Options, TrustPolicy};
use gix::discover::{DOT_GIT_DIR as DOT_GIT, is_git};
use ports::TreeError;

use super::configuration::{Linked, taken};
use super::failure::{absent, in_no_words_of_a_file, unreadable, written};

/// Why a repository was not opened, where the system refused the library
/// nothing: no more than that, since the library's own words may hold a
/// piece of what it read.
const UNOPENED: &str = "the git library does not open it";

/// Why the folders above a folder were not searched, where the system
/// refused the library nothing.
const UNSEARCHED: &str = "the git library does not search them";

/// The file that states the working tree of a linked working tree's own
/// folder, as a refusal names it: by its place.
const BY_ITS_GITDIR: &str = "the `gitdir` of its own folder";

/// Why a repository is refused whose own folder is a `.git` that holds
/// what the own folder of a linked working tree holds: what is so of
/// the folders, whatever its `gitdir` states.
const AS_A_GIT: &str = "its own folder is a `.git` that holds a `commondir` and a `gitdir`, as the own folder of a linked working tree does, and no such folder is read where a working tree's `.git` stands";

/// Returns why `folder`, which was given as `named`, was not opened, where
/// the library failed with `error`: nothing stands there; what stands
/// there is no folder; the folder cannot be read; it is the top of a
/// repository that cannot be read, or of one whose objects are named by a
/// format that is not read; or it is the top of none, and is refused by
/// what stands above it.
pub(super) fn refused(folder: &Path, named: &str, error: &gix::Error) -> TreeError {
    let named = named.to_owned();
    let metadata = match std::fs::metadata(folder) {
        Ok(metadata) => metadata,
        Err(error) if absent(&error, folder) => return TreeError::NoSuchFolder { folder: named },
        Err(error) => return unreadable(&format!("The folder `{named}`"), &error),
    };
    if !metadata.is_dir() {
        return TreeError::NotAFolder { folder: named };
    }
    match dot_git(folder, &named) {
        DotGit::Closed(refusal) => refusal,
        DotGit::NoRepository => {
            let whole = std::path::absolute(folder).unwrap_or_else(|_| folder.to_path_buf());
            above(&whole, named)
        }
        DotGit::Repository => {
            let why = other_format(folder).map_or_else(
                || in_no_words_of_a_file(error, UNOPENED),
                |format| {
                    format!(
                        "its objects are named by {format}, and a repository of `sha1` alone is read"
                    )
                },
            );
            unreadable(&format!("The repository `{named}`"), &why)
        }
    }
}

/// Says what stands as the `.git` of a folder, as git reads it.
enum DotGit {
    /// What git takes for a repository: its own folder, or a file that
    /// names it, with a `HEAD` in it that can be read.
    Repository,
    /// What git would read there could not be read, for the system's
    /// reason: whether a repository stands there is not known, and this is
    /// the refusal.
    Closed(TreeError),
    /// Nothing that git takes for a repository: no entry of that name, a
    /// link that leads nowhere, a folder that holds no repository, or a
    /// file that names none. Also, where git refuses it, a file that names
    /// a linked working tree's own folder whose `commondir` cannot be
    /// read, which the library takes for no repository.
    NoRepository,
}

/// Returns what stands as the `.git` of `place`, which a refusal says as
/// `said_as`, by what git reads of it: the entry itself, through a link;
/// the folder that it names, where it is a file; and the `HEAD` in that
/// folder. Whether its names can be listed is not asked, since git lists
/// none.
fn dot_git(place: &Path, said_as: &str) -> DotGit {
    let dot_git = place.join(".git");
    let closed = |what: &str, error: &std::io::Error| {
        DotGit::Closed(unreadable(&format!("The {what} `{said_as}`"), error))
    };
    let own = match std::fs::metadata(&dot_git) {
        Ok(metadata) if metadata.is_dir() => dot_git.clone(),
        Ok(_) => match std::fs::read(&dot_git) {
            Ok(_) => match gix::discover::path::from_gitdir_file(&dot_git) {
                Ok(named) => named,
                Err(_) => return DotGit::NoRepository,
            },
            Err(error) if absent(&error, &dot_git) => return DotGit::NoRepository,
            Err(error) => return closed("repository", &error),
        },
        Err(error) if absent(&error, &dot_git) => return DotGit::NoRepository,
        Err(error) => return closed("folder", &error),
    };
    let head = own.join("HEAD");
    match std::fs::File::open(&head) {
        Ok(_) if is_git(&dot_git).is_ok() => DotGit::Repository,
        Ok(_) => DotGit::NoRepository,
        Err(error) if absent(&error, &head) => DotGit::NoRepository,
        Err(error) => closed("repository", &error),
    }
}

/// Returns the refusal of `folder`, given as `named`, which is the top of
/// no repository: the nearest folder above it whose `.git` cannot be read
/// is refused as unreadable, by its own name, where no repository stands
/// nearer; else the folder lies inside a repository, whose top is said
/// where the folders give it, the folder above a `.git`, and is not said
/// where only a `gitdir` states it, as [`of_a_linked_tree`] says; or
/// it is, or lies inside, a repository that has no working tree; or
/// neither it nor a folder above it is a repository. The search goes up
/// folder by folder on the folder's own disk, from `folder` written from
/// the system's root, since the folders above one that was given from
/// where the process stands are above that place too; it reads no
/// variable of the process, and opens nothing that it finds.
fn above(folder: &Path, named: String) -> TreeError {
    for place in folder.ancestors().skip(1) {
        match dot_git(place, &written(place)) {
            DotGit::Closed(refusal) => return refusal,
            DotGit::Repository => break,
            DotGit::NoRepository => {
                // A repository's own folder, of one with no working tree
                // or of the one that the folder lies in, ends the search
                // as a repository does.
                if is_git(place).is_ok() {
                    break;
                }
            }
        }
    }
    let options = Options {
        trust: TrustPolicy::Assume(gix::sec::Trust::Full),
        ..Options::default()
    };
    match gix::discover::upwards_opts(folder, options) {
        Ok((Found::WorkTree(top), _)) => inside(named, &top),
        Ok((Found::LinkedWorkTree { .. }, _)) => match holding_the_git(folder) {
            Ok(top) => inside(named, &top),
            Err(stands) => {
                of_a_linked_tree(&format!("The repository at or above `{named}`"), stands)
            }
        },
        Ok((Found::Repository(_), _)) => TreeError::NoWorkingTree { folder: named },
        Err(error) if error.is_not_found() => TreeError::NoRepository { folder: named },
        Err(error) => unreadable(
            &format!("The folders above `{named}`"),
            &in_no_words_of_a_file(&error, UNSEARCHED),
        ),
    }
}

/// Returns the folder at or above `folder` in whose `.git` the search
/// above a folder finds a repository, where the search finds one so: the
/// top that the folders give. Where what the search first finds is the
/// own folder of a linked working tree, whose working tree only its
/// `gitdir` states, it returns no top, and where that folder stands:
/// under another name, or as the `.git` of a folder, which is then no
/// top either, since it is refused when it is asked.
/// The search is followed by its own steps: the folder as it was asked,
/// then each folder above it as the system has them; in each the `.git`
/// before the folder itself, and a folder named `.git` by itself alone,
/// where git looks for a `.git` in that one too. So no top comes from a
/// file's text, and nothing is asked of a path that a `gitdir` states.
/// The tests of `tests/it/own/tops.rs` hold each step.
fn holding_the_git(folder: &Path) -> Result<PathBuf, Linked> {
    let resolved = std::fs::canonicalize(folder).ok();
    let above = resolved.as_deref().unwrap_or(folder).ancestors().skip(1);
    std::iter::once(folder)
        .chain(above)
        .find_map(|place| {
            let its_git = place.join(DOT_GIT);
            let by_its_git = (!place.ends_with(DOT_GIT))
                .then(|| is_git(&its_git).ok())
                .flatten();
            if let Some(kind) = by_its_git {
                let top = || Ok(place.to_path_buf());
                return Some(Linked::of(&its_git, &kind).map_or_else(top, Err));
            }
            let kind = is_git(place).ok()?;
            Some(Err(Linked::of(place, &kind).unwrap_or(Linked::Kept)))
        })
        .unwrap_or(Err(Linked::Kept))
}

/// Returns the refusal of a repository, said as `what`, whose own folder
/// holds what the own folder of a linked working tree holds, and stands
/// as `stands` says. One that a repository keeps is refused by its
/// `gitdir`, as [`elsewhere`] says. One that stands as a `.git` is
/// refused by what is so of the folders, in the same words whatever its
/// `gitdir` states, the path of the folder above it too: git reads no
/// `gitdir` there and takes the folder above for a top, and here that
/// folder and each folder beneath it is refused so, and none is given a
/// top that is refused when it is asked.
pub(super) fn of_a_linked_tree(what: &str, stands: Linked) -> TreeError {
    match stands {
        Linked::Kept => elsewhere(what, BY_ITS_GITDIR),
        Linked::AsAGit => unreadable(what, &AS_A_GIT),
    }
}

/// Returns the refusal of a repository, said as `what`, whose working
/// tree is another folder than the folders give, because `file` states
/// it: the file is named by its place, and the path that it states is
/// not said, since no refusal says what a file states. The search above
/// a folder reads no configuration, so there only the `gitdir` of a
/// linked working tree's own folder states one, and a folder in such a
/// folder is refused so whatever that file states. So a top that a
/// refusal gives is a folder above the one asked that holds the `.git`
/// of the repository found, as the system resolves it.
pub(super) fn elsewhere(what: &str, file: &str) -> TreeError {
    let why = format!(
        "{file} states a working tree elsewhere, and a repository is read at the top of its working tree alone"
    );
    unreadable(what, &why)
}

/// Returns the refusal of a folder, given as `named`, that lies inside the
/// repository whose top is `top`, written as the tree writes a path: the
/// top as the system gives it, every link resolved, so that it names the
/// repository and none of the words by which a caller reached it; or,
/// where the system cannot resolve it, as where its resolved path passes
/// the system's limit, the top as it was found, and said to be unresolved.
pub(super) fn inside(named: String, top: &Path) -> TreeError {
    let (top, resolved) = std::fs::canonicalize(top)
        .map_or_else(|_| (top.to_path_buf(), false), |resolved| (resolved, true));
    TreeError::InsideRepository {
        folder: named,
        top: written(&top),
        resolved,
    }
}

/// Returns the format by which the repository at `folder` names its
/// objects, as a refusal says it, where its configuration states one that
/// is not SHA-1: the name as it is stated, in backticks, where it is one
/// word of letters and digits, sixteen at most, and no more than that it
/// is no word otherwise, so that no free text of a file is said again.
/// The configuration is the one that the library reads for the folder,
/// which was judged before the library was asked.
fn other_format(folder: &Path) -> Option<String> {
    let shared = taken(folder)?.shared;
    let source = gix::config::Source::Local;
    let read = gix::config::File::from_path_no_includes(shared.join("config"), source).ok()?;
    let format = read.string("extensions.objectFormat")?.to_string();
    if format.eq_ignore_ascii_case("sha1") {
        return None;
    }
    let a_name =
        (1..=16).contains(&format.len()) && format.bytes().all(|byte| byte.is_ascii_alphanumeric());
    Some(if a_name {
        format!("`{format}`")
    } else {
        "a format whose name is no word".to_owned()
    })
}
