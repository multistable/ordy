// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling: where the engine's own words meet the published language, and the function of each question that a face asks: `profile`, `why`, `reach`, `dependents`, `check`, `impact`, `init`, `migrate` and `freeze`; and the files that a person writes, [`rule_files`].

mod asides;
mod changes;
mod compatible;
mod declared;
mod freeze;
mod impact;
mod init;
mod local;
mod migrate;
mod native;
mod profile;
mod question;
mod refused;
mod rule_file;
mod widened;
mod written;

#[cfg(test)]
mod tests;

pub use compatible::check;
pub use freeze::{Freezing, freeze};
pub use impact::{Reaching, impact};
pub use init::{Drafting, init};
pub use migrate::{Migrating, migrate};
pub use native::{Native, native};
pub use profile::{profile, snapshot};
pub use question::{Answered, dependents, query, reach, why};
pub use refused::Refused;
pub use rule_file::rule_files;
pub use written::Written;
