// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reference model: the plainest reading of the specification, which every fast path is tested against.
//!
//! [`graph`] reads `docs/spec/graph.md`: files and the kind of each,
//! certain and possible edges, each edge's hop word and mechanism, the
//! edges that a rule or a question follows, what a file names,
//! routes, reach, dependents, chains and the unit graph.
//! [`selector`] reads `docs/spec/selector.md`: what a [`Selector`] names,
//! under a [`Reading`] and with `self` bound, and the text that it is
//! written as. [`rules`] reads
//! `docs/spec/rules.md`: the three forms, their breaches and proofs, the
//! sign of each rule, the three verdicts, the files that a rule judges, the
//! unit graph, the comparison of a base and a head, and what of a rule's
//! declaration matches nothing. [`declarations`] reads
//! `docs/spec/documents.md`: a configuration's document, its faults, and
//! the rules that it declares. [`draft`] reads `docs/spec/init.md`: the
//! document that a draft of a codebase that declares nothing is, and the
//! verdicts of the rules that a document's units make. [`written`] reads
//! a codebase as written, its files, its roots and each file's imports,
//! into those edges, as `docs/spec/graph.md` states what an import
//! statement names. [`laws`] holds each law of those pages
//! as a property of any [`Implementation`], and the harness that runs a
//! property over a range of seeds. [`witness`] reads the chain that proves
//! an answer, of `docs/spec/graph.md`, and what a question of
//! `docs/spec/questions.md` reaches with how surely. [`recorded`] reads what Python itself
//! loaded for the import statements of small trees, recorded as text,
//! holds a reading under given roots to it, and, where no root is given,
//! measures a reading against the fold of those answers over the orders
//! of a run's path that are allowed. [`impact`] reads `docs/spec/impact.md`:
//! the starts of a change, and the tests that it owes by a whole walk of
//! each of its two graphs.
//!
//! The model depends on nothing of the workspace, and outside it on
//! Unicode's tables of identifiers alone, and every answer is a set or a sorted
//! list, so that no answer depends on the order in which anything was
//! given. A crate depends on it in its tests alone.

pub mod declarations;
pub mod draft;
pub mod graph;
pub mod impact;
pub mod laws;
pub mod recorded;
pub mod rules;
pub mod selector;
pub mod witness;
pub mod written;

pub use graph::{
    Certainty, EVERY, Edge, Edges, External, File, Files, Followed, Graph, Kind, Loads, Malformed,
    Means, Mechanism, Point, Unit,
};
pub use laws::{Implementation, Model};
pub use rules::{
    Breach, Compared, Declared, Forbids, Form, Grain, Holds, Identity, Judgment, Member, OnUnits,
    Plain, Proof, Route, Rule, Side, State, Stated, Step, Subject, Universe, Unmatched, Verdict,
};
pub use selector::{Binding, Node, Nodes, Own, Reading, Selector, Set, Unbound};
pub use witness::{Hop, Reached, Way, Witness};
pub use written::{Bound, Codebase, Import, Imported, Origin};
