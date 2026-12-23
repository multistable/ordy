// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each key of each table of a configuration, as a row: its name, whether its table must hold it, what it holds, and its meaning, in the words of the page's own row (sections 3, 8 and 9 of `docs/spec/documents.md`).

use graph::{MECHANISMS, Place};

use super::Keyed;
use super::inner;
use crate::read::DECLINED;
use crate::values::MODES;

/// The row of one key: its name, whether its table must hold it, what it
/// holds, and its meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyRow<H: 'static = Holds> {
    /// The key.
    pub name: &'static str,
    /// Whether the table must hold it.
    pub required: bool,
    /// What it holds.
    pub holds: H,
    /// Its meaning, as the page states it, with no link.
    pub says: &'static str,
}

/// What a key of a configuration holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// The version of the format, one that this version reads.
    Version,
    /// A boolean.
    Flag,
    /// A text, which is not empty.
    Words,
    /// A rule's id.
    Id,
    /// One text of these.
    OneOf(&'static [&'static str]),
    /// A list of texts of these, which may be empty.
    EachOf(&'static [&'static str]),
    /// A list of texts of these, one at least.
    SomeOf(&'static [&'static str]),
    /// A text, or a list of texts, one at least, none of them empty: a set,
    /// or paths.
    Texts,
    /// A list of texts, one at least: folders, each by its path from the
    /// codebase's top.
    Folders,
    /// A whole number, 0 or more: a limit of exceptions.
    Limit,
    /// A table of this kind.
    Table(Keyed),
    /// A list of tables of this kind, which may be empty.
    Tables(Keyed),
    /// A table of tables of this kind, each under its name, one part as an
    /// id is.
    Named(Keyed),
    /// A list of levels, one at least: each a text, a list of texts, or a
    /// table of this kind.
    Levels(Keyed),
    /// A text, or a list, one item at least, of texts and of tables of this
    /// kind.
    Published(Keyed),
    /// A boolean, or a table of this kind.
    FlagOr(Keyed),
    /// A table that another page reads: the policy of `docs/spec/impact.md`.
    Policy,
    /// Nothing: the key is known, and refused whatever it holds, with what
    /// to write in its place.
    Refused,
}

/// Returns the row of `name`, a key that its table may leave out.
pub(super) const fn may(name: &'static str, holds: Holds, says: &'static str) -> KeyRow {
    KeyRow {
        name,
        required: false,
        holds,
        says,
    }
}

/// Returns the row of `name`, a key that its table must hold.
pub(super) const fn must(name: &'static str, holds: Holds, says: &'static str) -> KeyRow {
    KeyRow {
        name,
        required: true,
        holds,
        says,
    }
}

/// The points that a rule may follow its edges up to.
pub(super) const POINTS: Holds = Holds::OneOf(Place::Point.known());

/// The labels of the mechanisms that a rule may follow.
pub(super) const LABELS: Holds = Holds::SomeOf(&MECHANISMS);

/// The version of the file's format, of the root's top and a local file's.
const VERSION: &[KeyRow] = &[may(
    "format_version",
    Holds::Version,
    "a whole number: the version of this format, `1`; `0`, the version before it, is read as `1` is",
)];

/// The other keys of the configuration's top.
const TOP: &[KeyRow] = &[
    may(
        "decline",
        Holds::EachOf(DECLINED),
        "an array of the ids of default rules that the check does not judge (12.8 of `rules.md`)",
    ),
    may(
        "forbid",
        Holds::Tables(Keyed::Forbid),
        "an array of tables, one for each forbid",
    ),
    may(
        "acyclic",
        Holds::Tables(Keyed::Acyclic),
        "an array of tables, one for each acyclic rule",
    ),
    may(
        "units",
        Holds::Tables(Keyed::Units),
        "an array of tables, one for each match of units (section 13 of `rules.md`)",
    ),
    may(
        "templates",
        Holds::Named(Keyed::Template),
        "a table of templates, each a table under its name, one part of lower-case letters, digits and `-` (section 14 of `rules.md`)",
    ),
    may(
        "impact",
        Holds::Policy,
        "a table: the repository's policy of selection, whose keys are those of 7.3 of `impact.md`",
    ),
    may(
        "exceptions",
        Holds::Tables(Keyed::Exception),
        "an array of tables, one for each exception (section 9)",
    ),
    may(
        "accept",
        Holds::Tables(Keyed::Accept),
        "an array of tables, one for each accept (section 9)",
    ),
    may(
        "roots",
        Holds::Folders,
        "an array of folders, one at least, each by its path from the top as the profile writes it, `.` for the top: the codebase's roots, in the order of Python's path, in place of those that its projects state or that are inferred (1.16 of `graph.md`)",
    ),
];

/// The other keys of a local file's top.
const LOCAL: &[KeyRow] = &[
    may(
        "reads",
        Holds::Texts,
        "as a `[[units]]`'s: a set, or an array of them, read from the file's folder: more of what its unit may name outside it",
    ),
    may(
        "publishes",
        Holds::Published(Keyed::Publishes),
        "as a `[[units]]`'s: sets and tables of `path` and `to`, read from the file's folder: more of what of its unit outsiders may name",
    ),
    may(
        "forbid",
        Holds::Tables(Keyed::Forbid),
        "an array of tables, each with the keys of a `[[forbid]]` (section 3), its sets and its `universe` read from the file's folder: a rule of its unit",
    ),
    may(
        "acyclic",
        Holds::Tables(Keyed::Acyclic),
        "an array of tables, each with the keys of an `[[acyclic]]`, as `forbid`",
    ),
    may(
        "exceptions",
        Holds::Tables(Keyed::Exception),
        "an array of tables, each with the keys of section 9, its ends read from the file's folder",
    ),
    may(
        "accept",
        Holds::Tables(Keyed::Accept),
        "an array of tables, each with the keys of section 9, as `exceptions`",
    ),
];

/// The id of a rule.
const ID: &[KeyRow] = &[must("id", Holds::Id, "the rule's id (3.2)")];

/// The two sets of a forbid.
const SETS: &[KeyRow] = &[
    must("from", Holds::Texts, "a set (section 4): its members"),
    must(
        "to",
        Holds::Texts,
        "a set: the second set, which no member may load, or name",
    ),
];

/// The members of an acyclic rule.
const MEMBERS: &[KeyRow] = &[must("members", Holds::Texts, "a set: its members")];

/// What a rule avoids.
const AVOIDING: &[KeyRow] = &[may(
    "avoiding",
    Holds::Texts,
    "a set: the set to avoid (1.32 of `rules.md`)",
)];

/// What a forbid alone says of its members.
const DIRECT: &[KeyRow] = &[may(
    "direct",
    Holds::Flag,
    "`true` or `false`: whether the rule judges what its members name, and not what they load (1.13 of `rules.md`)",
)];

/// What a rule of either form follows, judges, refuses and says.
const RULE: &[KeyRow] = &[
    may(
        "when",
        POINTS,
        "`at-import`, `loaded` or `mentioned`: the point up to which the rule follows the edges (1.9 of `rules.md`)",
    ),
    may(
        "mechanisms",
        LABELS,
        "an array of the labels of the mechanisms that the rule follows (2.7 of `graph.md`): `import statement`, `parent package`, `conftest`, `string`, `declared`, `basedir`, `discovery` and `child program`",
    ),
    may(
        "tests",
        Holds::Flag,
        "`true` or `false`: whether the rule judges the test files too (1.11 of `rules.md`)",
    ),
    may(
        "universe",
        Holds::Texts,
        "a set: the universe that the rule names (1.18 of `rules.md`)",
    ),
    may(
        "mode",
        Holds::OneOf(MODES),
        "`hold` or `report`: whether a new breach that is certain refuses the change (12.6 of `rules.md`)",
    ),
    may(
        "possible",
        Holds::OneOf(MODES),
        "`report` or `hold`: whether a new breach that is possible refuses it too",
    ),
    may("why", Holds::Words, "a text: why the rule holds"),
    may("fix", Holds::Words, "a text: what to do with a breach"),
];

/// The limit of a template's rule.
const LIMIT: &[KeyRow] = &[may(
    "exceptions",
    Holds::Limit,
    "a whole number, 0 or more: the most exceptions that each unit's rule may have (14.3 of `rules.md`)",
)];

/// Which units a `[[units]]` declares, and their template.
const UNIT: &[KeyRow] = &[
    must(
        "match",
        Holds::Texts,
        "a path or a glob from the top, or an array of them: the folders and modules that are its units (13.1, 13.2 of `rules.md`)",
    ),
    may(
        "name",
        Holds::Words,
        "a text whose `*` take, in order, the parts that the match's `*` stand for: each unit's name",
    ),
    may(
        "template",
        Holds::Words,
        "a text: the name of the template that the units are given (14.1 of `rules.md`)",
    ),
];

/// The layers of a unit.
const LAYERS: &[KeyRow] = &[may(
    "layers",
    Holds::Levels(Keyed::Layers),
    "an array, top first, of the unit's layers: each a path inside the unit; an array of such paths, peers that may not load each other; or a table whose `open` holds such paths, peers that may (13.3, 13.6 of `rules.md`)",
)];

/// The levels of a match.
const LEVELS: &[KeyRow] = &[may(
    "levels",
    Holds::Levels(Keyed::Levels),
    "an array, top first, of the match's units by their names, written as `layers` writes paths (13.7 of `rules.md`)",
)];

/// What a `[[units]]`'s rules count and follow.
const FOLLOWED: &[KeyRow] = &[
    may(
        "when",
        Holds::Table(Keyed::When),
        "a table of `layers` and `levels`, each a point: what the rules of each count (13.8 of `rules.md`)",
    ),
    may(
        "mechanisms",
        Holds::Table(Keyed::Mechanisms),
        "a table of `layers`, `levels`, `reads` and `publishes`, each an array of the labels that a forbid's `mechanisms` takes: the mechanisms that the rules of each follow (13.8 of `rules.md`)",
    ),
];

/// What a template's rules count and follow: as a `[[units]]`'s, with no levels.
const TEMPLATE_FOLLOWED: &[KeyRow] = &[
    may(
        "when",
        Holds::Table(Keyed::When),
        "a table of `layers`, a point: what the rules of the layers count (13.8 of `rules.md`)",
    ),
    may(
        "mechanisms",
        Holds::Table(Keyed::Mechanisms),
        "a table of `layers`, `reads` and `publishes`, each an array of the labels that a forbid's `mechanisms` takes: the mechanisms that the rules of each follow (13.8 of `rules.md`)",
    ),
];

/// What a unit grants, and what its rules do with a breach.
const STRUCTURE: &[KeyRow] = &[
    may(
        "reads",
        Holds::Texts,
        "a set, or an array of them, each read from the unit's folder: what the unit may name outside it (13.4 of `rules.md`)",
    ),
    may(
        "publishes",
        Holds::Published(Keyed::Publishes),
        "a set, or an array of sets and of tables of `path` and `to`, each read from the unit's folder: what of the unit outsiders may name, and, of a table, what of it, `path`, the units or folders of `to` alone may name (13.5, 13.12 of `rules.md`)",
    ),
    may(
        "open",
        Holds::Flag,
        "`true` or `false`: whether the unit has no rule of what it reads and publishes",
    ),
    may(
        "exhaustive",
        Holds::FlagOr(Keyed::Exhaustive),
        "`true`, `false`, or a table whose `except` holds the children of the unit that need no layer, each spelled as a layer is, a module with no `.py` (13.9 of `rules.md`)",
    ),
    may(
        "mode",
        Holds::OneOf(MODES),
        "as a rule's: what the unit's rules do with a new breach",
    ),
    may(
        "possible",
        Holds::OneOf(MODES),
        "as a rule's: what the unit's rules do with a new breach",
    ),
];

/// What a `[[units]]`'s rules say.
const SAID: &[KeyRow] = &[
    may("why", Holds::Table(Keyed::Why), UNIT_WORDS),
    may("fix", Holds::Table(Keyed::Fix), UNIT_WORDS),
];

/// The meaning of a `[[units]]`'s `why` and of its `fix`.
const UNIT_WORDS: &str = "a table of `reads`, `publishes`, `layers`, `levels` and `exhaustive`, each a text: the words of the rules, and of the findings, of that kind";

/// What a template's rules say.
const TEMPLATE_SAID: &[KeyRow] = &[
    may("why", Holds::Table(Keyed::Why), TEMPLATE_WORDS),
    may("fix", Holds::Table(Keyed::Fix), TEMPLATE_WORDS),
];

/// The meaning of a template's `why` and of its `fix`.
const TEMPLATE_WORDS: &str = "a table of `reads`, `publishes`, `layers` and `exhaustive`, each a text: the words of the rules, and of the findings, of that kind";

/// What a template holds past a unit's keys.
const TEMPLATE: &[KeyRow] = &[
    may(
        "exceptions",
        Holds::Table(Keyed::Exceptions),
        "a table of `reads`, `publishes` and `layers`, each a whole number, 0 or more: the most exceptions that each unit's rule of that kind may have (14.3 of `rules.md`)",
    ),
    may(
        "forbid",
        Holds::Tables(Keyed::TemplateForbid),
        "an array of tables, each a forbid that the template gives each unit: the keys of a `[[forbid]]`, its sets read from the unit's folder, and `exceptions`, a whole number, 0 or more (14.4 of `rules.md`)",
    ),
    may(
        "acyclic",
        Holds::Tables(Keyed::TemplateAcyclic),
        "an array of tables, each an acyclic rule that the template gives each unit, as `forbid`",
    ),
];

/// Returns the rows of the keys that `keyed` holds, in the order of the
/// page, in the parts that two tables share.
pub(super) const fn rows(keyed: Keyed) -> &'static [&'static [KeyRow]] {
    match keyed {
        Keyed::Top => &[VERSION, TOP],
        Keyed::Local => &[VERSION, LOCAL],
        Keyed::Forbid => &[ID, SETS, AVOIDING, DIRECT, RULE],
        Keyed::Acyclic => &[ID, MEMBERS, AVOIDING, RULE],
        Keyed::TemplateForbid => &[ID, SETS, AVOIDING, DIRECT, RULE, LIMIT],
        Keyed::TemplateAcyclic => &[ID, MEMBERS, AVOIDING, RULE, LIMIT],
        Keyed::Units => &[UNIT, LAYERS, LEVELS, FOLLOWED, STRUCTURE, SAID],
        Keyed::Template => &[
            LAYERS,
            TEMPLATE_FOLLOWED,
            STRUCTURE,
            TEMPLATE_SAID,
            TEMPLATE,
        ],
        Keyed::When => &[inner::WHEN],
        Keyed::Mechanisms => &[inner::MECHANISMS],
        Keyed::Why | Keyed::Fix => &[inner::WORDS],
        Keyed::Exhaustive => &[inner::EXCEPT],
        Keyed::Layers => &[inner::PEERS],
        Keyed::Levels => &[inner::PEER_UNITS],
        Keyed::Publishes => &[inner::PUBLISHES],
        Keyed::Exceptions => &[inner::LIMITS],
        Keyed::Exception => &[inner::ENDS, inner::MARK, inner::WHY],
        Keyed::Accept => &[inner::ENDS, inner::WHY, inner::OWNER],
    }
}
