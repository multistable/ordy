// SPDX-License-Identifier: MIT OR Apache-2.0
//! What changed between two trees of one repository, each move found as git's rename detection finds it.
//!
//! A move is one that `git diff --find-renames --no-rename-empty` finds,
//! by git's own rule, with no copy and no empty file: a revision's tree
//! against another's or against the working tree, whole where the bytes
//! are the same and a guess otherwise. A link and a nested tree are
//! counted as git counts them, and never move. The moves alone read no
//! token of a path that both trees hold, so a working tree hashes only the
//! files that a change added, though it lists the disk again. A working
//! tree's files are hashed and measured as they stand on disk, and no
//! attribute of the repository is read, nor its `core.autocrlf` or
//! `core.eol`, since an answer that changes with who asks cannot be
//! compared, cached or replayed: where `core.autocrlf` or the
//! repository's attributes convert line ends, `core.eol` with them for a
//! file that the attribute `text` marks, a move can differ from git's. A
//! file that stays at its path and whose line ends alone differ from a
//! commit's is no change of a working tree all the same, which
//! `Changes::but_for_line_ends` tells from its bytes.
//!
//! `renames.rs` tells what changed, or the moves alone, and pairs what
//! left the base's paths with what reached the head's: the same bytes
//! first, then a file of the same name alike, then the files most alike,
//! with git's defaults; `spans.rs` measures how much of one file's bytes
//! another holds, as git measures it, reading each file once.

mod renames;
mod spans;

pub(crate) use renames::{between, moved};
