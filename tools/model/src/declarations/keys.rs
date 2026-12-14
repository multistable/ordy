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

/// The ids of the default rules.
pub(super) const DEFAULTS: &[&str] = &["ordy/no-cycle-at-import", "ordy/no-missing-import"];

/// Every key of every table.
pub(super) const KEYS: [Key; 29] = [
    (TOP, "format_version", false, Holds::Version),
    (TOP, "decline", false, Holds::EachOf(DEFAULTS, true)),
    (TOP, "forbid", false, Holds::Tables),
    (TOP, "acyclic", false, Holds::Tables),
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
];
