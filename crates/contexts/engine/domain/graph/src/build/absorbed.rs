// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one builder was given, given to another in the order that it was given: how the pieces of a codebase linked apart come together in one builder.

use super::builder::{Builder, Drawn, Stated};
use crate::kind::Kind;

impl Builder {
    /// Gives this builder everything that `other` was given, each list in
    /// the order that `other` was given it, as though it had been given to
    /// this one then: so that the pieces of a content given to builders of
    /// their own and absorbed in turn give the content that one builder
    /// given every piece in that order holds, and freeze to its bytes.
    pub(crate) fn absorb(&mut self, other: Self) {
        let mut numbers = Vec::with_capacity(other.paths.len());
        for (number, at) in (0..).zip(0..other.paths.len()) {
            let path = other.paths.text(number);
            numbers.push(self.path(path));
            match other.kinds.get(at).unwrap_or(&Stated::Nothing) {
                Stated::Nothing => {}
                Stated::One(kind) => self.file(path, *kind),
                Stated::Both => {
                    self.file(path, Kind::Source);
                    self.file(path, Kind::Test);
                }
            }
        }
        let ours = |number: u32| -> Option<u32> { *numbers.get(usize::try_from(number).ok()?)? };
        for drawn in &other.edges {
            let targets: Option<Vec<u32>> = other
                .sets
                .paths(drawn.to)
                .iter()
                .map(|to| ours(*to))
                .collect();
            let label = self.labels.number(other.labels.text(drawn.label));
            let (Some(from), Some(targets), Some(label)) = (ours(drawn.from), targets, label)
            else {
                self.full = true;
                continue;
            };
            let Some(to) = self.sets.number(targets) else {
                self.full = true;
                continue;
            };
            self.edges.push(Drawn {
                from,
                to,
                label,
                ..*drawn
            });
        }
        self.absorb_beside(other, &ours);
    }

    /// Gives this builder what `other` was given beside its files and
    /// edges, each list in its order, each path by the number that `ours`
    /// gives it here.
    fn absorb_beside(&mut self, other: Self, ours: &dyn Fn(u32) -> Option<u32>) {
        for (name, paths) in other.units {
            let paths: Option<Vec<u32>> = paths.into_iter().map(ours).collect();
            match paths {
                Some(paths) => self.units.push((name, paths)),
                None => self.full = true,
            }
        }
        let mut full = false;
        let mut mapped = |number: u32| {
            let ours = ours(number);
            full |= ours.is_none();
            ours
        };
        let modules = other.modules.into_iter();
        let modules = modules.filter_map(|(path, name)| Some((mapped(path)?, name)));
        self.modules.extend(modules.collect::<Vec<_>>());
        for (name, path) in other.given {
            match path {
                Some(path) => self
                    .given
                    .extend(mapped(path).map(|path| (name, Some(path)))),
                None => self.given.push((name, None)),
            }
        }
        for mut entering in other.entering {
            if let Some(path) = mapped(entering.path) {
                entering.path = path;
                self.entering.push(entering);
            }
        }
        for (mut missing, fails) in other.missing {
            if let Some(path) = mapped(missing.path) {
                missing.path = path;
                self.missing.push((missing, fails));
            }
        }
        let entered = other.entered.into_iter();
        let entered = entered.filter_map(|(path, at, name)| Some((mapped(path)?, at, name)));
        self.entered.extend(entered.collect::<Vec<_>>());
        let missed = other.missed.into_iter();
        let missed = missed.filter_map(|(path, at)| Some((mapped(path)?, at)));
        self.missed.extend(missed.collect::<Vec<_>>());
        self.full |= full || other.full;
        self.ignoring.extend(other.ignoring);
        self.namespaces.extend(other.namespaces);
        self.declared.extend(other.declared);
        self.unresolved.extend(other.unresolved);
        self.asks.extend(other.asks);
    }
}
