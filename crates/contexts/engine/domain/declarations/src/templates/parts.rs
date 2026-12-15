// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a template names nothing in every unit that applies it: a layer, a text of `reads`, `publishes` or `exhaustive.except`, and a path or a unit of a rule that it gives, each read across the units of every `[[units]]` that applies the template, so that a part that some of them lack is no finding (14.6 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use graph::{Position, Selector};

use crate::findings::Emptied;
use crate::places::{echoed, emptied, lacking, names_any, standing};
use crate::resolve::{Found, Of, Says, Table};
use crate::units::Units;

use super::read::Template;

/// What the `[[units]]` that apply one template make on a head: the paths
/// that their matches name, each a unit's; the layers that one of their
/// units holds; and the children of their exhaustive units, by their last
/// parts.
pub(crate) struct Applying<'a> {
    /// The paths that their matches name.
    pub(crate) matched: Vec<&'a str>,
    /// The layers that one of their units holds.
    pub(crate) held: BTreeSet<&'a String>,
    /// The children of their exhaustive units, by their last parts.
    pub(crate) children: BTreeSet<&'a String>,
}

/// Returns what of `template`, which `units` applies, names nothing in any
/// unit of `applying`, the `[[units]]` that apply it, on a head whose files
/// are at `paths`, in their order, and whose units are named `every`: each
/// told once, of the template, at its line, or at the line of the rule that
/// it gives, by the matches of those `[[units]]` (14.6 of
/// `docs/spec/rules.md`). None where their matches name nothing, which
/// those are told of.
pub(crate) fn nothing(
    units: &Units,
    template: &Template,
    applying: &Applying<'_>,
    (paths, every): (&[&str], &BTreeSet<&str>),
) -> Vec<Found> {
    let Some(inherited) = &units.inherited else {
        return Vec::new();
    };
    if applying.matched.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut nothing = |place: &rules::Place, (of, alone): (Of, Emptied), pattern: String| {
        found.push(Found {
            place: place.clone(),
            code: inherited.code.clone(),
            says: Says::MatchesNothing(of, pattern),
            why: None,
            fix: None,
            alone,
        });
    };
    let at = &inherited.place;
    let echo = |text: &String| echoed(text, &inherited.homes);
    if inherited.layers {
        let held = |layer: &String| applying.held.contains(layer);
        for (layer, alone) in lacking(&units.layers, held) {
            nothing(at, (Of::Layer, alone), echo(layer));
        }
    }
    let names = |text: &String| {
        applying
            .matched
            .iter()
            .any(|home| Selector::read(text, home).is_ok_and(|set| names_any(&set, paths, every)))
    };
    let mut key = |of, texts: Vec<&String>, others: bool| {
        let lacking: Vec<&&String> = texts.iter().filter(|text| !names(text)).collect();
        let alone = emptied(lacking.len(), texts.len() + usize::from(others));
        for text in lacking {
            nothing(at, (of, alone), echo(text));
        }
    };
    key(
        Of::Reads,
        units.reads.iter().take(inherited.reads).collect(),
        false,
    );
    let entries = inherited.publishes_to > 0;
    let published = units.publishes.iter().take(inherited.publishes);
    key(Of::Publishes, published.collect(), entries);
    for entry in units.publishes_to.iter().take(inherited.publishes_to) {
        key(Of::Path, vec![&entry.path], false);
        key(Of::To, entry.to.iter().collect(), false);
    }
    if inherited.exhaustive {
        let except: Vec<&String> = units.exhaustive.iter().flatten().collect();
        let childless: Vec<&&String> = except
            .iter()
            .filter(|text| {
                let last = text.trim_matches('/').to_owned();
                !applying.children.contains(&last)
            })
            .collect();
        let alone = emptied(childless.len(), except.len());
        for text in childless {
            nothing(at, (Of::Except, alone), echo(text));
        }
    }
    for given in &template.given {
        for texts in given.texts() {
            for text in texts {
                let (patterns, atoms) = unmatched(text, applying, (paths, every), &inherited.homes);
                let alone = if texts.len() == 1 && atoms == 1 {
                    Emptied::Key
                } else {
                    Emptied::Nothing
                };
                for pattern in patterns {
                    nothing(&given.place, (Of::Rule, alone), pattern);
                }
            }
        }
    }
    found
}

/// Returns each path and each unit of `text`, a set of a rule that a
/// template gives, that names nothing in any unit of `applying`, with how
/// many positions the text holds, read from
/// each unit's folder, on a head whose files are at `paths` and whose units
/// are named `every`: each in its canonical form, read from each of
/// `homes`, each part with a `*` standing for one part of its own, the
/// forms that they give, each once, joined by `, ` (1.23 of
/// `docs/spec/rules.md`).
fn unmatched(
    text: &str,
    applying: &Applying<'_>,
    (paths, every): (&[&str], &BTreeSet<&str>),
    homes: &[String],
) -> (Vec<String>, usize) {
    let mut named: Vec<bool> = Vec::new();
    for unit in &applying.matched {
        let Ok(set) = Selector::read(text, unit) else {
            continue;
        };
        for (place, (position, _)) in set.positions().into_iter().enumerate() {
            let some = match position {
                Position::Path(_) | Position::Unit(_) => position
                    .selector()
                    .is_some_and(|atom| names_any(&atom, paths, every)),
                Position::External(_)
                | Position::Missing(_)
                | Position::Kind(_)
                | Position::Member
                | Position::Siblings
                | Position::Walk => true,
            };
            match named.get_mut(place) {
                Some(held) => *held |= some,
                None => named.push(some),
            }
        }
    }
    let mut echoes: Vec<Vec<String>> = vec![Vec::new(); named.len()];
    for home in homes {
        let (held, stood) = standing(home);
        let Ok(set) = Selector::read(text, &held) else {
            continue;
        };
        for (place, (position, _)) in set.positions().into_iter().enumerate() {
            let written = match position {
                Position::Path(path) => stood(&Selector::written_path(path)),
                Position::Unit(name) => Selector::written_unit(name),
                Position::External(_)
                | Position::Missing(_)
                | Position::Kind(_)
                | Position::Member
                | Position::Siblings
                | Position::Walk => continue,
            };
            if let Some(forms) = echoes.get_mut(place)
                && !forms.contains(&written)
            {
                forms.push(written);
            }
        }
    }
    let atoms = named.len();
    let lacking = named
        .into_iter()
        .zip(echoes)
        .filter(|(names, forms)| !names && !forms.is_empty())
        .map(|(_, forms)| forms.join(", "));
    (lacking.collect(), atoms)
}

/// Returns what of `template` names nothing in every unit of the
/// `[[units]]` of `tables` that apply it, on a head whose files are at
/// `paths`, in their order, and whose units are named `every` (14.6 of
/// `docs/spec/rules.md`).
pub(crate) fn of_template(
    template: &Template,
    tables: &[Table<'_>],
    (paths, every): (&[&str], &BTreeSet<&str>),
) -> Vec<Found> {
    let applies = |units: &Units| {
        units
            .inherited
            .as_ref()
            .is_some_and(|inherited| inherited.name == template.name)
    };
    let applying: Vec<&Table<'_>> = tables.iter().filter(|table| applies(table.0)).collect();
    let Some((units, ..)) = applying.first() else {
        return Vec::new();
    };
    let parts = Applying {
        matched: applying
            .iter()
            .flat_map(|table| table.1.iter().map(|(path, _)| path.as_str()))
            .collect(),
        held: applying
            .iter()
            .flat_map(|table| table.3.iter().copied())
            .collect(),
        children: applying.iter().flat_map(|table| &table.4).collect(),
    };
    nothing(units, template, &parts, (paths, every))
}
