// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program as a caller meets it: its two streams and its exit status, in `process.rs`; in `compatible.rs`, each tree under `trees/`, checked as import-linter 2.15 answered it; in `checked.rs`, the check of a change asked of clones that `git` made, and in `checked/first_hour.rs` and `checked/moved.rs`, the second layers of the case of the first minute and of the moved contracts, each run over the history that it states; in `stated/case.rs`, how a case's second layer is read and made, and in `stated/impacted.rs`, the tests that a change can reach, asked of repositories that `git` made, the case of a selection among them; in `profile.rs`, `projects.rs`, `by_project.rs`, `marked.rs` and `links.rs`, what it answers of a repository's working tree that `git` made, the last through the tree's links; in `roots.rs`, the roots that it reads one under, inferred or given by the configuration's key `roots`; and, in `profile/limit.rs`, every path that a caller gives and that every system refuses as too long, answered alike, and a folder given from a working folder from which its whole path passes the limit; in `threads.rs`, the same answer on as many threads as its variable asks for; in `questions.rs`, the questions asked of one, from its top and from a folder below it, and in `questions/looped.rs` and `questions/ran.rs` the reach of loops, listings, callees and child programs held to what `CPython` loaded; and in `offered.rs` and `shells.rs` each next action that they offer, run as written, in `bash` and `zsh` too; in `cache.rs`, the same answer whatever its cache holds, and on a second worktree that starts from the first's cache, and in `cache/written.rs`, whether or not it keeps a range's head where a project's reading moves; and, in `lines.rs`, every line that a leaf states, run as written over a tree that `git` made. The trees are made on Unix.

#[cfg(unix)]
mod by_project;
#[cfg(unix)]
mod cache;
#[cfg(unix)]
mod checked;
#[cfg(unix)]
mod compatible;
#[cfg(unix)]
mod lines;
#[cfg(unix)]
mod links;
#[cfg(unix)]
mod marked;
#[cfg(unix)]
mod offered;
mod process;
#[cfg(unix)]
mod profile;
#[cfg(unix)]
mod projects;
#[cfg(unix)]
mod questions;
#[cfg(unix)]
mod roots;
#[cfg(unix)]
mod shells;
#[cfg(unix)]
mod stated;
#[cfg(unix)]
mod threads;
