// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder held by its handle, and each file opened, made, renamed or
//! removed relative to it, so that no path is looked up twice and a folder
//! put in the place of one already opened is never reached.
//!
//! What is opened in a folder is opened through no link and without
//! waiting for a pipe's other end, so that a link, a pipe or a device that
//! stands where a file should is told by the handle, never followed or
//! waited on; and [`Folder::beneath`] opens a file down a whole path where
//! the system itself holds that no part of it is a link. The crate holds
//! the calls and no policy: which mode a file is made with, and what is
//! done with what was opened, are its callers'.
//!
//! On Unix alone: elsewhere the crate holds nothing, and a caller looks a
//! file up by its path.

#[cfg(unix)]
mod folder;

#[cfg(unix)]
pub use folder::{Access, Folder, effective_user};
