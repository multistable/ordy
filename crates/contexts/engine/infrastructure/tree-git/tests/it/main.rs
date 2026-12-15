// SPDX-License-Identifier: MIT OR Apache-2.0
//! The adapter through its public surface, on repositories that each test
//! makes in a folder of its own, under cargo's folder for a test's files,
//! with the `git` program: the oracle, which the tests alone run, as a
//! user whose own files ignore nothing, by a home that the test made
//! empty, or, where a test says so, as a user whose files the test wrote.
//! `repository.rs` holds what is opened and what is refused, `dot_git.rs`
//! what stands as a folder's `.git`, `working.rs` the working tree,
//! `rules.rs` its exclude rules, and which of them ignores a path that no
//! file holds, in a working tree and at a revision, `stated.rs`
//! the exclude file that the
//! repository's own configuration states, `place/` where a file of
//! exclude rules stands, by what the folders are, and what the way to
//! one may pass, `configuration.rs`
//! where the repository's own configuration stands, `own/` the other
//! files of a repository's own folders that the library opens and how
//! every repository is opened, `user.rs` that no
//! file of a user's and no variable of git's own takes part, `names.rs`
//! the names that it lists, `nested.rs` which folders are nested
//! repositories, `links/` a checkout on a system without links, and
//! `reading.rs` what one tree remembers and what it looks at again,
//! `looked/` what it reads of a file that its listing looked at,
//! `memory/` the memory of a tree's folders that one tree keeps for the
//! next,
//! `stamp.rs` where a tree stands and each file's stamp; `revision/` the
//! tree at a fixed revision, read with no checkout; `moved/` what changed
//! between two trees, each move as git's rename detection finds it;
//! `home.rs` writes a user's files and lists a working tree, `git.rs`
//! runs the program, and `room.rs` says where the folders are made. The
//! prepared trees hold links, which the tests make on Unix.

#[cfg(unix)]
mod configuration;
#[cfg(unix)]
mod dot_git;
#[cfg(unix)]
mod git;
#[cfg(unix)]
mod home;
#[cfg(unix)]
mod links;
#[cfg(unix)]
mod looked;
#[cfg(unix)]
mod memory;
#[cfg(unix)]
mod moved;
#[cfg(unix)]
mod names;
#[cfg(unix)]
mod nested;
#[cfg(unix)]
mod own;
#[cfg(unix)]
mod place;
#[cfg(unix)]
mod reading;
#[cfg(unix)]
mod repository;
#[cfg(unix)]
mod revision;
#[cfg(unix)]
mod room;
#[cfg(unix)]
mod rules;
#[cfg(unix)]
mod stamp;
#[cfg(unix)]
mod stated;
#[cfg(unix)]
mod user;
#[cfg(unix)]
mod working;
