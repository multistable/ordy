// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one part of a dotted name is in the places where it is looked up:
//! the one holder that decides on every order, or each holder that some
//! order may take first (2.19, 2.20, 2.38 and 2.85 of `docs/spec/graph.md`).

use super::super::names::writable;
use super::super::order::Place;
use super::{Lookup, Path, Standing, Stands, Taken};

impl Lookup<'_> {
    /// Returns what `part` is in the places of `path`, the roots or the
    /// package that the part before it gave (2.19, 2.20, 2.38). The first
    /// place known to stand first that holds a package or a module decides,
    /// on every order. Where none does, each of the other places that holds
    /// one decides on the orders that have its root before the roots of the
    /// others that hold one: a choice, where they are several. Where no place
    /// holds a package or a module, the folders with no `__init__.py` are one
    /// package with no file, in the places' order. Nothing where no place
    /// holds anything, and for the part `__init__` and one that no import
    /// statement can write.
    pub(in crate::link) fn part_in(&self, path: &Path, part: &str) -> Taken {
        if !writable(part) {
            return Taken::Nothing;
        }
        self.named_in(path, part)
    }

    /// Returns what `part` is in `path`'s places, as a call that imports reads it (2.85).
    pub(in crate::link) fn named_in(&self, path: &Path, part: &str) -> Taken {
        if part == "__init__" || part.is_empty() {
            return Taken::Nothing;
        }
        let held = |place: &Place| self.stands(*place, part);
        let first: Vec<Standing> = path.first.iter().filter_map(held).collect();
        let rest: Vec<Standing> = path.rest.iter().filter_map(held).collect();
        if let Some(lead) = first.iter().find(|held| holds(held)) {
            return Taken::One(lead.1, below(*lead, &first, &rest));
        }
        let holders: Vec<&Standing> = rest.iter().filter(|held| holds(held)).collect();
        match holders.as_slice() {
            [] if first.is_empty() && rest.is_empty() => Taken::Nothing,
            [] => {
                let folders = Path::of(portions(&first, None), portions(&rest, None));
                Taken::One(Stands::Folder, folders)
            }
            [one] => Taken::One(one.1, below(**one, &first, &rest)),
            several => {
                let choice = |held: &&Standing| (held.0.root, held.1, below(**held, &first, &rest));
                Taken::Choices(several.iter().map(choice).collect())
            }
        }
    }
}

/// Returns whether `held` is a package or a module, and no folder with no
/// `__init__.py`.
fn holds(held: &Standing) -> bool {
    held.1 != Stands::Folder
}

/// Returns the places of `held` in which a package of several folders has
/// a portion (2.38), other than `but`: those that hold a package or a
/// folder with no `__init__.py`, and none that holds a module.
fn portions(held: &[Standing], but: Option<Place>) -> Vec<Place> {
    let portion =
        |(place, stands): &&Standing| Some(*place) != but && !matches!(stands, Stands::Module(_));
    let portions = held.iter().filter(portion);
    portions.map(|(place, _)| *place).collect()
}

/// Returns where the part after one that `chosen` holds is looked up
/// (2.20, 2.38): nowhere for a module; in the one folder of a regular
/// package; and, for a package that extends its path, in its own folder
/// first and then in each other portion, those of `first` before those of
/// `rest`.
fn below(chosen: Standing, first: &[Standing], rest: &[Standing]) -> Path {
    let (place, stands) = chosen;
    match stands {
        Stands::Module(_) => Path::nowhere(),
        Stands::Regular(_) | Stands::Folder => Path::of(vec![place], Vec::new()),
        Stands::Extends(_) => {
            let mut leads = vec![place];
            leads.extend(portions(first, Some(place)));
            Path::of(leads, portions(rest, Some(place)))
        }
    }
}
