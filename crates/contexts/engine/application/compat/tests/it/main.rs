// SPDX-License-Identifier: MIT OR Apache-2.0
//! The compatible reading held to import-linter 2.15, and to 2.18 where 2.18 reads a file otherwise: what 2.18 accepts that 2.15 reads otherwise or not at all, the cases recorded from 2.15, on the inputs of its own tests and on the contract files of the corpus, the order in which it refuses an exhaustive contract's options, the chains that a pair lists, a `forbidden` contract's pairs each as that pair alone gives it, the layers that grimp refuses for standing one inside another, the forbidden modules that import-linter does not see, the files that it does not, and each contract file migrated and frozen back to itself.

mod accepted;
mod cases;
mod chains;
mod corpus;
mod dead;
mod exhaustive;
mod frozen;
mod migrated;
mod queries;
mod renamed;
mod toml;
mod translated;
mod unseen;
mod upstream;
