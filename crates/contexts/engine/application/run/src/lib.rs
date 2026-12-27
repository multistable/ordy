// SPDX-License-Identifier: MIT OR Apache-2.0
//! A run: it builds the graph asked, applies the domain's decisions, and spells the answers in the published language.
//!
//! A face asks through one function for each question, and is handed the
//! answer in the published language of `formats`, or the refusal with the
//! folder that a next action may name ([`Refused`]).
//! [`profile()`] is one question: given an [`Engine`], the graph that is
//! [`Asked`] and the program's version, it returns what
//! `docs/spec/profile.md` states. [`why()`], [`reach()`] and
//! [`dependents()`] are the others: each is given a [`Question`] beside,
//! and returns what `docs/spec/questions.md` states, or the refusal, with
//! what a next action may name ([`Answered`], [`Refused`]). An engine answers in the engine's own
//! words, a [`Profile`] of the files as they stand or of a fixed revision,
//! with its [`Files`], each [`Cycle`] and what is [`Unread`] or
//! [`LeftOut`], or says why it has no answer ([`Unanswered`]); the spelling
//! of either is this crate's alone.
//!
//! The crate holds two engines. [`Building`] builds the graph asked from
//! the [`Outside`] that its host composes, the working trees, the parser,
//! the reader of projects' files and the caches of the adapters that the
//! host chooses, with the number of [`Threads`] that read a codebase's
//! files at once: it reads the working tree at the folder asked, each file
//! from what an earlier run kept of the tree where it can, links its codebase under
//! the roots given, stated by its projects' files or inferred, and profiles
//! the frozen graph. [`InMemory`] answers what it was given, and
//! stands for the engine in a face's tests.
//!
//! # Examples
//!
//! ```
//! use ordy_run::{Asked, Cycle, Files, InMemory, Profile, Unread, profile};
//!
//! let cycle = Cycle::of(["b.py".to_owned(), "a.py".to_owned()]).ok_or("two files make a cycle")?;
//! let held = Profile::working([0; 32], Files { source: 3, test: 1, through_links: 0 }, vec![cycle], Unread::default());
//! let engine = InMemory::new().with_profile(Asked::HERE, held);
//!
//! let spelled = profile(&engine, &Asked::here(), "0.1.0").map_err(|refused| refused.refusal.reason().to_owned())?;
//! assert_eq!(
//!     spelled.value().to_string(),
//!     r#"{"format_version":2,"producer":"ordy 0.1.0","revision":{"working":{}},"digest":"0000000000000000000000000000000000000000000000000000000000000000","files":{"source":3,"test":1,"through_links":0},"roots":{"used":{"count":0,"total":0,"truncated":false,"roots":[]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]},"passed_over":{"count":0,"total":0,"truncated":false,"projects":[]},"by_project":{"count":0,"total":0,"truncated":false,"projects":[]}},"imports":{"external":{"statements":0,"packages":{"count":0,"total":0,"truncated":false,"names":[]},"standard_library":{"packages":0,"statements":0}},"missing":{"statements":0,"names":0},"several":{"names":0}},"cycles":{"when":"at-import","count":1,"largest":{"count":2,"total":2,"truncated":false,"files":["a.py","b.py"]},"possible":{"count":0}},"unread":{"not_admitted":{"count":0,"total":0,"truncated":false,"files":[]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"links":{"count":0,"total":0,"truncated":false,"links":[]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"environments":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}},"cut_at_bound":false},"unresolved":{"count":0,"total":0,"truncated":false,"calls":[]}}"#
//! );
//!
//! let refused = profile(&engine, &Asked::at("nope"), "0.1.0").err().ok_or("no folder is there")?;
//! assert_eq!(refused.refusal.reason(), "unknown_folder");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod because;
mod build;
mod calls;
mod check;
mod compatible;
mod drafted;
mod engine;
mod flat;
mod impact;
pub mod impacted;
pub mod judged;
mod migrated;
mod opened;
mod profile;
mod question;
mod resolve;
mod spell;

/// What a profile says of a typical change, in the selection's own words.
pub use ::impact::{Affected, NEEDED, Quartiles, Typical, Unknown};
pub use because::Because;
pub use build::Threads;
pub use calls::UnresolvedCalls;
pub use check::Named;
/// The compatible reading's own words, which a check's report is given in.
pub use compat;
pub use compatible::{Checked, Unchecked};
pub use drafted::{Draft, Drafted, Needed};
pub use engine::{Asked, Building, Engine, InMemory, NoRecordings, Outside, Unanswered};
pub use flat::{Frozen, Unfrozen};
pub use migrated::{How, Migrated, Text, Unmigrated};
pub use opened::{Opened, Unopened};
pub use profile::{
    Assumed, Cycle, Dropped, Files, Imports, LeftOut, NotThrough, Package, Passed, Profile,
    Project, Root, Roots, Source, Unread, UnresolvedCall, Why,
};
pub use question::{
    Chain, Counted, Found, Given, Hop, HopWord, Members, Part, Posed, Question, Sure, Unasked,
    Witness,
};
pub use spell::{
    Answered, Drafting, Freezing, Migrating, Native, Reaching, Refused, Written, check, dependents,
    freeze, impact, init, migrate, native, profile, query, reach, rule_files, snapshot, why,
};
