// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers of a graph's questions, as Python reads them: each a tuple of the published words, which the package names as the fields of its own types; and a question refused, as the program's refusal.

use formats::Edge;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use run::{Chain, Counted, Members, Refused};

/// A hop, as Python reads it: the file that it leaves, its line, what it
/// imports, the certainty of its edge, its hop word and its mechanism.
type Hop = (
    String,
    Option<u64>,
    String,
    &'static str,
    &'static str,
    String,
);

/// A witness, as Python reads it: its certainty, its weakest hop word, its
/// first and last nodes and its hops.
type Witness = (&'static str, Option<&'static str>, String, String, Vec<Hop>);

/// What `why` answers, as Python reads it: the canonical forms of its two
/// sets, its point, the canonical form of the set avoided, and the witness,
/// `None` where there is none.
pub(crate) type Why = (String, String, String, Option<String>, Option<Witness>);

/// Returns `chain` as Python reads it.
pub(crate) fn why(chain: Chain) -> Why {
    let witness = chain.witness.as_ref().map(|witness| {
        let witness = formats::Witness::from(witness);
        let hops = witness.hops.into_iter().map(|hop| {
            (
                hop.file,
                hop.line,
                hop.imports,
                hop.edge.name(),
                hop.when.name(),
                hop.mechanism,
            )
        });
        (
            witness.certainty.name(),
            witness.weakest.map(formats::HopWord::name),
            witness.start,
            witness.end,
            hops.collect(),
        )
    });
    (chain.from, chain.to, chain.when, chain.avoiding, witness)
}

/// The members of one sort, as Python reads them: how many there are, how
/// many are certain, and every one, with its certainty.
type Sort = (usize, usize, Vec<(String, &'static str)>);

/// A set, as Python reads it: its canonical form, its point, its files and
/// its external packages.
pub(crate) type Set = (String, String, Sort, Sort);

/// Returns `members` as Python reads them.
pub(crate) fn set(members: Members) -> Set {
    let sort = |counted: Counted| {
        let listed = counted.listed.into_iter();
        let named = listed.map(|(name, sure)| (name, Edge::from(sure).name()));
        (counted.total, counted.certain, named.collect())
    };
    let files = sort(members.files);
    let packages = sort(members.packages);
    (members.selector, members.when, files, packages)
}

/// Returns the `ValueError` that says why a question is refused, for the
/// package to raise as its own refusal: its arguments are the reason, the
/// code, the message, the details, each a name and a text, the fix, and the
/// sets offered in place of one of whose names names nothing, the nearest
/// first.
pub(crate) fn refused(refused: Box<Refused>) -> PyErr {
    let refusal = &refused.refusal;
    // Every detail of a question's three reasons is a text.
    let details: Vec<(String, String)> = refusal
        .details()
        .iter()
        .map(|(name, value)| (name.clone(), value.as_str().unwrap_or_default().to_owned()))
        .collect();
    PyValueError::new_err((
        refusal.reason().to_owned(),
        refusal.code().name(),
        refusal.message().to_owned(),
        details,
        refusal.fix().to_owned(),
        refused.nearest,
    ))
}
