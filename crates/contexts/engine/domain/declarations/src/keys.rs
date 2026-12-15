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
}

/// The keys of a unit's `why` and `fix`, one for each of its structural
/// rules and one for what is not exhaustive.
const WORDS: &[&str] = &["reads", "publishes", "layers", "levels", "exhaustive"];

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
                "impact",
            ],
            Self::Forbid => &[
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
            ],
            Self::Acyclic => &[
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
            ],
            Self::Units => &[
                "match",
                "name",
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
        }
    }

    /// Returns the keys that the table must hold.
    pub(crate) const fn required(self) -> &'static [&'static str] {
        match self {
            Self::Top | Self::When | Self::Mechanisms | Self::Why | Self::Fix => &[],
            Self::Forbid => &["id", "from", "to"],
            Self::Acyclic => &["id", "members"],
            Self::Units => &["match"],
            Self::Exhaustive => &["except"],
            Self::Layers | Self::Levels => &["open"],
            Self::Publishes => &["path", "to"],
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
        }
    }

    /// Returns the path of `key` of the table, the `place`th of its name,
    /// from 1, under the configuration's top: the key alone at the top, and
    /// after the table's name and its place in brackets, with a dot between
    /// the two, in a rule's table, as `forbid[2].from`; in a table of a
    /// `[[units]]`, after that table's path and the key that holds it, as
    /// `units[2].when.layers`, the place being the `[[units]]`'s.
    #[must_use]
    pub fn path(self, place: usize, key: &str) -> String {
        match self {
            Self::Top => key.to_owned(),
            Self::Forbid => format!("forbid[{place}].{key}"),
            Self::Acyclic => format!("acyclic[{place}].{key}"),
            Self::Units => format!("units[{place}].{key}"),
            Self::When => format!("units[{place}].when.{key}"),
            Self::Mechanisms => format!("units[{place}].mechanisms.{key}"),
            Self::Why => format!("units[{place}].why.{key}"),
            Self::Fix => format!("units[{place}].fix.{key}"),
            Self::Exhaustive => format!("units[{place}].exhaustive.{key}"),
            Self::Layers => format!("units[{place}].layers.{key}"),
            Self::Levels => format!("units[{place}].levels.{key}"),
            Self::Publishes => format!("units[{place}].publishes.{key}"),
        }
    }

    /// Returns the key of the table spelled nearest to `key`, which it does
    /// not hold: of those that differ from it by the fewest changes of one
    /// character, the first in the order of the page.
    pub(crate) fn nearest(self, key: &str) -> &'static str {
        let keys = self.keys().iter().copied();
        keys.min_by_key(|held| distance(key, held))
            .unwrap_or_default()
    }
}
