// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository's own configuration, judged before the library opens
//! anything: which folders the library will take for a folder that it is
//! asked to open, and whether the configuration that it will read there
//! is the repository's own.
//!
//! The library reads the `config` of the folder that a repository shares
//! and, where that file says that a working tree has a configuration of
//! its own, the `config.worktree` of the repository's own folder. Each
//! is judged as `place.rs` says, by a way that starts at the folder that
//! holds it, and the repository is opened only where each is the
//! repository's own, or is not there: one whose way leaves that folder,
//! one of which the system will not say what stands on the way, one that
//! cannot be read, and one that holds no configuration, each refuse the
//! repository, by the file's name and in words that hold nothing of the
//! file, neither where it stands nor a byte of it.
//!
//! The folders are found by the library's own steps, so that what is
//! judged is what the library will open, however the repository is laid
//! out: a `.git` in the folder, a folder or a file that names one, else
//! the folder itself, where it is a repository's own; and from there the
//! folder that a `commondir` names, which git lets name any folder.

use std::path::{Path, PathBuf};

use gix::config::Source;
use gix::config::file::Metadata;
use gix::config::file::init::Options;
use gix::discover::repository::Kind;
use ports::TreeError;

use super::failure::unreadable;
use super::place::{Stood, stood};

/// Holds the folders that the library takes for a folder that it is
/// asked to open.
pub(super) struct Taken {
    /// The repository's own folder, in which a working tree's own
    /// configuration stands.
    own: PathBuf,
    /// The folder that it shares with its repository, in which the
    /// configuration stands: its own folder, unless a `commondir` there
    /// names another.
    pub(super) shared: PathBuf,
    /// Where the folder stands from whose `gitdir` file the library
    /// takes the working tree, and not from the folders: where what it
    /// opens is a folder that holds a `commondir` and a `gitdir`, as
    /// the own folder of a linked working tree does.
    pub(super) names_its_tree: Option<Linked>,
}

/// Says where a folder stands that holds a `commondir` and a `gitdir`:
/// the own folder of a linked working tree, by what it holds. It is told
/// by the last name of the folder as the system resolves it, so that one
/// folder has one answer however it is asked: through a link that stands
/// elsewhere, by another case of its name where the disk folds case, or
/// by a path that climbs. `a_git_that_holds_what_a_linked_tree_s_own_folder_holds_is_told_however_it_is_spelled`
/// holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Linked {
    /// Under another name than `.git`, as a repository keeps the own
    /// folder of each working tree that is linked to it.
    Kept,
    /// As a `.git`, where the own folder of a working tree stands.
    AsAGit,
}

impl Linked {
    /// Returns where `own` stands, a repository's own folder that the
    /// library tells as `kind`, where it is such a folder: by its name as
    /// the system resolves it, and as it is spelled only where the system
    /// does not resolve it.
    pub(super) fn of(own: &Path, kind: &Kind) -> Option<Self> {
        if !matches!(kind, Kind::WorkTreeGitDir { .. }) {
            return None;
        }
        let resolved = std::fs::canonicalize(own).ok();
        let stands = resolved.as_deref().unwrap_or(own);
        Some(if stands.ends_with(gix::discover::DOT_GIT_DIR) {
            Self::AsAGit
        } else {
            Self::Kept
        })
    }
}

/// Returns the folders that the library takes as the repository's where
/// it is asked to open `folder`, found as the library finds them: the
/// `.git` of the folder, where that is a repository's, unless the folder
/// is itself named `.git`; else the folder itself, where it is one. No
/// configuration is read for it. Nothing where the library would open
/// neither.
pub(super) fn taken(folder: &Path) -> Option<Taken> {
    let within = (!folder.ends_with(gix::discover::DOT_GIT_DIR))
        .then(|| folder.join(gix::discover::DOT_GIT_DIR));
    let (taken, kind) = within
        .into_iter()
        .chain([folder.to_path_buf()])
        .find_map(|candidate| {
            let kind = gix::discover::is_git(&candidate).ok()?;
            Some((candidate, kind))
        })?;
    let names_its_tree = Linked::of(&taken, &kind);
    let (own, _) = gix::discover::repository::Path::from_dot_git_dir(taken, kind, folder)?
        .into_repository_and_work_tree_directories();
    let shared = match gix::discover::path::from_plain_file(&own.join("commondir")) {
        Some(Ok(stated)) => own.join(stated),
        Some(Err(_)) | None => own.clone(),
    };
    Some(Taken {
        own,
        shared,
        names_its_tree,
    })
}

/// Refuses the repository that the library would open at `folder` where
/// a file of the configuration that it would read is there and is not
/// the repository's own to read: the `config` of the shared folder; and,
/// where that file says that a working tree has a configuration of its
/// own, the `config.worktree` of the repository's own folder, which the
/// library reads then alone. Each is looked for by a way that starts at
/// the folder that holds it, and no folder that a file of the repository
/// merely names, as its working tree, is a place where a way may start
/// or stay. Returns the folders that the library takes, where it would
/// open one.
///
/// # Errors
///
/// [`TreeError::Unreadable`], which opens with the file's name and says
/// which of these it is: the way to the file leaves the folder that
/// holds it; the system will not say what stands on the way, or will not
/// give the file's bytes, in the system's own words; or what the file
/// holds is no configuration.
pub(super) fn judged(folder: &Path) -> Result<Option<Taken>, TreeError> {
    let Some(taken) = taken(folder) else {
        return Ok(None);
    };
    if read(&taken.shared, "config")? == Some(true) {
        let _ = read(&taken.own, "config.worktree")?;
    }
    Ok(Some(taken))
}

/// Returns whether the configuration named `name` in the folder `holder`
/// says that a working tree has a configuration of its own; and nothing
/// where no file stands there.
///
/// # Errors
///
/// As [`judged`].
fn read(holder: &Path, name: &str) -> Result<Option<bool>, TreeError> {
    let refused =
        |why: &dyn std::fmt::Display| unreadable(&format!("The repository's own `{name}`"), why);
    let place = match stood(holder, Path::new(name)) {
        Ok(Stood::Nowhere) => {
            return past_the_limit(holder, name).map_or(Ok(None), |error| Err(refused(&error)));
        }
        Ok(Stood::Inside(place)) => place,
        Ok(Stood::Outside) => {
            return Err(refused(
                &"the way to it leaves the folder that holds it, and no file reached so is read",
            ));
        }
        Err(error) => return Err(refused(&error)),
    };
    let bytes = std::fs::read(place).map_err(|error| refused(&error))?;
    let Ok(stated) = gix::config::File::from_bytes_no_includes(
        &bytes,
        Metadata::from(Source::Local),
        Options::default(),
    ) else {
        return Err(refused(&"what it holds is no configuration in git's form"));
    };
    let of_its_own = stated.boolean("extensions.worktreeConfig");
    Ok(Some(matches!(of_its_own, Ok(Some(true)))))
}

/// Returns what the system says where the library opens the file `name`
/// of the folder `holder` through its links, and the way to it ends
/// nowhere, where that is that a name on the way is longer than the
/// system names: the library refuses the repository then, as for a file
/// that it cannot read, where it takes a file that is not there for none,
/// so here too the repository is refused, by the file's name. Nothing
/// otherwise.
fn past_the_limit(holder: &Path, name: &str) -> Option<std::io::Error> {
    std::fs::metadata(holder.join(name))
        .err()
        .filter(|error| error.kind() == std::io::ErrorKind::InvalidFilename)
}
