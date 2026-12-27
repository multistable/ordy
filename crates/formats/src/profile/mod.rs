// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile: what `profile` returns of a codebase's graph, as the page `docs/spec/profile.md` states it.
//!
//! [`result`] holds the profile and its parts, [`parts`] its roots,
//! [`imports`] what its statements name outside the codebase,
//! [`projects`] its list by project, [`held`] what holds across the lists
//! of a part, [`links`] the links that are left out, [`listed`] the files
//! or items that a part names, no more than a bound of them, [`read`] how
//! a profile is read, [`unresolved`] the calls whose names their files do
//! not work out and the graph's digest, [`typical`] what it says of a
//! typical change, and [`schema`] its committed schema.

mod held;
mod imports;
mod links;
mod listed;
mod parts;
mod projects;
mod read;
mod result;
mod schema;
mod typical;
mod unresolved;

#[cfg(test)]
mod tests;

pub use imports::{External, Imports, Missing, Package, Several, StandardLibrary};
pub use links::{LeftLink, NotThrough};
pub use listed::{Bounded, LISTED, Listed};
pub use parts::{DroppedRoot, PassedOver, RootSource, Roots, UsedRoot, Why};
pub(crate) use parts::{bounded, used_root, used_value};
pub use projects::Project;
pub use read::ProfileError;
pub(crate) use read::{count, cycles, listed, object};
pub use result::{
    Cycles, Files, LeftOut, PROFILE_VERSION, Possible, Profile, Revision, Unread, WHEN,
};
pub(crate) use schema::revision_schema;
pub use schema::{PROFILE_SCHEMA, profile_schema};
pub use typical::{Affect, Assumed, AtImport, Typical, Unknown};
pub use unresolved::UnresolvedCall;
