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
}

impl Keyed {
    /// Returns the keys that the table holds, in the order of the page.
    #[must_use]
    pub const fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Top => &["format_version", "decline", "forbid", "acyclic", "impact"],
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
                "when",
                "mechanisms",
                "tests",
                "universe",
                "mode",
                "possible",
                "why",
                "fix",
            ],
        }
    }

    /// Returns the keys that the table must hold.
    pub(crate) const fn required(self) -> &'static [&'static str] {
        match self {
            Self::Top => &[],
            Self::Forbid => &["id", "from", "to"],
            Self::Acyclic => &["id", "members"],
        }
    }

    /// Returns what the table is, as a refusal names it.
    pub(crate) const fn named(self) -> &'static str {
        match self {
            Self::Top => "the configuration's top",
            Self::Forbid => "`[[forbid]]`",
            Self::Acyclic => "`[[acyclic]]`",
        }
    }

    /// Returns the path of `key` of the table, the `place`th of its name,
    /// from 1, under the configuration's top: the key alone at the top, and
    /// after the table's name and its place in brackets, with a dot between
    /// the two, in a rule's table, as `forbid[2].from`.
    #[must_use]
    pub fn path(self, place: usize, key: &str) -> String {
        match self {
            Self::Top => key.to_owned(),
            Self::Forbid => format!("forbid[{place}].{key}"),
            Self::Acyclic => format!("acyclic[{place}].{key}"),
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
