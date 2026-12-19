// SPDX-License-Identifier: MIT OR Apache-2.0
//! The list of every stage that `verify` runs, in the order of their
//! notes: the one place from which a stage is reached.

use crate::stage::Stage;
use crate::stages::graph::Graph;
use crate::stages::{
    clippy, dependencies, doc, doctest, format, guides, nextest, python, reuse, source,
};

/// Returns every stage of `verify`, in the order their notes are shown:
///
/// - the format, the compiler's, Clippy's and cargo's own lints, and the
///   documentation;
/// - the licences;
/// - the known findings with the trailers of [`crate::known`];
/// - the map, and the dependencies' policy;
/// - the upstream ledger;
/// - each crate's inheritance of the workspace's lints, the sizes and the
///   tracked files, of [`crate::rules`];
/// - the hubs, of [`guides`];
/// - the rule files of the semantic tier and their cases, as far as no model
///   is asked ([`crate::semantic::rules::whole`]);
/// - the changelog's data, of [`crate::changelog`];
/// - each committed schema that the change alters, against the base's, of
///   the stage `schemas` in `src/gen/stage.rs`, then the golden outputs
///   against the newest release's schemas, of the stage `released` in
///   `src/gen/released.rs`;
/// - the lints that read the source's syntax, of [`source`];
/// - the workflows' own lint, of [`crate::ci::zizmor`];
/// - the tests, and the doc tests, which read the workspace from `graph`;
/// - the stages of the Python member, its own lints before its tests.
///
/// No stage compiles the crates that depend on a changed one: they are CI's,
/// so that `verify` after a one-line edit stays within seconds.
#[must_use]
pub fn standard(graph: &Graph) -> Vec<Box<dyn Stage>> {
    vec![
        Box::new(format::Format),
        Box::new(clippy::Clippy),
        Box::new(doc::Doc),
        Box::new(reuse::Reuse),
        Box::new(crate::known::Known::new(&crate::known::list::PRODUCERS)),
        Box::new(crate::map::Map),
        Box::new(dependencies::deny::Deny),
        Box::new(crate::upstream::Upstream),
        Box::new(crate::rules::inherit::Inheritance),
        crate::known::listed::listed(
            Box::new(crate::rules::size::Sizes),
            &crate::known::list::PRODUCERS,
        ),
        Box::new(crate::rules::tracked::Tracked::default()),
        Box::new(guides::Guides),
        Box::new(crate::semantic::rules::whole::SemanticFiles),
        Box::new(crate::changelog::stage::Changelog),
        Box::new(crate::r#gen::stage::Schemas::default()),
        Box::new(crate::r#gen::released::Released::default()),
        Box::new(source::Source),
        Box::new(crate::ci::zizmor::Zizmor),
        Box::new(nextest::Nextest),
        Box::new(doctest::Doctest::new(graph)),
        Box::new(python::format::Format::default()),
        Box::new(python::lint::Lint::default()),
        Box::new(python::types::Types::default()),
        Box::new(python::boundaries::Boundaries::default()),
        Box::new(python::pytest::Pytest::default()),
    ]
}
