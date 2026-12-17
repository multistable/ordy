// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project's own facts, read from its packaging files: its roots and its external packages.
//!
//! Of what that line names, the crate holds today what a project's
//! `pyproject.toml` states of its roots, as 1.23 to 1.31 of
//! `docs/spec/graph.md` read it: [`ProjectFiles`] implements the trait
//! [`ports::Projects`]. `value.rs` reads a file's TOML into values of the
//! crate's own, `document.rs` reads one into a document whose every key and
//! value has its line, as a configuration is read, [`written`] writes a
//! document back as TOML's text, and `layout/` reads what each build backend's keys state,
//! a backend to a file. It reads the bytes that it is given, and no file,
//! variable or program of its own; and it says what a file states, each
//! root with the path judged for it, never whether the codebase holds a
//! file there, which the graph judges (1.32).
//!
//! # Examples
//!
//! ```
//! use ordy_project_files::ProjectFiles;
//! use ports::{Projects, Reading, StatedRoot};
//!
//! let file = b"[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"src\"]\n";
//!
//! let paths = vec!["packages/app/src/__init__.py".to_owned()];
//!
//! let reading = ProjectFiles.reading("packages/app", file, &paths, &[]);
//!
//! let stated = StatedRoot::judged_by("packages/app", "packages/app/src");
//! assert_eq!(Some(reading), stated.map(|stated| Reading::Roots(vec![stated])));
//! ```

mod document;
mod files;
mod layout;
mod value;
mod written;

#[cfg(test)]
mod tests;

pub use files::{ProjectFiles, READER};
pub use written::written;
