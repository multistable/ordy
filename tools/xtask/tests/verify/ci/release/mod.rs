// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the release, its dry run and its one job that
//! publishes: held whole by equality with the tables of `table.rs`,
//! `table/` and `scripts/`, as the other workflows are by theirs; and held
//! to admit a credential to that job alone, from `main`, in its
//! environment, by the allow-lists of `credentials.rs` through the holder
//! of `../credentials/`, so that an edit that changes the workflow and its
//! tables together still cannot make another job publish. `planted.rs` plants each
//! way in, and `profiles.rs` holds what it builds with; `whole.rs` holds
//! the workflow whole to its tables. `attached.rs` and `added.rs` run
//! three of the job's steps as the workflow holds them: the entry that it
//! attaches is the command's line, the schemas and the registry are the
//! committed ones, and it publishes from the commit that added the entry
//! alone. `versions.rs` runs three more, with a stand-in `git` and `gh`: it
//! takes a release and an alpha alone, and makes an alpha's GitHub release
//! a pre-release and a release's the repository's latest. `programs.rs`
//! holds that no script runs a program that a runner of the release lacks.

mod added;
mod attached;
mod credentials;
mod notices;
mod planted;
mod profiles;
mod programs;
mod scripts;
mod table;
mod tools;
mod versions;
mod whole;

pub(super) use credentials::reaching;
pub(super) use programs::lacking;
pub(super) use tools::fetched;
