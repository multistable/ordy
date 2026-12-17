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
//! `chains.rs` lists each pair's chains, and `report.rs` holds the answer;
//! the pieces that depend on none of each other run on `graph`'s `Spread`;
//! `migrate/` writes the contracts as native declarations over the
//! repository's own paths.

mod chains;
mod check;
mod contract;
mod fields;
mod given;
mod ignores;
mod ini;
mod migrate;
mod modules;
mod nominate;
mod options;
mod report;
mod table;
mod translate;

pub use check::{check, check_modules};
pub use contract::slug;
pub use given::{FILES, Given, options};
pub use migrate::{
    Cause, Folded, Ignores, Left, Migrated, Migration, State, Written, folded, migrate,
    migrate_modules,
};
pub use nominate::Nominated;
pub use options::Options;
pub use report::{Checked, Pair, Report, Verdict};
pub use table::Packages;
