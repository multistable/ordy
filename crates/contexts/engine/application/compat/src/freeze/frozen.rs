// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a freezing gives: the flat file's text, each contract that it writes with the native rules that it was written from, and what of the declarations it writes otherwise than they say, or not at all, each with why; and the contract as the freezing drafts it before it writes it.

use std::collections::BTreeSet;

use graph::Point;
use rules::Place;

use crate::ini::Text;

/// What a configuration's declarations freeze to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frozen {
    /// The flat file's text, in import-linter's INI form.
    pub text: String,
    /// Each contract that it writes, in the order of the file.
    pub contracts: Vec<Flat>,
    /// What of the declarations it writes otherwise than they say, or not
    /// at all, in the order of their places.
    pub listed: Vec<Listed>,
    /// The path of each file that import-linter reads of the file's root
    /// packages, on whose imports the text rests.
    pub read: BTreeSet<String>,
}

/// A contract that the flat file writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flat {
    /// Its id, the last part of its section's name.
    pub id: String,
    /// Its type, as import-linter names it.
    pub kind: String,
    /// The ids of the native rules that it was written from, as a check
    /// names them, in their order.
    pub rules: Vec<String>,
    /// The paths and globs of the `[[units]]` whose layers or levels it was
    /// written from, as their matches name them.
    pub units: Vec<String>,
}

/// Something of the declarations that the flat file writes otherwise than
/// it is declared, or not at all.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Listed {
    /// Where it stands.
    pub place: Place,
    /// How the flat file writes it.
    pub listing: Listing,
    /// The id of its rule as a check names it; of what is no rule, as a
    /// `[[units]]` or a template, what the file names it by.
    pub id: String,
    /// Why, in full sentences.
    pub why: String,
}

/// How the flat file writes what is listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Listing {
    /// Not at all: it has no flat form.
    LeftOut,
    /// So that the file refuses more than the declarations do.
    Widened,
    /// So that the file refuses less than the declarations do.
    Narrowed,
}

impl Listing {
    /// Returns its word, as a result names it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::LeftOut => "left_out",
            Self::Widened => "widened",
            Self::Narrowed => "narrowed",
        }
    }
}

/// A contract's type, as import-linter names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    /// `forbidden`.
    Forbidden,
    /// `protected`.
    Protected,
    /// `layers`.
    Layers,
    /// `independence`.
    Independence,
    /// `acyclic_siblings`.
    Siblings,
}

impl Kind {
    /// Returns its name, as import-linter names it.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Forbidden => "forbidden",
            Self::Protected => "protected",
            Self::Layers => "layers",
            Self::Independence => "independence",
            Self::Siblings => "acyclic_siblings",
        }
    }
}

/// A contract as the freezing drafts it, before it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Contract {
    /// Its id, before it is made unique among the file's.
    pub(super) id: String,
    /// Its type.
    pub(super) kind: Kind,
    /// Its options, in the order written, each a text or a list.
    pub(super) options: Vec<(&'static str, Text)>,
    /// Its ignored imports, each with the comment lines above it.
    pub(super) ignores: Vec<(Vec<String>, String)>,
    /// Why it holds, the comment above its section, and what to do with a
    /// breach, its `broken_contract_guidance`.
    pub(super) words: (Option<String>, Option<String>),
    /// The ids of the native rules that it is written from.
    pub(super) rules: Vec<String>,
    /// The paths and globs of the `[[units]]` that it is written from.
    pub(super) units: Vec<String>,
    /// Where its first rule is declared, which orders the file.
    pub(super) place: Place,
    /// The point that its rules follow up to; none where it judges no
    /// import, as a contract that only says what its containers hold, which
    /// the file writes whatever point it follows.
    pub(super) point: Option<Point>,
    /// The root packages that it asks.
    pub(super) roots: BTreeSet<String>,
    /// Whether its rules judge the codebase's source files, as a unit's
    /// do and a forbid's that names no universe, and not a universe that
    /// they name.
    pub(super) sources: bool,
    /// The external packages that it names.
    pub(super) external: BTreeSet<String>,
}

/// Returns `items` as a list's value.
pub(super) fn lines(items: impl IntoIterator<Item = String>) -> Text {
    Text::Lines(items.into_iter().map(|item| (Vec::new(), item)).collect())
}
