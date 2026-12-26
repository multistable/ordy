// SPDX-License-Identifier: MIT OR Apache-2.0
//! The compatible reading: import-linter 2.15's contracts, read from the file that it reads, translated into native rules and judged on the graph, and answered in import-linter's terms (`docs/spec/compat.md`).
//!
//! `given.rs` holds the file as read; `ini/` reads an INI file as Python's
//! `configparser` does; `options.rs` takes the session's and each
//! contract's options from it, or from a `pyproject.toml`'s table; `fields/` and `contract.rs` make each
//! contract as import-linter does; `table/` finds grimp's modules in the
//! graph's files and makes the graph of them that contracts are judged on, and says which files may be among them, which a check reads;
//! `modules.rs` names that graph's files by their modules, each name split once into the tree of
//! its parts of `modules/names.rs`, on which module expressions are matched; `ignores.rs` reads ignored imports into a cut;
//! `translate/` reads each contract into rules, and finds an exhaustive
//! contract's undeclared modules; `nominate.rs` ports grimp's
//! nomination of the imports that break cycles; `check.rs` judges them all,
//! `chains.rs` lists each pair's chains, `dead.rs` warns of each forbidden
//! module that import-linter does not see, and `report.rs` holds the answer;
//! the pieces that depend on none of each other run on `graph`'s `Spread`;
//! `migrate/` writes the contracts as native declarations over the
//! repository's own paths; `freeze/` writes native declarations back as
//! one flat contract file, written by `ini/write.rs`; `normal.rs` reads
//! a contract file in the normal form that a round trip compares; and
//! `queries/` answers grimp's read-only queries of the module graph.

mod chains;
mod check;
mod contract;
mod dead;
mod fields;
mod freeze;
mod given;
mod ignores;
mod ini;
mod migrate;
mod modules;
mod nominate;
mod normal;
mod options;
mod queries;
mod report;
mod table;
mod translate;

pub use check::{check, check_modules};
pub use contract::slug;
pub use freeze::{Flat, Frozen, Listed, Listing, freeze};
pub use given::{FILES, Given, options};
pub use migrate::{
    Cause, Folded, Ignores, Left, Migrated, Migration, State, Written, folded, migrate,
    migrate_modules,
};
pub use modules::Scope;
pub use nominate::Nominated;
pub use normal::{Normal, Normalized, normalized};
pub use options::Options;
pub use queries::{Dependency, Externals, Layer, ModuleGraph, Route, TypeChecking, Unqueried};
pub use report::{Checked, Pair, Report, Unseen, Verdict};
pub use table::{Packages, Roots, Unbuilt, read_files, roots_that_find};
