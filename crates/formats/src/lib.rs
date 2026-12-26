// SPDX-License-Identifier: MIT OR Apache-2.0
//! The published language: the one output of a command, its refusals, the registry of codes and reasons, the tree's description, a profile and a run's record, with their schemas.
//!
//! Every command prints one [`Output`], as one line of JSON that carries its
//! [`FORMAT_VERSION`]. A command that is not answered with what was asked
//! carries a [`Refusal`]: a [`Code`], which sets the [`ExitClass`], a
//! [`Reason`] from the one registry, a message, the details and a fix.
//! `describe` returns a [`Description`]: the [`Tree`], or one [`Leaf`] of it.
//! Each published shape has a JSON Schema committed beside the crate,
//! [`OUTPUT_SCHEMA`] and [`DESCRIPTION_SCHEMA`], and the registry is data,
//! [`REGISTRY`], with its own schema, [`REGISTRY_SCHEMA`]. A run's
//! [`Record`] says which rules it judged, each with its [`Verdict`], and
//! each [`Finding`]; it carries its own [`RECORD_VERSION`], and its schema
//! is [`RECORD_SCHEMA`]. `docs/spec/record.md` states the record.
//! `profile` returns a [`Profile`]: what wrote it, the [`Revision`] of the
//! files that it read, how many files of each kind a graph holds, its
//! cycles at import and what was not read, each list of files as a
//! [`Listed`]; it carries its own [`PROFILE_VERSION`], its schema is
//! [`PROFILE_SCHEMA`], and `docs/spec/profile.md` states it.
//! `why` returns a [`Chain`], the witness that one set reaches another
//! with each [`Hop`] that a record's chain also holds, and `reach` and
//! `dependents` a [`Selection`], each member with its certainty; their
//! schemas are [`CHAIN_SCHEMA`] and [`SET_SCHEMA`], and
//! `docs/spec/questions.md` states them.
//! A run's [`Decision`] says which change it decided, and the test files
//! that the change owes, each [`Tested`], or every test, each ground
//! [`Unnarrowed`]; it carries its own [`DECISION_VERSION`], its schema is
//! [`DECISION_SCHEMA`], and sections 9 and 10 of `docs/spec/record.md`
//! state it.
//! `impact` returns an [`Impact`], the tests that a change can reach, each
//! a [`Reachable`], with each [`Ground`] on which every test is to run and
//! each [`Pull`]; it carries its own [`IMPACT_VERSION`], its schema is
//! [`IMPACT_SCHEMA`], and `docs/spec/impact.md` states it.
//! [`Recording::read`] reads a [`Recording`], what one run of a suite
//! was seen to use; it carries its own [`RECORDING_VERSION`], the schema of
//! one of its lines is [`RECORDING_SCHEMA`], and section 6 of
//! `docs/spec/impact.md` states it. The reader reads
//! [`DEPRECATED_RECORDING_VERSION`] too, whose schema is
//! [`DEPRECATED_RECORDING_SCHEMA`].
//! `init` returns a [`Draft`], the configuration that it wrote and each
//! [`DraftedUnit`] that it declares; it carries its own [`DRAFT_VERSION`],
//! its schema is [`DRAFT_SCHEMA`], and `docs/spec/init.md` states it.
//! `rules freeze` returns a [`Frozen`], the file of import-linter's
//! contracts that it made and each rule left out, widened or narrowed, a
//! [`ListedRule`]; it carries its own [`FROZEN_VERSION`], its schema is
//! [`FROZEN_SCHEMA`], and section 7 of `docs/spec/migrate.md` states it.
//! A [`RuleFile`] states the file that a person writes, as the crate that
//! reads its keys gives it; its schema is [`CONFIGURATION_SCHEMA`] for a
//! configuration and [`LOCAL_FILE_SCHEMA`] for a local file, and section 10
//! of `docs/spec/documents.md` states them.
//! `docs/spec/output.md` states what a reader may rely on, and [`breaks`]
//! names each change to a schema that an older reader could not read.
//!
//! # Examples
//!
//! ```
//! use ordy_formats::{Code, Outcome, Output, Reason};
//!
//! let line = r#"{"format_version":1,"ok":false,"command":"ordy nope","error":{"code":"usage","reason":"unknown_command","message":"No command of the tree has this path.","details":{"command":"nope"}},"fix":"Call a command of the tree: the next actions describe the nearest leaf and list every leaf.","next_actions":[]}"#;
//! let output = Output::read(line)?;
//! let Outcome::Refusal { refusal, .. } = output.outcome() else {
//!     return Err("the line is a refusal".into());
//! };
//! assert_eq!(refusal.code(), Code::Usage);
//! assert_eq!(refusal.known(), Some(Reason::UnknownCommand));
//! assert_eq!(output.exit_class().number(), 2);
//! assert_eq!(output.line(), line);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod compatible;
mod decision;
mod depth;
mod draft;
mod frozen;
mod impact;
mod migration;
mod output;
mod profile;
mod question;
mod record;
mod recording;
mod rule_file;
mod version;

pub use compatible::{
    COMPATIBLE_SCHEMA, COMPATIBLE_VERSION, Compatible, Cycle, Judged, Judgment, Pair, Unseen,
    compatible_schema,
};
pub use decision::{
    DECISION_SCHEMA, DECISION_VERSION, Decided, Decision, DecisionError, RecordingGiven, Tested,
    TestedBy, Unnarrowed, UnnarrowedBy, decision_schema,
};
pub use depth::DEPTH;
pub use draft::{DRAFT_SCHEMA, DRAFT_VERSION, Draft, DraftedUnit, draft_schema};
pub use frozen::{FROZEN_SCHEMA, FROZEN_VERSION, Frozen, ListedRule, frozen_schema};
pub use impact::{
    Ground, GroundBy, IMPACT_SCHEMA, IMPACT_VERSION, Impact, Link, OpenCall, Pull, Reachable,
    ReachableBy, RecordingRead, Suite, Widened, WideningFile, impact_schema,
};
pub use migration::{
    Became, IgnoredImports, MIGRATION_SCHEMA, MIGRATION_VERSION, MigratedContract, Migration,
    NotWritten, NotWrittenCause, WrittenFile, migration_schema,
};
pub use output::{
    Before, Code, DESCRIPTION_SCHEMA, Description, ECHO, Effect, ExitClass, FORMAT_VERSION,
    Generated, LINE, Leaf, NextAction, OUTPUT_SCHEMA, Outcome, Output, Owed, PROGRAM, QUOTE,
    Quoting, REGISTRY, REGISTRY_SCHEMA, ReadError, Reason, Refusal, Released, Tree, TreeEntry,
    TreeOption, breaks, cut, description_schema, echo, generated, narrowings, opened,
    output_schema, outside, owed, plain, published, quoted, registry, registry_schema, released,
    schemas,
};
pub use profile::{Affect, AtImport, Typical, Unknown};
pub use profile::{
    Bounded, Cycles, DroppedRoot, External, Files, Imports, LISTED, LeftLink, LeftOut, Listed,
    Missing, NotThrough, PROFILE_SCHEMA, PROFILE_VERSION, Package, PassedOver, Possible, Profile,
    ProfileError, Project, Revision, RootSource, Roots, Several, StandardLibrary, Unread,
    UnresolvedCall, UsedRoot, WHEN, Why, profile_schema,
};
pub use question::{
    CHAIN_SCHEMA, CHAIN_VERSION, Chain, Member, Members, SET_SCHEMA, SET_VERSION, Selection,
    Witness, chain_schema, set_schema,
};
pub use record::{
    ACCEPT_MATCHES_NOTHING, Accept, Altered, BENEATH_THE_TOP, Base, BaseFrom, Configuration,
    Counts, DeclarationFinding, EXCEPTION_MATCHES_NOTHING, Edge, Finding, Hop, HopWord,
    IgnoredPath, Lines, LocalFile, MATCHES_NOTHING, Mode, NOT_A_UNIT, NOT_EXHAUSTIVE, OUTSIDE,
    OVER_LIMIT, OVERRIDDEN, Paid, Place, RECORD_SCHEMA, RECORD_VERSION, Record, RecordError,
    Related, RuleChange, RuleChanges, RuleRecord, SAME_NAME, SHOWN, Shown, Span, Split, State,
    UNIMPORTABLE, UNITS_NEST, UNUSED, Undecided, Unresolved, Verdict, record_schema,
};
pub use recording::{
    Actor, DEPRECATED_RECORDING_REMOVED_IN, DEPRECATED_RECORDING_SCHEMA,
    DEPRECATED_RECORDING_VERSION, RECORDING_SCHEMA, RECORDING_VERSION, Ran, Recording,
    RecordingError, Use, Used, deprecated_recording_schema, recording_schema,
};
pub use rule_file::{CONFIGURATION_SCHEMA, LOCAL_FILE_SCHEMA, RuleFile, RuleKey, RuleValue};
