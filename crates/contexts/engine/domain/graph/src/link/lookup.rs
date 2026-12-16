// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a codebase holds in each folder, and what one part of a dotted name is in the places where it is looked up, as far as their order is known: the one holder that decides on every order, or each holder that some order may take first (2.19, 2.20, 2.37 and 2.38 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::sync::Arc;

use facts::{Defined, Facts, Guard, Within};

use super::codebase::{Codebase, TOP, Written};
use super::order::{Orders, Place, Searched, searched};

mod basedirs;
mod parts;

/// The name that an `__init__.py` binds where it extends its path (2.37).
const PATH: &str = "__path__";

/// What a folder holds under one name: the three things that a part may
/// be there (2.19).
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    /// The `__init__.py` of the folder of that name.
    init: Option<usize>,
    /// The module of that name.
    module: Option<usize>,
    /// The folder of that name, under which a file stands.
    folder: Option<u32>,
}

/// What a part is in one place (2.19), a file by its place in the
/// codebase's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stands {
    /// A package whose `__init__.py` does not extend its path.
    Regular(usize),
    /// A package whose `__init__.py` extends its path (2.37).
    Extends(usize),
    /// A module, which is no package.
    Module(usize),
    /// A folder with no `__init__.py`, under which a file stands.
    Folder,
}

impl Stands {
    /// Returns the file that holds the part: none for a folder with no
    /// `__init__.py`.
    pub(super) const fn file(self) -> Option<usize> {
        match self {
            Self::Regular(file) | Self::Extends(file) | Self::Module(file) => Some(file),
            Self::Folder => None,
        }
    }

    /// Returns whether the part is a namespace package (2.20): one whose
    /// `__init__.py` extends its path, or a package with no file.
    pub(super) const fn namespace(self) -> bool {
        matches!(self, Self::Extends(_) | Self::Folder)
    }
}

/// What a part is in one place, with the place of its own folder.
type Standing = (Place, Stands);

/// The places in which a part is looked up, as far as their order is
/// known (2.38): those that stand first on every order that a way
/// assumes, in their order, each the folder of an `__init__.py` that ran
/// or a folder that such a package's path holds before the rest; and the
/// rest, which stand after them as their roots do. One place alone is
/// known to stand first.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Path {
    /// The places known to stand first, in their order.
    first: Arc<[Place]>,
    /// The other places.
    rest: Arc<[Place]>,
}

impl Path {
    /// Returns the path of `first` and then `rest`.
    fn of(first: Vec<Place>, rest: Vec<Place>) -> Self {
        if first.is_empty() && rest.len() == 1 {
            return Self::of(rest, first);
        }
        Self {
            first: first.into(),
            rest: rest.into(),
        }
    }

    /// Returns the path that holds no place: where a part is looked up in
    /// a module.
    pub(super) fn nowhere() -> Self {
        Self::of(Vec::new(), Vec::new())
    }

    /// Returns whether this path is `other` itself, and no copy of it.
    pub(super) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.first, &other.first) && Arc::ptr_eq(&self.rest, &other.rest)
    }

    /// Returns the places, those known to stand first and then the rest.
    pub(super) fn places(&self) -> impl Iterator<Item = &Place> {
        self.first.iter().chain(self.rest.iter())
    }

    /// Returns whether no order is left to assume below: the path holds
    /// one place at most.
    pub(super) fn closed(&self) -> bool {
        self.first.len() + self.rest.len() < 2
    }
}

/// What a part is in the places of a path (2.19, 2.20).
#[derive(Clone, Debug)]
pub(super) enum Taken {
    /// Nothing: no place holds it.
    Nothing,
    /// One thing on every order, with where the next part is looked up:
    /// the first holder among the places known to stand first, the one
    /// holder among the rest, or the folders with no `__init__.py`, one
    /// package with no file.
    One(Stands, Path),
    /// One of several: each holder among the rest, by its root, on the
    /// orders that have that root before the roots of the others.
    Choices(Vec<(u32, Stands, Path)>),
}

/// The files and the folders of a codebase: what a dotted name is looked
/// up in.
pub(super) struct Lookup<'given> {
    /// Each file's place in the codebase's list, by its path: the first
    /// place of a path given twice.
    files: BTreeMap<&'given str, usize>,
    /// For each folder under which a file stands, the top first, what it
    /// holds under each name.
    folders: Vec<BTreeMap<&'given str, Held>>,
    /// Whether each folder, by its number, holds an `__init__.py`.
    inits: Vec<bool>,
    /// Each folder's path, by its number: the top's is empty.
    paths: Vec<&'given str>,
    /// Whether each file, by its place, binds `__path__` at its top level
    /// by an assignment (2.37).
    extends: Vec<bool>,
    /// The codebase's roots, in their order.
    roots: Vec<String>,
    /// Each folder's number, by its path from the top, the top's under
    /// the empty path.
    numbers: BTreeMap<&'given str, u32>,
    /// The roots that hold a file, each once, in the codebase's order.
    places: Arc<[Place]>,
    /// The project that stands first for each file, by the file's place.
    first: Vec<Option<u32>>,
}

/// Returns whether the file of `facts` binds `__path__` at its top level
/// by an assignment, plain, annotated or augmented, outside the body of a
/// function, of a class and of an `if TYPE_CHECKING:` (2.37).
pub(super) fn extends(facts: &Facts) -> bool {
    facts.definitions.iter().any(|definition| {
        definition.name == PATH
            && definition.defined == Defined::Assignment
            && !facts.within(definition.within).iter().any(|around| {
                matches!(around, Within::Body(_) | Within::Guard(Guard::TypeChecking))
            })
    })
}

/// The folders of a codebase while they are numbered: each folder's
/// number by its path, the top's under the empty path, and what each
/// holds.
#[derive(Default)]
struct Folders<'given> {
    /// Each folder's number, by its path.
    numbers: BTreeMap<&'given str, u32>,
    /// What each folder holds under each name.
    held: Vec<BTreeMap<&'given str, Held>>,
    /// Whether each folder holds an `__init__.py`.
    inits: Vec<bool>,
}

impl<'given> Folders<'given> {
    /// Returns what the folder numbered `folder` holds under `name`, to be
    /// changed.
    fn held(&mut self, folder: u32, name: &'given str) -> Option<&mut Held> {
        let at = usize::try_from(folder).ok()?;
        Some(self.held.get_mut(at)?.entry(name).or_default())
    }

    /// Puts the file at `path`, the file `place` of the codebase, in its
    /// folders: each folder on its path under its name in the folder
    /// above, and the file as its folder's `__init__.py` or as a module.
    fn put(&mut self, path: &'given str, place: usize) {
        let (mut folder, mut above) = (0_u32, None);
        let mut rest = path;
        while let Some((name, after)) = rest.split_once('/') {
            let length = path.len() - after.len() - 1;
            let here = path.get(..length).unwrap_or_default();
            let fresh = u32::try_from(self.held.len()).unwrap_or(u32::MAX);
            let number = *self.numbers.entry(here).or_insert(fresh);
            if number == fresh {
                self.held.push(BTreeMap::new());
                self.inits.push(false);
            }
            if let Some(held) = self.held(folder, name) {
                held.folder = Some(number);
            }
            above = Some((folder, name));
            folder = number;
            rest = after;
        }
        if rest == "__init__.py" {
            let at = usize::try_from(folder).ok();
            if let Some(init) = at.and_then(|at| self.inits.get_mut(at)) {
                *init = true;
            }
            if let Some(held) = above.and_then(|(above, name)| self.held(above, name)) {
                held.init = Some(place);
            }
        } else if let Some(module) = rest.strip_suffix(".py").filter(|name| !name.is_empty())
            && let Some(held) = self.held(folder, module)
        {
            held.module = Some(place);
        }
    }
}

impl<'given> Lookup<'given> {
    /// Returns the lookup of `codebase`, and what is known of the order
    /// of its roots.
    pub(super) fn of(codebase: &Codebase<'given>) -> (Self, Orders) {
        Self::extended(codebase, &|file| extends(file.facts))
    }

    /// Returns the lookup of `codebase`, as [`Lookup::of`] does, where
    /// `extending` says which files bind `__path__` (2.37).
    pub(super) fn extended(
        codebase: &Codebase<'given>,
        extending: &dyn Fn(&Written<'given>) -> bool,
    ) -> (Self, Orders) {
        let mut files = BTreeMap::new();
        let mut folders = Folders::default();
        folders.numbers.insert("", 0);
        folders.held.push(BTreeMap::new());
        folders.inits.push(false);
        for (place, file) in codebase.files.iter().enumerate() {
            if *files.entry(file.path).or_insert(place) == place {
                folders.put(file.path, place);
            }
        }
        let number = |root: &str| {
            let path = if root == TOP { "" } else { root };
            folders.numbers.get(path).copied()
        };
        let Searched {
            places,
            first,
            orders,
        } = searched(codebase, &number);
        let found = codebase.found.roots().into_iter();
        let mut paths = vec![""; folders.held.len()];
        for (path, number) in &folders.numbers {
            if let Some(slot) = usize::try_from(*number)
                .ok()
                .and_then(|at| paths.get_mut(at))
            {
                *slot = path;
            }
        }
        let index = Self {
            paths,
            files,
            extends: codebase.files.iter().map(extending).collect(),
            roots: found.map(|root| root.folder).collect(),
            numbers: folders.numbers,
            places,
            first,
            inits: folders.inits,
            folders: folders.held,
        };
        (index, orders)
    }

    /// Returns the place in the codebase's list of the file at `path`:
    /// the first place of a path given twice.
    pub(super) fn first(&self, path: &str) -> Option<usize> {
        self.files.get(path).copied()
    }

    /// Returns each file beneath the folder at `folder`, a path from the
    /// top, with its place, in the order of their paths.
    pub(super) fn beneath(&self, folder: &str) -> Vec<(&'given str, usize)> {
        let within = format!("{folder}/");
        self.files
            .range::<str, _>((Bound::Included(within.as_str()), Bound::Unbounded))
            .take_while(|(path, _)| path.starts_with(&within))
            .map(|(path, place)| (*path, *place))
            .collect()
    }

    /// Returns the codebase's roots, in their order.
    pub(super) fn roots(&self) -> &[String] {
        &self.roots
    }

    /// Returns the roots that hold a file, each once, in the codebase's
    /// order, as the path in which a first part is looked up: none of
    /// them is known to stand first.
    pub(super) fn at_the_roots(&self) -> Path {
        Path::of(Vec::new(), self.places.to_vec())
    }

    /// Returns the project that stands first on every order that is
    /// allowed for the file at `place` in the codebase's list (2.36).
    pub(super) fn stands_first(&self, place: usize) -> Option<u32> {
        self.first.get(place).copied().flatten()
    }

    /// Returns what the folder of `place` holds under each name.
    fn folder(&self, place: Place) -> Option<&BTreeMap<&'given str, Held>> {
        self.folders.get(usize::try_from(place.folder).ok()?)
    }

    /// Returns the paths at which the file of the missing part `part` would
    /// stand in the places of `path`, where it is looked up (2.68): in each
    /// place's folder, the module `part.py` and the package
    /// `part/__init__.py`. None for a part that is empty, the first of a
    /// relative name that goes beyond the top of its package.
    pub(super) fn would_be(&self, path: &Path, part: &str) -> Vec<String> {
        if part.is_empty() {
            return Vec::new();
        }
        let folders = path.places().filter_map(|place| {
            let at = usize::try_from(place.folder).ok()?;
            self.paths.get(at).copied()
        });
        let under = |folder: &str, name: &str| {
            if folder.is_empty() {
                name.to_owned()
            } else {
                format!("{folder}/{name}")
            }
        };
        folders
            .flat_map(|folder| {
                [
                    under(folder, &format!("{part}.py")),
                    under(folder, &format!("{part}/__init__.py")),
                ]
            })
            .collect()
    }

    /// Returns the names that the folders of `path` hold, each once, in
    /// order: every part that may be something in one of them.
    pub(super) fn held_in(&self, path: &Path) -> BTreeSet<&'given str> {
        let folders = path.places().filter_map(|place| self.folder(*place));
        folders.flat_map(BTreeMap::keys).copied().collect()
    }

    /// Returns every file that stands under a folder of `path`, at any
    /// depth, by its place in the codebase's list, each once and rising:
    /// the files of the package whose folders they are, those of each of
    /// its portions among them (2.38). None for the top, which holds no
    /// package, and none for a module, which has no folder.
    pub(super) fn under(&self, path: &Path) -> Vec<usize> {
        let mut files = Vec::new();
        for place in path.places() {
            let at = usize::try_from(place.folder).ok();
            let Some(folder) = at
                .and_then(|at| self.paths.get(at))
                .filter(|it| !it.is_empty())
            else {
                continue;
            };
            let prefix = format!("{folder}/");
            let from = (Bound::Included(prefix.as_str()), Bound::Unbounded);
            let beneath = self.files.range::<str, _>(from);
            let beneath = beneath.take_while(|(file, _)| file.starts_with(&prefix));
            files.extend(beneath.map(|(_, place)| *place));
        }
        files.sort_unstable();
        files.dedup();
        files
    }

    /// Returns how many places of `path` hold an `__init__.py` in their
    /// own folder: the portions of a namespace package that hold one
    /// (2.38).
    pub(super) fn with_an_init(&self, path: &Path) -> usize {
        let holds = |place: &&Place| {
            let at = usize::try_from(place.folder).ok();
            at.and_then(|at| self.inits.get(at)).copied() == Some(true)
        };
        path.places().filter(holds).count()
    }

    /// Returns each root, by its place, that holds an `__init__.py` at
    /// the path that the dotted `name` spells under it (2.59).
    pub(super) fn bearing(&self, name: &str) -> Vec<u32> {
        let bears = |root: &&Place| {
            let mut place = **root;
            let mut init = None;
            for part in name.split('.') {
                let Some(held) = self.folder(place).and_then(|folder| folder.get(part)) else {
                    return false;
                };
                init = held.init;
                place.folder = held.folder.unwrap_or(u32::MAX);
            }
            init.is_some()
        };
        let roots = self.places.iter().filter(bears);
        roots.map(|root| root.root).collect()
    }

    /// Returns what `part` is in `place` (2.19): the package
    /// `part/__init__.py`, regular or one that extends its path; or else
    /// the module `part.py`; or else a folder under which a file stands;
    /// and none where the place holds none of them. With it stands the
    /// place of the part's own folder, under the same root.
    fn stands(&self, place: Place, part: &str) -> Option<Standing> {
        let held = self.folder(place)?.get(part)?;
        let stands = if let Some(init) = held.init {
            if self.extends.get(init).copied().unwrap_or_default() {
                Stands::Extends(init)
            } else {
                Stands::Regular(init)
            }
        } else if let Some(module) = held.module {
            Stands::Module(module)
        } else {
            held.folder.map(|_| Stands::Folder)?
        };
        let folder = held.folder.unwrap_or(u32::MAX);
        let root = place.root;
        Some((Place { folder, root }, stands))
    }
}
