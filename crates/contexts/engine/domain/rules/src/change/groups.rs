// SPDX-License-Identifier: MIT OR Apache-2.0
//! The members of an acyclic rule that share a component of its view, on each reading of one graph: the pairs that are its breaches there, held as their groups (1.6, 5.1 and 5.3 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Certainty, Components, Cut, FileId, Graph, Point, Role, Unbound, View};

use crate::judge::{Asked, Reading};
use crate::rule::Rule;

/// What a view of a graph follows: its universe's number, its point, its
/// labels, the reading whose positive places it is read at, and the place
/// of the rule whose cut it leaves out, where it leaves one out.
type Followed = (usize, Point, Vec<String>, Reading, Option<usize>);

/// The cut of the rule at a place of its rule set, where it has one on a
/// graph: the edges that its view leaves out (16.2 of `docs/spec/rules.md`).
pub(super) type Cutting<'c, R> = Option<(usize, &'c Cut<R>)>;

/// A graph with the sets and the components asked of it, each once.
pub(super) struct Walked<'a, R: Role> {
    /// The sets asked.
    pub(super) asked: Asked<'a, R>,
    /// The components of each view asked.
    pub(super) views: Vec<(Followed, View<'a, R>, Components<R>)>,
}

impl<'a, R: Role> Walked<'a, R> {
    /// Returns `graph`, nothing asked of it yet.
    pub(super) const fn new(graph: &Graph<'a, R>) -> Self {
        Self {
            asked: Asked::new(graph),
            views: Vec::new(),
        }
    }

    /// Returns the place of the view on which `rule` is judged on
    /// `reading`, without the edges of its cut where `cut` gives one, its
    /// components found where they are not yet.
    fn view(&mut self, rule: &Rule, reading: Reading, cut: Cutting<'_, R>) -> usize {
        let universe = self.asked.universe(&rule.universe);
        let labels = rule.followed.labels().map(str::to_owned).collect();
        let key = (
            universe,
            rule.followed.point(),
            labels,
            reading,
            cut.map(|(at, _)| at),
        );
        if let Some(at) = self.views.iter().position(|(held, _, _)| *held == key) {
            return at;
        }
        let view = self
            .asked
            .view(universe, reading.positive(), &rule.followed);
        let view = match cut {
            Some((_, cut)) => view.without(cut),
            None => view,
        };
        let components = view.components();
        self.views.push((key, view, components));
        self.views.len() - 1
    }

    /// Returns the members of `rule` that share a component on `reading`,
    /// and the place of the view whose component it is.
    fn groups(
        &mut self,
        rule: &Rule,
        reading: Reading,
        cut: Cutting<'_, R>,
    ) -> Result<(Groups<R>, usize), Unbound> {
        let universe = self.asked.universe(&rule.universe);
        let subject = rule.form.subject();
        let (_, members) = self
            .asked
            .members(subject, universe, reading, &rule.followed)?;
        let at = self.view(rule, reading, cut);
        let files = members
            .iter()
            .filter_map(|held| held.files.first().copied());
        let groups = self.views.get(at).map(|(_, _, components)| {
            let groups = Groups::of(files, components);
            (groups, at)
        });
        Ok(groups.unwrap_or_else(|| (Groups::none(), at)))
    }
}

/// The members of a rule that share a component with another member on one
/// reading of a graph, by their component.
pub(super) struct Groups<R: Role> {
    /// The files of each group, two at least, in the order of their paths,
    /// by the first file of their component.
    pub(super) files: BTreeMap<FileId<R>, Vec<FileId<R>>>,
    /// The group of each file that is in one.
    pub(super) of: BTreeMap<FileId<R>, FileId<R>>,
}

impl<R: Role> Groups<R> {
    /// Returns the groups of two or more of `files`, each of one component
    /// of `components`.
    fn of(files: impl Iterator<Item = FileId<R>>, components: &Components<R>) -> Self {
        let mut sharing: BTreeMap<FileId<R>, Vec<FileId<R>>> = BTreeMap::new();
        for file in files {
            let component = components.of(file).filter(|files| files.len() > 1);
            if let Some(first) = component.and_then(<[_]>::first) {
                sharing.entry(*first).or_default().push(file);
            }
        }
        sharing.retain(|_, files| files.len() > 1);
        let mut of = BTreeMap::new();
        for (group, files) in &mut sharing {
            files.sort_unstable();
            of.extend(files.iter().map(|file| (*file, *group)));
        }
        Self { files: sharing, of }
    }

    /// Returns no group.
    const fn none() -> Self {
        Self {
            files: BTreeMap::new(),
            of: BTreeMap::new(),
        }
    }

    /// Returns the group of `file`.
    fn group(&self, file: FileId<R>) -> Option<FileId<R>> {
        self.of.get(&file).copied()
    }

    /// Returns each pair of files of one group, the first by its path
    /// first, in the order of the first's path and then the second's.
    pub(super) fn pairs(&self) -> impl Iterator<Item = (FileId<R>, FileId<R>)> {
        self.of.iter().flat_map(|(first, group)| {
            let files = self.files.get(group).map_or(&[][..], Vec::as_slice);
            let after = files.partition_point(|file| file <= first);
            let others = files.get(after..).unwrap_or_default();
            others.iter().map(|second| (*first, *second))
        })
    }
}

/// The groups of a rule on the two readings of one graph: a pair of one
/// group of the strict reading is a breach, certain where it is of one
/// group of the lenient reading too (5.3).
pub(super) struct Judged<R: Role> {
    /// The strict reading's, and the place of its view.
    pub(super) strict: (Groups<R>, usize),
    /// The lenient reading's, and the place of its view.
    pub(super) lenient: (Groups<R>, usize),
}

/// The groups of one file on the two readings of one graph, the strict
/// one's and the lenient one's: two files are a breach there where the
/// first are one group, and a certain one where the second are.
pub(super) type Two<R> = (Option<FileId<R>>, Option<FileId<R>>);

/// Returns the certainty of the breach that two files of groups `one` and
/// `other` on one graph are there; none where they are none.
pub(super) fn breach<R: Role>(one: Two<R>, other: Two<R>) -> Option<Certainty> {
    let same = |one: Option<FileId<R>>, other| one.is_some() && one == other;
    if same(one.1, other.1) {
        Some(Certainty::Certain)
    } else {
        same(one.0, other.0).then_some(Certainty::Possible)
    }
}

/// Returns whether a graph whose breach of two files is `held` holds it on
/// the reading of one of `certainty`: a certain one for a certain one, any
/// for a possible one (7.2).
pub(super) fn holds(held: Option<Certainty>, certainty: Certainty) -> bool {
    held.is_some_and(|held| held <= certainty)
}

impl<R: Role> Judged<R> {
    /// Returns the groups of `rule` on `walked`, without the edges of its
    /// cut where `cut` gives one: the lenient reading's only where the
    /// strict reading finds one.
    pub(super) fn of(
        rule: &Rule,
        walked: &mut Walked<'_, R>,
        cut: Cutting<'_, R>,
    ) -> Result<Self, Unbound> {
        let strict = walked.groups(rule, Reading::Strict, cut)?;
        let lenient = if strict.0.files.is_empty() {
            (Groups::none(), strict.1)
        } else {
            walked.groups(rule, Reading::Lenient, cut)?
        };
        Ok(Self { strict, lenient })
    }

    /// Returns the groups of `file`.
    pub(super) fn two(&self, file: FileId<R>) -> Two<R> {
        (self.strict.0.group(file), self.lenient.0.group(file))
    }
}
