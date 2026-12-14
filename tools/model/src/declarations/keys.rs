// SPDX-License-Identifier: MIT OR Apache-2.0
//! The keys of each table of a configuration, as one list: the table, the key, whether the table must hold it, and what it holds (section 3 of `docs/spec/documents.md`).

/// What a key holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holds {
    /// The version of the format, a whole number: 0.
    Version,
    /// A boolean.
    Flag,
    /// A text that says something.
    Words,
    /// A rule's id.
    Id,
    /// One text of these.
    OneOf(&'static [&'static str]),
    /// A list of texts of these, which may be empty where the flag says so.
    EachOf(&'static [&'static str], bool),
    /// A selector's text, or a list of them, one at least.
    Set,
    /// A set that names a universe.
    Universe,
    /// A list of tables.
    Tables,
    /// A text, or a list of texts, one at least, none of them empty: a
    /// match, a level's `open`, and what a unit reads, publishes or needs
    /// no layer for.
    Paths,
    /// A table whose keys are those of the table of this name.
    Table(&'static str),
    /// A list of levels, one at least: each a text, a list of texts, or a
    /// table of `open`.
    Levels,
    /// A boolean, or a table whose keys are those of `units.exhaustive`.
    Exhaustive,
    /// A text, or a list, one item at least, of texts and of tables whose
    /// keys are those of `units.publishes`: what a unit publishes.
    Published,
    /// A table that another page reads: the policy of `docs/spec/impact.md`.
    Elsewhere,
}

/// A key: its table, its name, whether the table must hold it, and what it
/// holds.
pub(super) type Key = (&'static str, &'static str, bool, Holds);

/// The name of the configuration's top, as a table.
pub(super) const TOP: &str = "";

/// The two words of a mode.
const MODES: &[&str] = &["report", "hold"];

/// The names of the points.
const POINTS: &[&str] = &["at-import", "loaded", "mentioned"];

/// The labels of the mechanisms that this version's reading gives an edge.
pub(super) const MECHANISMS: &[&str] = &[
    "import statement",
    "parent package",
    "conftest",
    "string",
    "declared",
    "basedir",
    "discovery",
    "child program",
];

/// The kinds of a unit's structural rules that its `why` and `fix` name.
const WORDS: [&str; 5] = ["reads", "publishes", "layers", "levels", "exhaustive"];

/// The ids of the default rules.
pub(super) const DEFAULTS: &[&str] = &["ordy/no-cycle-at-import", "ordy/no-missing-import"];

/// Every key of every table.
pub(super) const KEYS: [Key; 64] = [
    (TOP, "format_version", false, Holds::Version),
    (TOP, "decline", false, Holds::EachOf(DEFAULTS, true)),
    (TOP, "forbid", false, Holds::Tables),
    (TOP, "acyclic", false, Holds::Tables),
    (TOP, "units", false, Holds::Tables),
    (TOP, "impact", false, Holds::Elsewhere),
    ("forbid", "id", true, Holds::Id),
    ("forbid", "from", true, Holds::Set),
    ("forbid", "to", true, Holds::Set),
    ("forbid", "avoiding", false, Holds::Set),
    ("forbid", "direct", false, Holds::Flag),
    ("forbid", "when", false, Holds::OneOf(POINTS)),
    (
        "forbid",
        "mechanisms",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    ("forbid", "tests", false, Holds::Flag),
    ("forbid", "universe", false, Holds::Universe),
    ("forbid", "mode", false, Holds::OneOf(MODES)),
    ("forbid", "possible", false, Holds::OneOf(MODES)),
    ("forbid", "why", false, Holds::Words),
    ("forbid", "fix", false, Holds::Words),
    ("acyclic", "id", true, Holds::Id),
    ("acyclic", "members", true, Holds::Set),
    ("acyclic", "avoiding", false, Holds::Set),
    ("acyclic", "when", false, Holds::OneOf(POINTS)),
    (
        "acyclic",
        "mechanisms",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    ("acyclic", "tests", false, Holds::Flag),
    ("acyclic", "universe", false, Holds::Universe),
    ("acyclic", "mode", false, Holds::OneOf(MODES)),
    ("acyclic", "possible", false, Holds::OneOf(MODES)),
    ("acyclic", "why", false, Holds::Words),
    ("acyclic", "fix", false, Holds::Words),
    ("units", "match", true, Holds::Paths),
    ("units", "name", false, Holds::Words),
    ("units", "layers", false, Holds::Levels),
    ("units", "levels", false, Holds::Levels),
    ("units", "when", false, Holds::Table("units.when")),
    (
        "units",
        "mechanisms",
        false,
        Holds::Table("units.mechanisms"),
    ),
    ("units", "reads", false, Holds::Paths),
    ("units", "publishes", false, Holds::Published),
    ("units", "open", false, Holds::Flag),
    ("units", "exhaustive", false, Holds::Exhaustive),
    ("units", "mode", false, Holds::OneOf(MODES)),
    ("units", "possible", false, Holds::OneOf(MODES)),
    ("units", "why", false, Holds::Table("units.why")),
    ("units", "fix", false, Holds::Table("units.fix")),
    ("units.when", "layers", false, Holds::OneOf(POINTS)),
    ("units.when", "levels", false, Holds::OneOf(POINTS)),
    (
        "units.mechanisms",
        "layers",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    (
        "units.mechanisms",
        "levels",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    (
        "units.mechanisms",
        "reads",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    (
        "units.mechanisms",
        "publishes",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    ("units.why", WORDS[0], false, Holds::Words),
    ("units.why", WORDS[1], false, Holds::Words),
    ("units.why", WORDS[2], false, Holds::Words),
    ("units.why", WORDS[3], false, Holds::Words),
    ("units.why", WORDS[4], false, Holds::Words),
    ("units.fix", WORDS[0], false, Holds::Words),
    ("units.fix", WORDS[1], false, Holds::Words),
    ("units.fix", WORDS[2], false, Holds::Words),
    ("units.fix", WORDS[3], false, Holds::Words),
    ("units.fix", WORDS[4], false, Holds::Words),
    ("units.exhaustive", "except", true, Holds::Paths),
    ("units.level", "open", true, Holds::Paths),
    ("units.publishes", "path", true, Holds::Words),
    ("units.publishes", "to", true, Holds::Paths),
];
