// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a root file declares: its keys, closed, and their reading into rules, with no file access.
//!
//! `document.rs` holds a [`Table`] as a file's reader gives it: each
//! [`Entry`] with its line, and its [`Value`]. `keys.rs` holds the closed
//! set of keys of each table, [`Keyed`], and the nearest of them to a key
//! that is none. [`read`] reads a document into [`Declarations`]: the rules
//! of its `[[forbid]]` and `[[acyclic]]`, each a
//! [`Declaration`](rules::Declaration) with the file and the line that
//! declare it, and the default rules that it declines; `values.rs` reads
//! one key's value. A [`Fault`] is what the text alone shows to be wrong,
//! at its line, with its [`Reason`]. [`Declarations::judged`] is the rule
//! set of a check. The statements are those of `docs/spec/documents.md` and
//! of section 12 of `docs/spec/rules.md`.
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

mod closure;
mod document;
mod fault;
mod findings;
mod grants;
mod keys;
mod places;
mod published;
mod read;
mod resolve;
mod templates;
mod units;
mod values;
mod why;

pub use document::{Entry, Table, Value};
pub use fault::{Fault, QUOTED, Reason, Templated, quoted, unwritten};
pub use grants::weighed;
pub use keys::Keyed;
pub use read::{Declarations, VERSION, read};
pub use resolve::{Emptied, Found, Granted, Grants, Of, Refused, Resolved, Says, Unit, resolve};
pub use templates::{Given, Inherited, Instances, Judges, Limits, Sets, Template};
pub use units::{Level, Mechanisms, PublishedTo, Units, Words};
pub use why::Why;
