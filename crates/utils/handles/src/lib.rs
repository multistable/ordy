// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder held by its handle, and each file opened, made, renamed or
//! removed relative to it, through no link and without waiting.
//!
//! So no path is looked up twice, and a folder put in the place of one
//! already opened is never reached. What is opened in a folder is opened
//! through no link and without waiting for a pipe's other end, so that a
//! link, a pipe or a device that stands where a file should is told by the
//! handle, never followed or waited on; and [`Folder::beneath`] opens a
//! file down a whole path where the system itself holds that no part of it
//! is a link, as Linux does, and a Mac from macOS 11, whose kernel is
//! Darwin 20, and refuses where the system cannot, as another Unix or a Mac
//! before macOS 11. The crate holds the calls and no policy: which mode a
//! file is made with, and what is done with what was opened, are its
//! callers'.
//!
//! On Unix alone: elsewhere the crate holds nothing, and a caller looks a
//! file up by its path.

#[cfg(unix)]
mod folder;
#[cfg(unix)]
mod release;

#[cfg(all(unix, test))]
mod tests;

#[cfg(unix)]
pub use folder::{Access, Folder, effective_user};
