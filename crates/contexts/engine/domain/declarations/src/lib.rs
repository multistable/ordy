// SPDX-License-Identifier: MIT OR Apache-2.0
//! What rule files declare: their keys, closed, and their reading into rules, with no file access.
//!
//! `document.rs` holds a [`Table`] as a file's reader gives it: each
//! [`Entry`] with its line, and its [`Value`]. `keys/` holds the closed
//! set of keys of each table, [`Keyed`], and the nearest of them to a key
//! that is none. [`read`] reads a document into [`Declarations`]: the rules
//! of its `[[forbid]]` and `[[acyclic]]`, each a
//! [`Declaration`](rules::Declaration) with the file and the line that
//! declare it, and the default rules that it declines; `values.rs` reads
//! one key's value. A [`Fault`] is what the text alone shows to be wrong,
//! at its line, with its [`Reason`]. [`Declarations::judged`] is the rule
//! set of a check. [`read_local`] reads a local file, an `ordy.toml` beneath
//! the top, which [`resolve`] gives to the unit whose folder holds it, and
//! [`within`] holds each rule that speaks for one unit to it on a head.
//! [`drafted`] writes a draft as the document that declares it, and [`held`]
//! holds that a check of a graph keeps every rule of one. [`rule_changes`]
//! compares the [`RuleFiles`] of a base with a head's, place by place, each
//! value in its normal form, and gives each [`RuleChange`]. The statements
//! are those of `docs/spec/documents.md`, of sections 12 to 15 of
//! `docs/spec/rules.md`, of 3.12 of `docs/spec/check.md` and of section 3
//! of `docs/spec/init.md`.
//!
//! # Examples
//!
//! ```
//! use ordy_declarations::{Entry, Table, Value, read};
//!
//! let text = |key: &str, line, text: &str| Entry {
//!     key: key.to_owned(),
//!     line,
//!     value: Value::Text(text.to_owned()),
//! };
//! let forbid = Table {
//!     line: 1,
//!     entries: vec![
//!         text("id", 2, "domain-loads-no-client"),
//!         text("from", 3, "shop/domain"),
//!         text("to", 4, "shop/clients"),
//!     ],
//! };
//! let document = Table {
//!     line: 1,
//!     entries: vec![Entry {
//!         key: "forbid".to_owned(),
//!         line: 1,
//!         value: Value::List(vec![(1, Value::Table(forbid))]),
//!     }],
//! };
//!
//! let declarations = read(&document, "ordy.toml")?;
//!
//! let judged: Vec<String> = declarations
//!     .judged()
//!     .into_iter()
//!     .map(|declaration| declaration.rule.id)
//!     .collect();
//! assert_eq!(
//!     judged,
//!     [
//!         "ordy/no-cycle-at-import",
//!         "ordy/no-missing-import",
//!         "domain-loads-no-client"
//!     ]
//! );
//! # Ok::<(), ordy_declarations::Fault>(())
//! ```

mod aside;
mod changes;
mod closure;
mod document;
mod drafted;
mod fault;
mod findings;
mod grants;
mod keys;
mod local;
mod places;
mod published;
mod read;
mod resolve;
mod resolved;
mod roots;
mod templates;
mod units;
mod values;
mod why;

pub use aside::{Aside, Limited, Placed, Taken};
pub use changes::{Added, Altered, Carried, Part, RuleChange, RuleFiles, Stood, rule_changes};
pub use document::{Entry, Table, Value};
pub use drafted::{drafted, held};
pub use fault::{Fault, QUOTED, Reason, Templated, quoted, unwritten};
pub use grants::weighed;
pub use keys::{Holds, KeyRow, Keyed};
pub use local::{Beside, Held, Local, Within, folder_of, read_local, within};
pub use read::{Declarations, READ, VERSION, read};
pub use resolve::{
    Attached, Emptied, Found, Granted, Grants, Of, Refused, Resolved, Says, Unit, resolve,
};
pub use roots::{ROOTS, Roots, Unrooted, roots};
pub use templates::{Given, Inherited, Instances, Judges, Limits, Sets, Template};
pub use units::{Level, Mechanisms, PublishedTo, Units, Words};
pub use values::{PART, RESERVED};
pub use why::Why;
