// SPDX-License-Identifier: MIT OR Apache-2.0
//! The keys of each table of a configuration, as one list: the table, the key, whether the table must hold it, and what it holds (section 3 of `docs/spec/documents.md`).

/// What a key holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holds {
    /// The version of the format, a whole number: 1, or 0, which is read as
    /// 1 is.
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
    /// A value that another reading reads: the policy of
    /// `docs/spec/impact.md`, and the roots of 1.16 of `docs/spec/graph.md`.
    Elsewhere,
    /// A key that is a fault whatever it holds: an exception's `mark`, as
    /// an exception is design by being one (16.2 of `docs/spec/rules.md`).
    Marked,
    /// A table of templates, each a table under its name.
    Templates,
    /// A whole number, 0 or more: a limit of exceptions.
    Limit,
    /// A selector's text, or a list of them, one at least, each read from
    /// the units of a template's matches, which the template's faults judge.
    Relative,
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
pub(super) const KEYS: [Key; 165] = [
    (TOP, "format_version", false, Holds::Version),
    (TOP, "decline", false, Holds::EachOf(DEFAULTS, true)),
    (TOP, "forbid", false, Holds::Tables),
    (TOP, "acyclic", false, Holds::Tables),
    (TOP, "units", false, Holds::Tables),
    (TOP, "templates", false, Holds::Templates),
    (TOP, "impact", false, Holds::Elsewhere),
    (TOP, "exceptions", false, Holds::Tables),
    (TOP, "accept", false, Holds::Tables),
    (TOP, "roots", false, Holds::Elsewhere),
    ("exceptions", "rule", true, Holds::Words),
    ("exceptions", "from", true, Holds::Relative),
    ("exceptions", "to", true, Holds::Relative),
    ("exceptions", "mark", false, Holds::Marked),
    ("exceptions", "why", true, Holds::Words),
    ("accept", "rule", true, Holds::Words),
    ("accept", "from", true, Holds::Relative),
    ("accept", "to", true, Holds::Relative),
    ("accept", "why", true, Holds::Words),
    ("accept", "owner", true, Holds::Words),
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
    ("units", "template", false, Holds::Words),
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
    ("template", "layers", false, Holds::Levels),
    ("template", "when", false, Holds::Table("template.when")),
    (
        "template",
        "mechanisms",
        false,
        Holds::Table("template.mechanisms"),
    ),
    ("template", "reads", false, Holds::Paths),
    ("template", "publishes", false, Holds::Published),
    ("template", "open", false, Holds::Flag),
    ("template", "exhaustive", false, Holds::Exhaustive),
    ("template", "mode", false, Holds::OneOf(MODES)),
    ("template", "possible", false, Holds::OneOf(MODES)),
    ("template", "why", false, Holds::Table("template.why")),
    ("template", "fix", false, Holds::Table("template.fix")),
    (
        "template",
        "exceptions",
        false,
        Holds::Table("template.exceptions"),
    ),
    ("template", "forbid", false, Holds::Tables),
    ("template", "acyclic", false, Holds::Tables),
    ("template.exceptions", "reads", false, Holds::Limit),
    ("template.exceptions", "publishes", false, Holds::Limit),
    ("template.exceptions", "layers", false, Holds::Limit),
    ("template.when", "layers", false, Holds::OneOf(POINTS)),
    (
        "template.mechanisms",
        "layers",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    (
        "template.mechanisms",
        "reads",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    (
        "template.mechanisms",
        "publishes",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    ("template.why", "reads", false, Holds::Words),
    ("template.why", "publishes", false, Holds::Words),
    ("template.why", "layers", false, Holds::Words),
    ("template.why", "exhaustive", false, Holds::Words),
    ("template.fix", "reads", false, Holds::Words),
    ("template.fix", "publishes", false, Holds::Words),
    ("template.fix", "layers", false, Holds::Words),
    ("template.fix", "exhaustive", false, Holds::Words),
    ("template.forbid", "id", true, Holds::Id),
    ("template.forbid", "from", true, Holds::Relative),
    ("template.forbid", "to", true, Holds::Relative),
    ("template.forbid", "avoiding", false, Holds::Relative),
    ("template.forbid", "direct", false, Holds::Flag),
    ("template.forbid", "when", false, Holds::OneOf(POINTS)),
    (
        "template.forbid",
        "mechanisms",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    ("template.forbid", "tests", false, Holds::Flag),
    ("template.forbid", "universe", false, Holds::Relative),
    ("template.forbid", "mode", false, Holds::OneOf(MODES)),
    ("template.forbid", "possible", false, Holds::OneOf(MODES)),
    ("template.forbid", "why", false, Holds::Words),
    ("template.forbid", "fix", false, Holds::Words),
    ("template.forbid", "exceptions", false, Holds::Limit),
    ("template.acyclic", "id", true, Holds::Id),
    ("template.acyclic", "members", true, Holds::Relative),
    ("template.acyclic", "avoiding", false, Holds::Relative),
    ("template.acyclic", "when", false, Holds::OneOf(POINTS)),
    (
        "template.acyclic",
        "mechanisms",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    ("template.acyclic", "tests", false, Holds::Flag),
    ("template.acyclic", "universe", false, Holds::Relative),
    ("template.acyclic", "mode", false, Holds::OneOf(MODES)),
    ("template.acyclic", "possible", false, Holds::OneOf(MODES)),
    ("template.acyclic", "why", false, Holds::Words),
    ("template.acyclic", "fix", false, Holds::Words),
    ("template.acyclic", "exceptions", false, Holds::Limit),
    (LOCAL, "format_version", false, Holds::Version),
    (LOCAL, "reads", false, Holds::Paths),
    (LOCAL, "publishes", false, Holds::Published),
    (LOCAL, "forbid", false, Holds::Tables),
    (LOCAL, "acyclic", false, Holds::Tables),
    (LOCAL, "exceptions", false, Holds::Tables),
    (LOCAL, "accept", false, Holds::Tables),
    ("local.forbid", "id", true, Holds::Id),
    ("local.forbid", "from", true, Holds::Relative),
    ("local.forbid", "to", true, Holds::Relative),
    ("local.forbid", "avoiding", false, Holds::Relative),
    ("local.forbid", "direct", false, Holds::Flag),
    ("local.forbid", "when", false, Holds::OneOf(POINTS)),
    (
        "local.forbid",
        "mechanisms",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    ("local.forbid", "tests", false, Holds::Flag),
    ("local.forbid", "universe", false, Holds::Relative),
    ("local.forbid", "mode", false, Holds::OneOf(MODES)),
    ("local.forbid", "possible", false, Holds::OneOf(MODES)),
    ("local.forbid", "why", false, Holds::Words),
    ("local.forbid", "fix", false, Holds::Words),
    ("local.acyclic", "id", true, Holds::Id),
    ("local.acyclic", "members", true, Holds::Relative),
    ("local.acyclic", "avoiding", false, Holds::Relative),
    ("local.acyclic", "when", false, Holds::OneOf(POINTS)),
    (
        "local.acyclic",
        "mechanisms",
        false,
        Holds::EachOf(MECHANISMS, false),
    ),
    ("local.acyclic", "tests", false, Holds::Flag),
    ("local.acyclic", "universe", false, Holds::Relative),
    ("local.acyclic", "mode", false, Holds::OneOf(MODES)),
    ("local.acyclic", "possible", false, Holds::OneOf(MODES)),
    ("local.acyclic", "why", false, Holds::Words),
    ("local.acyclic", "fix", false, Holds::Words),
];

/// The name of a local file's top, as a table: an `ordy.toml` in a folder
/// beneath the codebase's top (section 8 of the documents page).
pub(super) const LOCAL: &str = "local";

/// The keys of the configuration's top that stand in the root alone, which
/// a local file is refused for.
pub(super) const ROOT_ALONE: &[&str] = &["roots", "decline", "units", "templates", "impact"];
