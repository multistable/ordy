// SPDX-License-Identifier: MIT OR Apache-2.0
//! The closed set of keys of each table of a configuration, each key's path, and the key of a table nearest to one that it does not hold (section 3 of `docs/spec/documents.md`).

use spelling::distance;

/// A table of a configuration, whose keys are a closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Keyed {
    /// The configuration's top.
    Top,
    /// One `[[forbid]]`.
    Forbid,
    /// One `[[acyclic]]`.
    Acyclic,
    /// One `[[units]]`.
    Units,
    /// The `when` of a `[[units]]`: the point of each of its structural
    /// rules.
    When,
    /// The `mechanisms` of a `[[units]]`: the mechanisms that each of its
    /// structural rules follows.
    Mechanisms,
    /// The `why` of a `[[units]]`: why each of its structural rules holds.
    Why,
    /// The `fix` of a `[[units]]`: what to do with a breach of each.
    Fix,
    /// The `exhaustive` of a `[[units]]`, where it is a table.
    Exhaustive,
    /// A level of the `layers` of a `[[units]]`, where it is a table.
    Layers,
    /// A level of the `levels` of a `[[units]]`, where it is a table.
    Levels,
    /// An entry of the `publishes` of a `[[units]]`, where it is a table:
    /// a path published to the units or folders of its `to` alone.
    Publishes,
    /// One `[templates.<name>]`.
    Template,
    /// The `exceptions` of a template: the limit of each of its structural
    /// rules.
    Exceptions,
    /// One `[[templates.<name>.forbid]]`.
    TemplateForbid,
    /// One `[[templates.<name>.acyclic]]`.
    TemplateAcyclic,
    /// The top of a local file: an `ordy.toml` in a folder beneath the
    /// codebase's top.
    Local,
    /// One `[[exceptions]]`: the imports that it masks of one rule.
    Exception,
    /// One `[[accept]]`: the breaches of one rule that it takes on.
    Accept,
}

/// The keys of the configuration's top that a local file may not hold,
/// since they stand in the root alone (section 8 of
/// `docs/spec/documents.md`).
pub(crate) const ROOT_ALONE: &[&str] = &["decline", "units", "templates", "impact"];

/// The keys of a unit's `why` and `fix`, one for each of its structural
/// rules and one for what is not exhaustive.
const WORDS: &[&str] = &["reads", "publishes", "layers", "levels", "exhaustive"];

/// The keys of a template, in the order of the page.
const TEMPLATE: &[&str] = &[
    "layers",
    "when",
    "mechanisms",
    "reads",
    "publishes",
    "open",
    "exhaustive",
    "mode",
    "possible",
    "why",
    "fix",
    "exceptions",
    "forbid",
    "acyclic",
];

/// The keys of a template's `[[forbid]]`: a forbid's, and its limit.
const TEMPLATE_FORBID: &[&str] = &[
    "id",
    "from",
    "to",
    "avoiding",
    "direct",
    "when",
    "mechanisms",
    "tests",
    "universe",
    "mode",
    "possible",
    "why",
    "fix",
    "exceptions",
];

/// The keys of a template's `[[acyclic]]`: an acyclic rule's, and its
/// limit.
const TEMPLATE_ACYCLIC: &[&str] = &[
    "id",
    "members",
    "avoiding",
    "when",
    "mechanisms",
    "tests",
    "universe",
    "mode",
    "possible",
    "why",
    "fix",
    "exceptions",
];

/// The keys of a `[[forbid]]`, in the order of the page.
const FORBID: &[&str] = &[
    "id",
    "from",
    "to",
    "avoiding",
    "direct",
    "when",
    "mechanisms",
    "tests",
    "universe",
    "mode",
    "possible",
    "why",
    "fix",
];

/// The keys of an `[[acyclic]]`, in the order of the page.
const ACYCLIC: &[&str] = &[
    "id",
    "members",
    "avoiding",
    "when",
    "mechanisms",
    "tests",
    "universe",
    "mode",
    "possible",
    "why",
    "fix",
];

impl Keyed {
    /// Returns the keys that the table holds, in the order of the page.
    #[must_use]
    pub const fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Top => &[
                "format_version",
                "decline",
                "forbid",
                "acyclic",
                "units",
                "templates",
                "impact",
                "exceptions",
                "accept",
            ],
            Self::Forbid => FORBID,
            Self::Acyclic => ACYCLIC,
            Self::TemplateForbid => TEMPLATE_FORBID,
            Self::TemplateAcyclic => TEMPLATE_ACYCLIC,
            Self::Units => &[
                "match",
                "name",
                "template",
                "layers",
                "levels",
                "when",
                "mechanisms",
                "reads",
                "publishes",
                "open",
                "exhaustive",
                "mode",
                "possible",
                "why",
                "fix",
            ],
            Self::When => &["layers", "levels"],
            Self::Mechanisms => &["layers", "levels", "reads", "publishes"],
            Self::Why | Self::Fix => WORDS,
            Self::Exhaustive => &["except"],
            Self::Layers | Self::Levels => &["open"],
            Self::Publishes => &["path", "to"],
            Self::Template => TEMPLATE,
            Self::Exceptions => &["reads", "publishes", "layers"],
            Self::Local => &[
                "format_version",
                "reads",
                "publishes",
                "forbid",
                "acyclic",
                "exceptions",
                "accept",
            ],
            Self::Exception => &["rule", "from", "to", "mark", "why"],
            Self::Accept => &["rule", "from", "to", "why", "owner"],
        }
    }

    /// Returns the keys that the table holds where it stands: in the
    /// template named `template`, a unit's `when`, `mechanisms`, `why` and
    /// `fix` hold no key of `levels`, since a template makes no rule of
    /// levels; elsewhere, its keys.
    pub(crate) const fn held(self, template: Option<&str>) -> &'static [&'static str] {
        if template.is_none() {
            return self.keys();
        }
        match self {
            Self::When => &["layers"],
            Self::Mechanisms => &["layers", "reads", "publishes"],
            Self::Why | Self::Fix => &["reads", "publishes", "layers", "exhaustive"],
            Self::Top
            | Self::Forbid
            | Self::Acyclic
            | Self::Units
            | Self::Exhaustive
            | Self::Layers
            | Self::Levels
            | Self::Publishes
            | Self::Template
            | Self::Exceptions
            | Self::TemplateForbid
            | Self::TemplateAcyclic
            | Self::Local
            | Self::Exception
            | Self::Accept => self.keys(),
        }
    }

    /// Returns the keys that the table must hold.
    pub(crate) const fn required(self) -> &'static [&'static str] {
        match self {
            Self::Top
            | Self::When
            | Self::Mechanisms
            | Self::Why
            | Self::Fix
            | Self::Template
            | Self::Exceptions
            | Self::Local => &[],
            Self::Forbid | Self::TemplateForbid => &["id", "from", "to"],
            Self::Acyclic | Self::TemplateAcyclic => &["id", "members"],
            Self::Units => &["match"],
            Self::Exhaustive => &["except"],
            Self::Layers | Self::Levels => &["open"],
            Self::Publishes => &["path", "to"],
            Self::Exception => &["rule", "from", "to", "mark", "why"],
            Self::Accept => &["rule", "from", "to", "why", "owner"],
        }
    }

    /// Returns what the table is, as a refusal names it.
    pub(crate) const fn named(self) -> &'static str {
        match self {
            Self::Top => "the configuration's top",
            Self::Forbid => "`[[forbid]]`",
            Self::Acyclic => "`[[acyclic]]`",
            Self::Units => "`[[units]]`",
            Self::When => "a unit's `when`",
            Self::Mechanisms => "a unit's `mechanisms`",
            Self::Why => "a unit's `why`",
            Self::Fix => "a unit's `fix`",
            Self::Exhaustive => "a unit's `exhaustive`",
            Self::Layers => "a level of a unit's `layers`",
            Self::Levels => "a level of a unit's `levels`",
            Self::Publishes => "an entry of a unit's `publishes`",
            Self::Template => "a template",
            Self::Exceptions => "a template's `exceptions`",
            Self::TemplateForbid => "a template's `[[forbid]]`",
            Self::TemplateAcyclic => "a template's `[[acyclic]]`",
            Self::Local => "a local file's top",
            Self::Exception => "`[[exceptions]]`",
            Self::Accept => "`[[accept]]`",
        }
    }

    /// Returns the path of `key` of the table, the `place`th of its name,
    /// from 1, under the configuration's top: the key alone at the top, and
    /// after the table's name and its place in brackets, with a dot between
    /// the two, in a rule's table, as `forbid[2].from`; in a table of a
    /// `[[units]]`, after that table's path and the key that holds it, as
    /// `units[2].when.layers`, the place being the `[[units]]`'s. In the
    /// template named `template`, each is written after `templates.`, the
    /// name and a dot, with no `units[…].`, as `templates.context.layers`
    /// and `templates.context.forbid[1].from`. In a local file, whose top
    /// is at the place 0, a table of its top's keys is written after its
    /// key alone, as `publishes.path`.
    #[must_use]
    pub fn path(self, template: Option<&str>, place: usize, key: &str) -> String {
        let unit = if template.is_some() || place == 0 {
            String::new()
        } else {
            format!("units[{place}].")
        };
        let inner = match self {
            Self::Top | Self::Template | Self::Local => key.to_owned(),
            Self::Forbid | Self::TemplateForbid => format!("forbid[{place}].{key}"),
            Self::Acyclic | Self::TemplateAcyclic => format!("acyclic[{place}].{key}"),
            Self::Exception => format!("exceptions[{place}].{key}"),
            Self::Accept => format!("accept[{place}].{key}"),
            Self::Units => format!("units[{place}].{key}"),
            Self::When => format!("{unit}when.{key}"),
            Self::Mechanisms => format!("{unit}mechanisms.{key}"),
            Self::Why => format!("{unit}why.{key}"),
            Self::Fix => format!("{unit}fix.{key}"),
            Self::Exhaustive => format!("{unit}exhaustive.{key}"),
            Self::Layers => format!("{unit}layers.{key}"),
            Self::Levels => format!("{unit}levels.{key}"),
            Self::Publishes => format!("{unit}publishes.{key}"),
            Self::Exceptions => format!("exceptions.{key}"),
        };
        match template {
            Some(name) => format!("templates.{name}.{inner}"),
            None => inner,
        }
    }

    /// Returns the key of the table spelled nearest to `key`, which it does
    /// not hold: of those that differ from it by the fewest changes of one
    /// character, the first in the order of the page.
    pub(crate) fn nearest(self, template: Option<&str>, key: &str) -> &'static str {
        let keys = self.held(template).iter().copied();
        keys.min_by_key(|held| distance(key, held))
            .unwrap_or_default()
    }
}
