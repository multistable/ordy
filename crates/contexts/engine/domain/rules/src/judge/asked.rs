// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sets that a rule set asks of one graph, each asked once: a universe once for each rule that names it, and a selector, kept as it is made and never as a text written for it, once for each universe and reading where it reads the graph, or once for each universe where it reads none (5.1 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use graph::{
    Atoms, Binding, Certainty, FileId, Followed, Graph, Kind, Point, Position, Role, Selector, Set,
    Signs, Unbound, UnitId, View,
};

use super::Reading;
use crate::breach::Member;
use crate::rule::{Grain, Subject, Universe};

/// A member of a rule's subject, with the files of the set that it holds,
/// in the order of their paths (1.3).
#[derive(Clone, Debug)]
pub(crate) struct Held<R: Role> {
    /// The member.
    pub(crate) member: Member,
    /// Its files.
    pub(crate) files: Vec<FileId<R>>,
}

/// A universe, by what names it: the same key is the same universe on one
/// graph.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    /// The source files.
    Sources,
    /// Every file.
    WithTests,
    /// The files that a selector names, by its canonical form.
    Named(String),
}

/// What a set is asked under: its selector, compared as it is made and never
/// as a text written for the key, its universe, and, where it reads the
/// graph, the reading and what its walks follow where they are given nothing.
type SetKey = (Selector, usize, Option<(Reading, Point, Vec<String>)>);

/// What a rule's members are asked under: the number of its subject's set
/// and its grain. The rules of one subject share its members.
pub(crate) type Subjected = (usize, Grain);

/// A rule's members, with what they are asked under.
pub(crate) type Members<R> = (Subjected, Rc<[Held<R>]>);

/// The sets asked of one graph, each kept by what it is asked under.
pub(crate) struct Asked<'bytes, R: Role> {
    /// The graph.
    graph: Graph<'bytes, R>,
    /// The graph with what each glob and kind asked of it names,
    /// kept: a pattern that the sets of many rules share, as a glob that
    /// each of many units reads alike, is found once.
    atoms: Atoms<'bytes, R>,
    /// Each universe asked, with its files; none for every file.
    universes: Vec<(Key, Option<Set<R>>)>,
    /// Where each set asked stands in `sets`.
    keys: HashMap<SetKey, usize>,
    /// The sets asked, each of files and external packages.
    sets: Vec<Set<R>>,
    /// The members asked, by the number of their set and their grain: the
    /// rules that share a subject share its members.
    members: BTreeMap<Subjected, Rc<[Held<R>]>>,
    /// The dependents asked of a set on a view with no cut, each by what it
    /// is asked under: the forbids with a cut that share a second set and
    /// a view share its walk back.
    leading: BTreeMap<Leading, Set<R>>,
}

/// What a walk back from a set is asked under: the number of the set,
/// which carries its universe, the certainty that the view reads, and the
/// point and the labels that it follows.
type Leading = (usize, Certainty, Point, Vec<String>);

/// Returns the files of `graph` that `universe` holds, in the order of
/// their paths (1.10, 1.11, 1.18).
pub fn universe_files<'g, R: Role>(
    graph: &'g Graph<'_, R>,
    universe: &Universe,
) -> Box<dyn Iterator<Item = FileId<R>> + 'g> {
    match universe {
        Universe::Sources => Box::new(
            graph
                .files()
                .filter(|file| graph.kind(*file) == Some(Kind::Source)),
        ),
        Universe::WithTests => Box::new(graph.files()),
        Universe::Named(named) => {
            let every = Followed::up_to(Point::Mentioned);
            let files: Vec<FileId<R>> = named
                .selector()
                .set(graph, Reading::Strict.signs(&every), None)
                .map_or_else(|_| Vec::new(), |set| set.files(graph).collect());
            Box::new(files.into_iter())
        }
    }
}

/// Returns the files of the graph of `atoms` that `universe` holds, as a
/// set of files: those that [`universe_files`] gives, each universe asked
/// through `atoms`, which finds it once for all who ask it, the files of
/// both kinds as those of `kind:source union kind:test` (1.10, 1.11, 1.18).
/// [`universe_files`] stays the reading of those who are lent no atoms of
/// the head: the judging, which keeps its own for each graph, the
/// undecided missing imports and the unread files. This is that reading
/// asked through atoms, and no second one.
pub fn universe_set<R: Role>(atoms: &Atoms<'_, R>, universe: &Universe) -> Set<R> {
    match universe {
        Universe::Sources => atoms.universe(&Selector::of_kind(Kind::Source)),
        Universe::WithTests => {
            // The files of every kind, each kind by a match with no
            // wildcard, so that a kind added fails to compile here until
            // its files are named too.
            let of = |kind| match kind {
                Kind::Source | Kind::Test => Selector::of_kind(kind),
            };
            atoms.universe(&of(Kind::Source).or(of(Kind::Test)))
        }
        Universe::Named(named) => atoms.universe(named.selector()),
    }
}

impl<'bytes, R: Role> Asked<'bytes, R> {
    /// Returns what is asked of `graph`, nothing yet.
    pub(crate) fn new(graph: &Graph<'bytes, R>) -> Self {
        Self {
            graph: *graph,
            atoms: Atoms::of(graph),
            universes: Vec::new(),
            keys: HashMap::new(),
            sets: Vec::new(),
            members: BTreeMap::new(),
            leading: BTreeMap::new(),
        }
    }

    /// Returns the dependents of the set numbered `set` on the view of the
    /// universe numbered `universe` read at `certainty`, following what
    /// `followed` follows, with no cut and nothing avoided: the files that
    /// reach a node of it, each set walked back from once for every rule
    /// that asks it (3.21 of `docs/spec/selector.md`). A rule with a cut
    /// reaches its second set from no file outside them.
    pub(crate) fn leading(
        &mut self,
        set: usize,
        (universe, certainty, followed): (usize, Certainty, &Followed),
    ) -> Option<Set<R>> {
        let labels = followed.labels().map(str::to_owned).collect();
        let key = (set, certainty, followed.point(), labels);
        if let Some(held) = self.leading.get(&key) {
            return Some(held.clone());
        }
        let to = self.get(set)?.clone();
        let none = Set::of_files([], []);
        let found = self
            .view(universe, certainty, followed)
            .dependents(&to, &none);
        self.leading.insert(key, found.clone());
        Some(found)
    }

    /// Returns the graph.
    pub(crate) const fn graph(&self) -> &Graph<'bytes, R> {
        &self.graph
    }

    /// Returns the number of `universe` among those asked, asking it where
    /// it is not yet.
    pub(crate) fn universe(&mut self, universe: &Universe) -> usize {
        let key = match universe {
            Universe::Sources => Key::Sources,
            Universe::WithTests => Key::WithTests,
            Universe::Named(named) => Key::Named(named.selector().to_string()),
        };
        if let Some(at) = self.universes.iter().position(|(held, _)| *held == key) {
            return at;
        }
        let files = match universe {
            Universe::WithTests => None,
            Universe::Sources | Universe::Named(_) => {
                Some(Set::of_files(universe_files(&self.graph, universe), []))
            }
        };
        self.universes.push((key, files));
        self.universes.len() - 1
    }

    /// Returns the view of the graph read at `certainty`, following what
    /// `followed` follows, within the universe numbered `universe`.
    pub(crate) fn view(
        &self,
        universe: usize,
        certainty: Certainty,
        followed: &Followed,
    ) -> View<'bytes, R> {
        let view = self.graph.view(certainty, followed);
        match self.universes.get(universe) {
            Some((Key::Sources, _)) => view.sources(),
            Some((Key::Named(_), Some(files))) => view.within(files),
            Some((Key::WithTests | Key::Named(_), _)) | None => view,
        }
    }

    /// Returns whether the universe numbered `universe` holds `file`.
    pub(crate) fn holds(&self, universe: usize, file: FileId<R>) -> bool {
        match self.universes.get(universe) {
            Some((_, Some(files))) => files.holds_file(&self.graph, file),
            Some((_, None)) => true,
            None => false,
        }
    }

    /// Returns the set numbered `at`, a set of files and external
    /// packages.
    pub(crate) fn get(&self, at: usize) -> Option<&Set<R>> {
        self.sets.get(at)
    }

    /// Returns the number of the set that `selector`, which names no
    /// member, names within the universe numbered `universe` on `reading`,
    /// what its walks follow given by `followed`, asking it where it is
    /// not yet asked.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the selector names a member.
    pub(crate) fn set(
        &mut self,
        selector: &Selector,
        universe: usize,
        reading: Reading,
        followed: &Followed,
    ) -> Result<usize, Unbound> {
        let walks = selector
            .positions()
            .iter()
            .any(|(position, _)| *position == Position::Walk);
        let read = walks.then(|| {
            let labels = followed.labels().map(str::to_owned).collect();
            (reading, followed.point(), labels)
        });
        let key = (selector.clone(), universe, read);
        if let Some(at) = self.keys.get(&key) {
            return Ok(*at);
        }
        let set = self.bound(selector, universe, reading.signs(followed), None)?;
        self.sets.push(set);
        let at = self.sets.len() - 1;
        self.keys.insert(key, at);
        Ok(at)
    }

    /// Returns the set of files, external packages and missing names that
    /// `selector` names within the universe numbered `universe`, read at
    /// `signs`, with
    /// `binding` as the member in hand; asked anew, and kept nowhere.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the selector names a member and `binding`
    /// is none.
    pub(crate) fn bound(
        &self,
        selector: &Selector,
        universe: usize,
        signs: Signs<'_>,
        binding: Option<Binding<'_, R>>,
    ) -> Result<Set<R>, Unbound> {
        let set = match self
            .universes
            .get(universe)
            .and_then(|(_, files)| files.as_ref())
        {
            Some(files) => self.atoms.set_within(selector, signs, binding, files)?,
            None => self.atoms.set(selector, signs, binding)?,
        };
        Ok(set.into_files(&self.graph))
    }

    /// Returns the members of `subject` within the universe numbered
    /// `universe` on `reading`, in the order of their names, each with its
    /// files (1.3, 1.4): each file of its set at the grain of files, and
    /// each unit that holds a file of it at the grain of units; asked once
    /// for each set and grain, and given with what it is asked under.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the subject's set names a member.
    pub(crate) fn members(
        &mut self,
        subject: &Subject,
        universe: usize,
        reading: Reading,
        followed: &Followed,
    ) -> Result<Members<R>, Unbound> {
        let at = self.set(&subject.set, universe, reading, followed)?;
        let key = (at, subject.grain);
        if let Some(members) = self.members.get(&key) {
            return Ok((key, Rc::clone(members)));
        }
        let named = match subject.grain {
            Grain::Units if subject.set.names_units() => {
                let set = self
                    .atoms
                    .set(&subject.set, reading.signs(followed), None)?;
                Some(set.units(&self.graph).collect())
            }
            Grain::Units | Grain::Files => None,
        };
        let members: Rc<[Held<R>]> = self.held(at, subject.grain, named).into();
        self.members.insert(key, Rc::clone(&members));
        Ok((key, members))
    }

    /// Returns the members at `grain` of the set numbered `at`: at the
    /// grain of units, the units `named` where the set names units, and
    /// otherwise each unit that holds a file of it, the units that hold
    /// those among them; each holding the set's files that are in it (1.3).
    fn held(&self, at: usize, grain: Grain, named: Option<Vec<UnitId<R>>>) -> Vec<Held<R>> {
        let graph = self.graph;
        let files = self.sets.get(at).map(|set| set.files(&graph));
        let path = |file| graph.path(file).unwrap_or_default().to_owned();
        match grain {
            Grain::Files => files
                .into_iter()
                .flatten()
                .map(|file| Held {
                    member: Member::File(path(file)),
                    files: vec![file],
                })
                .collect(),
            Grain::Units => {
                let mut units: BTreeMap<&str, Vec<FileId<R>>> = BTreeMap::new();
                let set = self.sets.get(at);
                let subject_named = named.is_some();
                if let Some(named) = named {
                    for unit in named {
                        let held = graph.unit_files(unit);
                        let held = held
                            .filter(|file| set.is_some_and(|set| set.holds_file(&graph, *file)));
                        let held: Vec<FileId<R>> = held.collect();
                        if let (Some(name), false) = (graph.unit_name(unit), held.is_empty()) {
                            units.insert(name, held);
                        }
                    }
                }
                for file in files.into_iter().flatten().filter(|_| !subject_named) {
                    for unit in graph.units_of(file) {
                        if let Some(name) = graph.unit_name(unit) {
                            units.entry(name).or_default().push(file);
                        }
                    }
                }
                units
                    .into_iter()
                    .map(|(name, files)| Held {
                        member: Member::Unit(name.to_owned()),
                        files,
                    })
                    .collect()
            }
        }
    }

    /// Returns, for each member of `members`, the files of the set that
    /// `to`, which names the member in hand, names for it within the
    /// universe numbered `universe` on `reading`: `self` and
    /// `siblings(self)` read as `members` gives the subject, and as
    /// `flipped`, the members on the other reading, gives it (4.7).
    pub(crate) fn in_hand(
        &self,
        to: &Selector,
        universe: usize,
        signs: Signs<'_>,
        (members, flipped): (&[Held<R>], &[Held<R>]),
    ) -> Vec<Set<R>> {
        let others = |held: &[Held<R>], member: &Member| -> Vec<FileId<R>> {
            held.iter()
                .filter(|other| other.member != *member)
                .flat_map(|other| other.files.iter().copied())
                .collect()
        };
        members
            .iter()
            .map(|held| {
                let siblings = others(members, &held.member);
                let member_flipped = flipped
                    .iter()
                    .find(|other| other.member == held.member)
                    .map_or(&[][..], |other| &other.files[..]);
                let siblings_flipped = others(flipped, &held.member);
                let binding = Binding {
                    member: &held.files,
                    siblings: &siblings,
                    member_flipped,
                    siblings_flipped: &siblings_flipped,
                };
                self.bound(to, universe, signs, Some(binding))
                    .unwrap_or_else(|Unbound| Set::of_files([], []))
            })
            .collect()
    }
}
