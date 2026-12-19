// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints on the hubs, the `AGENTS.md` files that an agent reads from the
//! root down to where it works: the stage `guides` of `verify`.
//!
//! The stage is [`Guides`]. The hubs, the crates and where a hub is owed are
//! read once ([`tree`]), and so are the guides that are no hub, the skills,
//! the patterns and the rule cards ([`roster`]); a guide's Markdown is read
//! by a parser ([`markdown`]); the classes and their allowances are
//! [`class`]'s table, and the lints that a guide may name are
//! [`crate::lints`]'s. A hub's first line and its map are written by
//! [`generated`], which the example `hubs` runs for `cargo xtask gen`.
//!
//! | Id | What it holds |
//! |---|---|
//! | `GUIDE-001` | every link, path, code name and lint id that a guide or a file of the project at the top names resolves, none leads outside the repository, and every hub is reached from the root hub by links ([`claims`]); what a guide names as holding a rule, after the words `held by` on their line or in the column that they head, is a name that the code holds, a lint of the workspace, or a key with its file ([`claims::held`]) |
//! | `GUIDE-002` | each hub inside its class's lines and tokens, at least 2% under them when the change grew it, the allowances along every chain inside 7,800 tokens, and a chain's hubs inside 32 KiB of real bytes ([`allowance`]); the rule cards and the skills' descriptions inside what an agent always reads ([`skills::loaded`]) |
//! | `GUIDE-003` | every part that owes a hub has one, and every hub has a class and is a file of its own; the header, and the fixed sections in their order; no raw HTML; `## Language` where the class requires it alone; the first line and the map as `cargo xtask gen` writes them ([`shape`]) |
//! | `GUIDE-004` | a skill's front matter, the sizes of an index, a reference, a pattern and a rule card, no raw HTML in any of them, and each reference linked from its index ([`skills::form`]); no skill and no command file under a name that a harness keeps for itself ([`skills::reserved`]) |
//! | `GUIDE-005` | no calendar date, no to-do mark and no promise of what is to come in a guide's prose ([`standing::prose`]) |
//! | `GUIDE-007` | no guide prescribes a command that the guard refuses to an agent, a run of a whole tier first among them ([`standing::tiers`]) |
//! | `GUIDE-009` | no `CLAUDE.md` sits in a folder that holds a hub ([`beside`]) |
//! | `GUIDE-011` | a change that removes or moves a file brings the hub nearest above it, or a `Guides-Ack` trailer says why not ([`standing::moved`]) |
//! | `WORD-002` | a name under a hub's `## Language` that has a code name's form is an identifier of the sources that its statement names ([`words::names`]) |
//! | `WORD-003` | a hub's `## Language` states what its part owns in the form that is read; a word that two hubs own is no finding ([`words::owner`]) |
//!
//! The stage runs for a change that touches a hub, a `CLAUDE.md`, a skill,
//! a pattern or a rule card, a skill or a command file of a harness
//! ([`skills::reserved::watched`]), a file of the project at the top that
//! `GUIDE-001` reads ([`roster::TOP_FILES`]), `crates/map.toml`, a manifest, which adds or
//! moves a crate, a Rust file, whose first doc paragraph may be a hub's
//! first line and whose items a guide may name, or a Python source of the
//! member, whose names the member's hub may state, and for a change that
//! deletes a file, which a guide may name. It
//! judges the hubs that own
//! a changed path, those of its folder and of each folder above it, and the
//! hubs owed there ([`Scope`]); every hub when the changed set is unknown,
//! as under `--all`, where the hubs that the change grew are still read
//! against its base. The guides that are no hub are few, and name paths
//! anywhere in the tree: every one of them is judged whenever the stage
//! runs. What a hub names as holding a rule is judged in every hub when the
//! change touches a Rust or Python file, since the name that it removes may
//! be one that the hub of another part gives ([`claims::held`]). The tree is
//! what git holds, and a file that git ignores answers
//! no claim of a guide ([`tree`]).

pub mod allowance;
pub mod beside;
pub mod claims;
pub mod class;
pub mod generated;
pub mod markdown;
pub mod roster;
mod scope;
pub mod shape;
pub mod skills;
mod stage;
pub mod standing;
#[cfg(test)]
mod stub;
pub mod tree;
pub mod words;

#[cfg(test)]
mod tests;

pub use scope::{NO_COMMIT, Scope, watched};
pub use stage::Guides;
