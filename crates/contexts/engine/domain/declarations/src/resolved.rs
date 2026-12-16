// SPDX-License-Identifier: MIT OR Apache-2.0
//! What declarations make on a head's files: its units, their rules, those judged on no graph, the findings of the declarations, the grants, and the local files placed (sections 13 to 15 of `docs/spec/rules.md`).

use graph::Selector;
use rules::{Declaration, Place};

use crate::aside::Placed;
use crate::findings::Found;
use crate::local::Within;
use crate::templates::Instances;

/// A unit that declarations make on a head: its name, its path, and its
/// files, by their places among the head's paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    /// Its name.
    pub name: String,
    /// The path of its folder or module, from the codebase's top.
    pub path: String,
    /// Its files, by their places among the paths given, in their order.
    pub files: Vec<usize>,
}

/// An entry of a `[[units]]` that grants, as written: of its `reads`, of
/// its `publishes`, or a path that its `publishes` gives a `to`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grants {
    /// A text of `reads`.
    Reads(String),
    /// A text of `publishes`.
    Publishes(String),
    /// The path of an entry of `publishes` with a `to`.
    PublishesTo(String),
}

/// A grant that a `[[units]]` makes for one of its units: an entry, the
/// closure rule that it takes pairs out of, and those pairs, each a source
/// file of `from` that may name a source file of `to` (13.4, 13.5 and
/// 13.12 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Granted {
    /// Where the `[[units]]` is declared, or, of a template's entry, the
    /// template.
    pub place: Place,
    /// Of a template's entry, the code of a finding about it: the matches
    /// of the `[[units]]` that apply the template, since no one rule is
    /// its subject (14.7 of `docs/spec/rules.md`).
    pub template: Option<String>,
    /// The entry's text in its canonical form, read from the match, as a
    /// finding echoes it.
    pub echoed: String,
    /// The entry.
    pub entry: Grants,
    /// The entry's place among the entries of its key, from 0, so that two
    /// entries that write the same text are two grants.
    pub slot: usize,
    /// The line of the entry, where a finding about it stands.
    pub line: u32,
    /// The texts of the entry's `to`, each in its canonical form read from
    /// the match, joined by `, `; none for an entry with no `to`.
    pub to_echoed: Option<String>,
    /// The unit, by its name.
    pub unit: String,
    /// The id of the rule that the entry takes pairs out of.
    pub rule: String,
    /// The files that may name.
    pub from: Selector,
    /// The files that they may name.
    pub to: Selector,
}

impl Grants {
    /// Returns the entry's text, as written.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Reads(text) | Self::Publishes(text) | Self::PublishesTo(text) => text,
        }
    }
}

/// A rule of a unit judged on no graph: the rule, the unit's name, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The rule.
    pub declaration: Declaration,
    /// The name of the unit whose rule it is.
    pub unit: String,
    /// Why it is judged on no graph.
    pub why: String,
}

/// What declarations make on a head.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolved {
    /// The units, in the order of their names: none of a name that two
    /// hold.
    pub units: Vec<Unit>,
    /// The rules of the units, structural and given by their templates, in
    /// the order of their ids.
    pub rules: Vec<Declaration>,
    /// The rules of the units judged on no graph, with why: those of a unit
    /// whose name, or a layer's, another unit has; in the order of their
    /// ids and units.
    pub refused: Vec<Refused>,
    /// The findings of the declarations, in the order of their places.
    pub found: Vec<Found>,
    /// The grants of the units whose rules are judged, by their places,
    /// entries and units.
    pub grants: Vec<Granted>,
    /// Each rule that a template gives, with the ids of the rules that it
    /// gives units, judged or not, in the order of their places.
    pub given: Vec<Instances>,
    /// The rules that local files declare, each made for its unit, in the
    /// order of their ids: declared rules of their own, judged as those of
    /// the root are, but those of a unit whose name another has, which are
    /// among `refused`.
    pub declared: Vec<Declaration>,
    /// Each rule that speaks for one unit, a local file's or a template's
    /// instance, judged or not, with its unit, in the order of their ids
    /// (15.5 of `docs/spec/rules.md`).
    pub within: Vec<Within>,
    /// Each local file, in the order of their paths, with the unit whose
    /// folder holds it and what it declares there.
    pub locals: Vec<Attached>,
    /// Each exception and accept of the root and of the local files,
    /// placed, in the order of their places (section 16 of
    /// `docs/spec/rules.md`).
    pub asides: Vec<Placed>,
}

/// A local file as a head places it: its path, the units whose folder it
/// stands in, the ids of the rules that it declares there,
/// and how many grants it states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attached {
    /// The file's path from the top.
    pub file: String,
    /// The units whose folder holds it, by their names, in their order:
    /// none where its folder is no unit's, two where two stand there.
    pub units: Vec<String>,
    /// The ids of its rules, in their order.
    pub rules: Vec<String>,
    /// How many grants it states.
    pub grants: usize,
}
