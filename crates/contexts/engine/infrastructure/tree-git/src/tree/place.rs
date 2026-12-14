// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a file that a repository's rules come from stands, judged by
//! the way to it: a way starts at a folder of the repository's and never
//! leaves it.
//!
//! Every file of a repository's own folders that is opened for a tree is
//! judged so, by the file that asks: its `config`, by `configuration.rs`;
//! its index and a split one's shared index, by `index.rs`; its two
//! exclude files, by `rules.rs`; and what tells a nested repository, by
//! `nested.rs`. The tests of `tests/it/place/`, `tests/it/own/`,
//! `tests/it/stated.rs` and `tests/it/configuration.rs` hold each.
//!
//! The rules come from three files: the exclude file that the
//! repository's own configuration states, its `info/exclude` and its
//! `config`. Each is looked for by a way that starts at a folder of the
//! repository: the working tree's top, for a stated exclude file; the
//! folder that holds them, for the others. From its start, every step
//! stays under that folder: a name goes one folder down; a `..` goes one
//! up, and never above the start; and a link is followed only where its
//! target is written from the link's own folder, and the way through it
//! stays under the start by this same rule.
//!
//! The judgment has three answers, and passes no failure of its own on
//! as one of them. **Inside**: the way ends, under its start, at what
//! stands there. **Nowhere**: nothing stands at the end, a part of the
//! way is no folder, or the system says that a name on it is too long and
//! the folder that the way stands in does not hold it.
//! **Outside**: a `..` would go above the start, or the way, or a link on
//! it, is written from the system's root, whatever stands where that
//! leads. Where the system will not say what stands at a step, as where
//! the way's path is longer as a whole than the system reads, its names
//! within the limit, that is the answer, and a caller refuses.
//!
//! So an answer is a function of the repository alone. Nothing is asked
//! about anything outside it: a path written from the system's root means
//! one thing where a clone stands and another where it is copied to, and
//! what it passes on the way from the root is the machine's. And nothing
//! is compared: no spelling of the start decides, since every path that
//! the system is asked is the start's own path, as the caller gives it,
//! and plain names under it, each of which the system said is a folder
//! and no link. A link's target is never put into a path: its parts are
//! steps. So no path asked is longer than the path of the place itself.
//!
//! The links on one way are counted, up to [`LINKS`], as many as the
//! system follows on one path; one more, and the system will not say. A
//! link whose target is empty, which some systems let one make, leads
//! nowhere, as the system answers a path through one.
//!
//! What a way ends at is opened once, by the plain path that was judged,
//! and read from that opening, up to a bound that the caller gives and
//! by no size asked beforehand: a file that holds more is not read, and
//! is an error, however it grew. The way is judged and the file opened in
//! one step, when a tree is made; a writer that changes the folders
//! between the two is not guarded against, and nothing that a path can
//! be asked would guard against one. A hard link is a file of each
//! folder that names it: one inside the repository to a file that also
//! stands outside is read, as git reads it.

use std::ffi::OsString;
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};

use super::failure::absent;

/// How many links are followed on one way: as many as the system that
/// the crate is built for follows on one path.
#[cfg(target_os = "macos")]
const LINKS: usize = 32;

/// How many links are followed on one way: as many as the system that
/// the crate is built for follows on one path.
#[cfg(not(target_os = "macos"))]
const LINKS: usize = 40;

/// Says where a way from a folder of the repository's ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Stood {
    /// Nowhere: nothing stands at its end, a part of it is no folder, or
    /// the system says that a name on it is too long and the folder that
    /// it stands in does not hold it.
    Nowhere,
    /// Outside its start: a `..` goes above the start, or the way or a
    /// link on it is written from the system's root.
    Outside,
    /// Under its start, at this place: the start's path and plain names.
    Inside(PathBuf),
}

/// Is one step of a way.
enum Step {
    /// To the system's root, or to another root of it.
    Root,
    /// One folder up.
    Up,
    /// To the entry of this name in the folder that the way stands in.
    Name(OsString),
}

/// Returns the steps of the way that `path` writes, the last first; a
/// `.` is no step.
fn steps(path: &Path) -> Vec<Step> {
    let step = |part: Component| match part {
        Component::CurDir => None,
        Component::Prefix(_) | Component::RootDir => Some(Step::Root),
        Component::ParentDir => Some(Step::Up),
        Component::Normal(name) => Some(Step::Name(name.to_owned())),
    };
    path.components().rev().filter_map(step).collect()
}

/// Returns where the way `along` ends, taken step by step from the
/// folder `start`, a folder of the repository's.
///
/// # Errors
///
/// The system's own, where it will not say what stands at a step, as
/// where a folder may not be entered; and this function's own, where the
/// way passes more links than the system follows on one path. Who may
/// enter then decides between an answer and a refusal, and never between
/// two answers.
pub(super) fn stood(start: &Path, along: &Path) -> std::io::Result<Stood> {
    let mut at = start.to_path_buf();
    let (mut beneath, mut links) = (0_usize, 0_usize);
    let (mut folder, mut as_a_folder) = (true, written_as_a_folder(along));
    let mut to_go = steps(along);
    while let Some(step) = to_go.pop() {
        if !folder {
            return Ok(Stood::Nowhere);
        }
        let name = match step {
            Step::Root => return Ok(Stood::Outside),
            Step::Up if beneath == 0 => return Ok(Stood::Outside),
            Step::Up => {
                at.pop();
                beneath -= 1;
                continue;
            }
            Step::Name(name) => name,
        };
        let place = at.join(name);
        let told = match std::fs::symlink_metadata(&place) {
            Ok(told) => told,
            Err(error) if absent(&error, &place) => return Ok(Stood::Nowhere),
            Err(error) => return Err(error),
        };
        if told.is_symlink() {
            links += 1;
            if links > LINKS {
                return Err(std::io::Error::other(format!(
                    "the way to it passes more than {LINKS} links, and the system follows no more on one path"
                )));
            }
            let target = std::fs::read_link(&place)?;
            if target.as_os_str().is_empty() {
                return Ok(Stood::Nowhere);
            }
            as_a_folder = if to_go.is_empty() {
                as_a_folder || written_as_a_folder(&target)
            } else {
                as_a_folder
            };
            to_go.extend(steps(&target));
        } else {
            (at, beneath, folder) = (place, beneath + 1, told.is_dir());
        }
    }
    Ok(if folder || !as_a_folder {
        Stood::Inside(at)
    } else {
        Stood::Nowhere
    })
}

/// Returns whether `path` is written as a folder's is: with a separator
/// at its end, or a `.` after one, which only a folder answers to.
fn written_as_a_folder(path: &Path) -> bool {
    let written = path.as_os_str().as_encoded_bytes();
    let before_a_dot = written.strip_suffix(b".").unwrap_or(written);
    before_a_dot
        .last()
        .is_some_and(|last| std::path::is_separator(char::from(*last)))
}

/// Returns the bytes of the file at which the way `along` ends, from the
/// folder `start`, where it holds `most` bytes or fewer; and nothing
/// where the way ends nowhere, or outside.
///
/// # Errors
///
/// As [`stood`] and as [`at_most`].
pub(super) fn read(start: &Path, along: &Path, most: usize) -> std::io::Result<Option<Vec<u8>>> {
    let Stood::Inside(place) = stood(start, along)? else {
        return Ok(None);
    };
    at_most(&place, most).map(Some)
}

/// Returns the bytes of the file at `place`, which holds `most` bytes or
/// fewer. One byte more than that is asked of the opening, and no size
/// beforehand, so that a file which grows while it is read is held to
/// the bound too.
///
/// # Errors
///
/// The system's own, where what stands there cannot be opened or read, a
/// folder among it; and this function's own, where the file holds more
/// than `most` bytes.
pub(super) fn at_most(place: &Path, most: usize) -> std::io::Result<Vec<u8>> {
    let one_more = u64::try_from(most).map_or(u64::MAX, |most| most.saturating_add(1));
    let mut bytes = Vec::new();
    let _ = std::fs::File::open(place)?
        .take(one_more)
        .read_to_end(&mut bytes)?;
    if bytes.len() > most {
        return Err(std::io::Error::other(format!(
            "it holds more than {most} bytes, the most that is read of one file"
        )));
    }
    Ok(bytes)
}
