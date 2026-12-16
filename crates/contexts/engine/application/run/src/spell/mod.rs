// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling: where the engine's own words meet the published language, and the function of each question that a face asks: `profile`, `why`, `reach`, `dependents`, `check` and `impact`.

mod asides;
mod compatible;
mod declared;
mod impact;
mod local;
mod native;
mod profile;
mod question;
mod refused;

#[cfg(test)]
mod tests;

pub use compatible::check;
pub use impact::{Reaching, Written, impact};
pub use native::{Native, native};
pub use profile::profile;
pub use question::{Answered, dependents, reach, why};
pub use refused::Refused;
