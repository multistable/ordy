// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which crates a change affects: the crate that holds a changed file, and
//! each crate whose source reads it.
//!
//! A changed file belongs to the crate whose manifest's folder is the longest
//! that holds it ([`owner`]). A file that a crate's source reads from outside
//! that folder is that crate's too ([`crate::affected::reads`]): a change to
//! it affects each crate that reads it, and a file of one crate that another
//! reads affects both. A file that the workspace's build reads
//! ([`WORKSPACE_FILES`]) affects every crate, as does this tool's
//! configuration of nextest ([`NEXTEST_CONFIG`]), which lies in a crate's
//! folder and under which every crate's tests run.

use std::path::Path;

use crate::affected::reads::Reads;
use crate::changed::Change;
use crate::context::{Context, Package};

/// The files outside every crate that the build, the lints or the run of
/// every crate's tests read. A file that only a crate's source reads is no
/// entry: it is that crate's, and the reads find it
/// ([`crate::affected::reads`]).
pub const WORKSPACE_FILES: [&str; 11] = [
    "Cargo.toml",
    "Cargo.lock",
    ".cargo/config.toml",
    ".cargo/config",
    "rust-toolchain.toml",
    "rust-toolchain",
    "clippy.toml",
    ".clippy.toml",
    "rustfmt.toml",
    ".rustfmt.toml",
    ".config/nextest.toml",
];

/// The name of nextest's configuration in this tool's folder, which holds the
/// profile that every crate's tests run under.
pub const NEXTEST_CONFIG: &str = "nextest.toml";

/// Names what a change affects in the Rust workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scope {
    /// No crate.
    Nothing,
    /// Every crate, and every test.
    Workspace,
    /// These crates, by name, and every test of each: in the order of the
    /// changed set, each crate once, the crate that holds a file before
    /// those that read it.
    Crates(Vec<String>),
}

/// Returns what the context's change affects in the Rust workspace.
#[must_use]
pub fn scope(context: &Context) -> Scope {
    let paths = match &context.change {
        Change::Unknown(_) => return Scope::Workspace,
        Change::Known { paths, .. } => paths,
    };
    if paths
        .iter()
        .any(|changed| read_by_every_crate(context, &changed.path))
    {
        return Scope::Workspace;
    }
    let reads = match &context.reads {
        Reads::Known(reads) => reads.as_slice(),
        // Which crate reads a changed file is unknown: more than the change
        // needs, never less.
        Reads::Unknown(_) if !paths.is_empty() => return Scope::Workspace,
        Reads::Unknown(_) => &[],
    };
    let mut crates: Vec<String> = Vec::new();
    for changed in paths {
        let holder = owner(&context.packages, &changed.path).map(|package| package.name.as_str());
        let readers = reads
            .iter()
            .filter(|read| read.holds(&changed.path))
            .map(|read| read.package.as_str());
        for name in holder.into_iter().chain(readers) {
            if !crates.iter().any(|chosen| chosen == name) {
                crates.push(name.to_owned());
            }
        }
    }
    if crates.is_empty() {
        Scope::Nothing
    } else {
        Scope::Crates(crates)
    }
}

/// Returns whether every crate's build or tests read `path`: a file of
/// [`WORKSPACE_FILES`], or this tool's configuration of nextest.
#[must_use]
pub fn read_by_every_crate(context: &Context, path: &str) -> bool {
    WORKSPACE_FILES.contains(&path)
        || Path::new(path) == Path::new(&context.home).join(NEXTEST_CONFIG)
}

/// Returns the crate that `path` belongs to: the one whose manifest's
/// folder is the longest that holds it.
#[must_use]
pub fn owner<'a>(packages: &'a [Package], path: &str) -> Option<&'a Package> {
    packages
        .iter()
        .filter_map(|package| {
            let folder = package.manifest.strip_suffix("Cargo.toml")?;
            path.starts_with(folder).then_some((package, folder.len()))
        })
        .max_by_key(|(_, length)| *length)
        .map(|(package, _)| package)
}

/// Returns the crates that the crate `name` is built from: itself, and each
/// that one of them needs for its build.
#[must_use]
pub fn built_from<'a>(packages: &'a [Package], name: &str) -> Vec<&'a Package> {
    let mut found: Vec<&Package> = Vec::new();
    let mut asked = vec![name];
    while let Some(next) = asked.pop() {
        if found.iter().any(|package| package.name == next) {
            continue;
        }
        if let Some(package) = packages.iter().find(|package| package.name == next) {
            found.push(package);
            asked.extend(package.needs.iter().map(String::as_str));
        }
    }
    found
}

/// Returns cargo's arguments that choose the affected crates: `whole` for the
/// workspace, else `-p` for each crate. A test stage given them runs every
/// test of each crate they choose.
#[must_use]
pub fn packages(scope: &Scope, whole: &str) -> Vec<String> {
    match scope {
        Scope::Nothing => Vec::new(),
        Scope::Workspace => vec![whole.to_owned()],
        Scope::Crates(crates) => crates
            .iter()
            .flat_map(|name| ["-p".to_owned(), name.clone()])
            .collect(),
    }
}
