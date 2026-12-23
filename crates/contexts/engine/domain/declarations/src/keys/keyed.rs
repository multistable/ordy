// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tables of a configuration, with the keys that each holds where it stands, each key's path, and the nearest of a table's keys to one that it does not hold.

use spelling::distance;

use super::rows::{KeyRow, rows};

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
pub(crate) const ROOT_ALONE: &[&str] = &["roots", "decline", "units", "templates", "impact"];

impl Keyed {
    /// Returns the rows of the keys that the table holds where it stands, in
    /// the order of the page: in the template named `template`, a unit's
    /// `when`, `mechanisms`, `why` and `fix` hold no key of `levels`, since
    /// a template makes no rule of levels; elsewhere, all of its own.
    pub fn held(self, template: Option<&str>) -> impl Iterator<Item = &'static KeyRow> + use<> {
        let kinds = matches!(self, Self::When | Self::Mechanisms | Self::Why | Self::Fix);
        let bare = kinds && template.is_some();
        rows(self)
            .iter()
            .flat_map(|part| part.iter())
            .filter(move |row| !(bare && row.name == "levels"))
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
        self.held(template)
            .map(|row| row.name)
            .min_by_key(|held| distance(key, held))
            .unwrap_or_default()
    }
}
