// SPDX-License-Identifier: MIT OR Apache-2.0
//! What may depend on what: an adopter's declarations, drafted and judged on the graph, their breaches and verdicts, and what the base already owes.
//!
//! Of what that line names, the crate holds today two of the three forms
//! of `docs/spec/rules.md`, the forbid, on what its members reach and on
//! what they name, and the acyclic rule; each judged on a graph with its
//! three verdicts, each breach with its identity and its proof; the sign of
//! each rule; what the unit graph shows of a rule; what of a declaration
//! matches nothing; each breach as one diagnostic; and two graphs'
//! judgments compared. It holds no bound, and reads no declaration from a
//! file, which `ordy-declarations` does.
//!
//! A [`Rule`] has an id, a [`Form`], what it follows, the graph's
//! [`Followed`](graph::Followed), and a [`Universe`]: the source files, every file, or the
//! files that a [`Named`] selector names. A forbid's or an acyclic rule's
//! [`Subject`] is a set and a [`Grain`], and a forbid says what it
//! [`Forbids`].
//!
//! [`judge_all`] judges a rule set on one graph: each set once for each
//! text, universe and reading; for the rules that follow one view, one
//! closure of it on the sets that they ask; the strict reading first, and
//! the lenient reading only of a rule that the strict one finds broken; a
//! forbid with `direct = true` by the edges into its second set; and the
//! unit graph first only where a closure would take more than it saves.
//! Each rule has a [`Judgment`]: its [`Verdict`], and each [`Breach`]
//! with its [`Identity`], text alone, its [`Proof`] and its certainty; or
//! [`Unbound`](graph::Unbound), where its subject names the member in hand. [`judge`]
//! judges one rule so, and [`universe_files`] gives the files that it judges,
//! [`universe_set`] the same through the graph's [`Atoms`](graph::Atoms).
//!
//! [`holds`] gives a rule's sign, a [`Holds`]; [`on_units`] what the unit
//! graph shows of it, [`OnUnits`]; [`declared`] what of its declaration
//! matches nothing on a head, asked through the head's atoms, each an
//! [`Unmatched`] of a [`Declared`], and [`unimportable`] whether a forbid's
//! second set names no module there;
//! [`findings`] each breach of a judgment as one [`Finding`], with its
//! [`Span`]; a [`Declaration`] is a rule with what its author says beside
//! it, its [`Mode`] and its [`Place`] among them, and [`defaults`] the two
//! that the program declares itself; and [`undecided`] the missing imports that a
//! rule into missing names leaves [`Undecided`], with why.
//!
//! [`draft`] decides what a codebase that declares nothing would declare
//! first: its units, each [`Drafted`], closed, with what it [`Needed`] as the
//! code stands; [`holders`] gives the paths that may be units of the file
//! at one.
//!
//! [`compare`] compares a rule set's judgments of a base and a head, the
//! two graphs given with their [`Alignment`](graph::Alignment): for each
//! rule, its [`Compared`], each breach of the head [`Stated`] new or owed,
//! its [`State`], and with its cause where it is new, and each breach of
//! the base that the head pays.
//!
//! [`Changes`] is what a check reads: a rule set judged on a head and on
//! each graph of its base, each rule's breaches counted in its
//! [`Standing`], the new ones that stand for the others its
//! [`leads`](Changes::leads), and none [`Built`] but those asked for.
//!
//! # Examples
//!
//! ```
//! use graph::{Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Selector, Snapshot};
//! use ordy_rules::{Forbids, Form, Grain, Rule, Subject, Universe, Verdict, judge};
//!
//! let mut builder = Builder::default();
//! builder.file("billing/ledger.py", Kind::Source);
//! builder.file("billing/client.py", Kind::Source);
//! builder.edge(
//!     "billing/ledger.py",
//!     "billing/client.py",
//!     Certainty::Certain,
//!     Loads::AtImport,
//!     "import statement",
//!     None,
//! );
//! let kept = Snapshot::open(builder.freeze()?.into_bytes())?;
//! let graph: Graph<'_, Head> = Graph::of(&kept);
//! let rule = Rule {
//!     id: "billing/ledger-stays-pure".to_owned(),
//!     form: Form::Forbid {
//!         subject: Subject {
//!             set: Selector::read("//billing/ledger.py", "")?,
//!             grain: Grain::Files,
//!         },
//!         to: Selector::read("//billing/client.py", "")?,
//!         forbids: Forbids::Reaching,
//!         avoiding: None,
//!         granted: Vec::new(),
//!     },
//!     followed: Followed::up_to(Point::Mentioned),
//!     universe: Universe::Sources,
//! };
//!
//! let judgment = judge(&graph, &rule)?;
//!
//! assert_eq!(judgment.verdict, Verdict::Broken);
//! assert_eq!(judgment.breaches[0].identity.fingerprint(), ["billing/ledger.py", "billing/client.py"]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod breach;
mod change;
mod compare;
mod declaration;
mod declared;
mod defaults;
mod draft;
mod finding;
mod judge;
mod rows;
mod rule;
mod sign;
mod undecided;
mod verdict;

pub use breach::{Breach, Forbidden, Identity, Member, Proof, Route};
pub use change::{Accept, Aside, Built, Changes, Handle, Split, Standing};
pub use compare::{Compared, State, Stated, compare};
pub use declaration::{Declaration, Mode, Place};
pub use declared::{Declared, Unmatched, declared, unimportable};
pub use defaults::{
    A_STUB_LEFT, AT_AN_IGNORED_PATH, NO_CYCLE_AT_IMPORT, NO_MISSING_IMPORT, defaults,
};
pub use draft::{Drafted, Needed, draft, holders};
pub use finding::{Finding, Span, finding, findings};
pub use judge::{
    Imports, OnUnits, Stepping, judge, judge_all, judge_all_without, on_units, steps,
    universe_files, universe_set,
};
pub use rule::{Forbids, Form, Grain, Grant, Misplaced, Named, Rule, Subject, Universe};
pub use sign::{Holds, holds};
pub use undecided::{Undecided, undecided};
pub use verdict::{Judgment, Verdict};
