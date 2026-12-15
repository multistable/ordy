// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cause of a new breach: each hop of its proof whose edge the base does not hold as the rule follows it, on the base's graph of the rule's universe and on the reading that found the breach, read through the alignment (7.8 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{
    Alignment, Base, Certainty, Cut, Followed, Head, Hop, IMPORT_STATEMENT, MissingAt, Packages,
    Point, View,
};

use crate::breach::Breach;
use crate::judge::Asked;
use crate::rule::{Forbids, Form, Rule};

/// What the causes of one comparison read of the base: its universes, each
/// asked once, and the two graphs' files and packages paired.
pub(crate) struct Causes<'a> {
    /// The base's universes asked.
    asked: Asked<'a, Base>,
    /// The two graphs aligned.
    aligned: &'a Alignment<'a, 'a>,
    /// Their external packages paired.
    packages: &'a Packages,
    /// The cut of each rule that has one on the base, by its id: the
    /// imports that its exceptions mask there (16.4 of
    /// `docs/spec/rules.md`).
    cuts: BTreeMap<String, Cut<Base>>,
}

/// What the base holds of the breaches of one rule at one certainty.
pub(crate) struct Read<'a> {
    /// The number of the rule's universe among those asked of the base.
    universe: usize,
    /// The base, within that universe, as the rule follows it.
    view: View<'a, Base>,
    /// The point up to which the rule follows the edges.
    point: Point,
    /// The certainty of the breaches.
    certainty: Certainty,
}

impl<'a> Causes<'a> {
    /// Returns what the causes read of the base of `aligned`, whose
    /// packages `packages` pairs, nothing asked yet.
    pub(crate) fn new(aligned: &'a Alignment<'a, 'a>, packages: &'a Packages) -> Self {
        Self {
            asked: Asked::new(&aligned.base()),
            aligned,
            packages,
            cuts: BTreeMap::new(),
        }
    }

    /// Returns the same, each rule of `cuts`, by its id, read on the base
    /// without the edges of its cut there.
    #[must_use]
    pub(crate) fn without(self, cuts: Vec<(String, Cut<Base>)>) -> Self {
        Self {
            cuts: cuts.into_iter().collect(),
            ..self
        }
    }

    /// Returns what the base holds of a breach of `rule` of `certainty`:
    /// the view of the base within the rule's universe, read at that
    /// certainty, which is the positive places' certainty of the reading
    /// that found the breach, and following what the rule follows, or for a
    /// forbid with `direct = true` the edges by an import statement up to
    /// its point (7.8, 1.13), and none that the rule's cut holds there.
    pub(crate) fn read(&mut self, rule: &Rule, certainty: Certainty) -> Read<'a> {
        let universe = self.asked.universe(&rule.universe);
        let naming = matches!(
            rule.form,
            Form::Forbid {
                forbids: Forbids::Naming,
                ..
            }
        );
        let followed = if naming {
            Followed::naming(rule.followed.point(), &[IMPORT_STATEMENT])
        } else {
            rule.followed.clone()
        };
        let view = self.asked.view(universe, certainty, &followed);
        let view = match self.cuts.get(&rule.id) {
            Some(cut) => view.without(cut),
            None => view,
        };
        Read {
            universe,
            view,
            point: rule.followed.point(),
            certainty,
        }
    }

    /// Returns whether the head adds `hop`: the base holds no edge of it,
    /// as `read` reads the base, or, for a hop into a missing name, does
    /// not write it (7.8, 1.37).
    pub(crate) fn adds(&self, read: &Read<'a>, hop: &Hop<Head>) -> bool {
        match hop {
            Hop::Missing(missing) => {
                !self.writes(read.universe, read.point, read.certainty, *missing)
            }
            Hop::File(_) | Hop::External(_) => !self.holds(&read.view, hop),
        }
    }

    /// Returns the cause of `breach`, a new breach of `rule` on the head:
    /// each hop of its proof that the head adds, in the proof's order
    /// (7.8).
    pub(crate) fn of(&mut self, rule: &Rule, breach: &Breach<Head>) -> Vec<Hop<Head>> {
        let read = self.read(rule, breach.certainty);
        breach
            .proof
            .hops()
            .filter(|hop| self.adds(&read, hop))
            .copied()
            .collect()
    }

    /// Returns whether the base writes what `missing`, a missing import of
    /// the head, writes: a missing import by which the base's file paired
    /// with its file (7.11), a file of the universe asked as `universe`,
    /// writes the same missing name at a hop word that `point` includes,
    /// a certain one where `certainty`, the breach's, is certain (7.8).
    fn writes(
        &self,
        universe: usize,
        point: Point,
        certainty: Certainty,
        missing: MissingAt<Head>,
    ) -> bool {
        let (base, head) = (self.aligned.base(), self.aligned.head());
        let Some(from) = self.aligned.base_file(missing.from) else {
            return false;
        };
        let judged = self.asked.holds(universe, from);
        let name = head.written(missing);
        judged
            && base
                .writing_from(from)
                .filter(|held| held.certainty <= certainty)
                .any(|held| point.includes(held.loads) && base.written(held) == name)
    }

    /// Returns whether `view`, of the base, holds `hop`, a hop of the head:
    /// an edge that it follows between the base's files paired with the
    /// hop's two files, by path or move (7.11), or, for a hop into an
    /// external package, an edge that it follows from the base's file paired
    /// with the hop's first into a package paired with the hop's (7.10).
    fn holds(&self, view: &View<'_, Base>, hop: &Hop<Head>) -> bool {
        let aligned = self.aligned;
        match hop {
            Hop::File(edge) => {
                let (Some(from), Some(to)) =
                    (aligned.base_file(edge.from), aligned.base_file(edge.to))
                else {
                    return false;
                };
                view.edges_from(from).any(|held| held.to == to)
            }
            Hop::External(edge) => aligned.base_file(edge.from).is_some_and(|from| {
                view.externals_from(from)
                    .any(|held| self.packages.pairs(held.package, edge.package))
            }),
            Hop::Missing(_) => false,
        }
    }
}
