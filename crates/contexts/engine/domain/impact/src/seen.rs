// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a recording shows that a change touches: which uses of each touched path the change touches, by whom, and the edges of the mechanism `recorded` that they join to the walk.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Base, Certainty, Direction, FileId, Graph, Head, Set};

use crate::change::tests;
use crate::recording::{Actor, Recording, Use, Used};
use crate::walk::followed;

/// The path under which a recording holds the uses of an actor that listed
/// every path at once.
const WHOLE: &str = "**";

/// The path of the top folder, as a recording writes it.
const TOP: &str = ".";

/// How a change touches a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Touch {
    /// Both sides hold the path, with other bytes or as another kind of
    /// entry.
    Edited,
    /// The head holds the path and the base does not.
    Added,
    /// The base holds the path and the head does not.
    Removed,
}

/// The paths that a change touches, of every kind of file, each with how,
/// and the folders whose entries it touches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Touches {
    /// Each path that the change touches, with how.
    pub(crate) paths: BTreeMap<String, Touch>,
    /// Each folder whose entries the change touches, with the paths added or
    /// removed that touch them.
    pub(crate) folders: BTreeMap<String, BTreeSet<String>>,
    /// Each folder that one side lacks, so that the change adds it, where
    /// the base lacks it, or removes it, where the head does.
    pub(crate) lacked: BTreeMap<String, Touch>,
    /// Each path that the change touches that is no text, spelled as the
    /// tree escapes it, which no recording names and nothing explains.
    pub(crate) escaped: BTreeSet<String>,
    /// Each path at which one of the two trees holds another repository's
    /// tree, which no recording explains: it names the files beneath the
    /// path, and the change does not say which of them it touches.
    pub(crate) nested: BTreeSet<String>,
}

impl Touches {
    /// Returns the paths that a change touches as `paths` says, and the
    /// folders whose entries it touches: of a path added or removed, its
    /// folder, and each folder above it up to the first that the other side
    /// holds, as `held` says whether the side that lacks the path holds a
    /// folder; the top, `.`, both hold, and `held` is not asked of it. Each
    /// such folder but that first one the change adds or removes as it does
    /// the path.
    #[must_use]
    pub fn new(
        paths: impl IntoIterator<Item = (String, Touch)>,
        held: impl Fn(&str, Touch) -> bool,
    ) -> Self {
        let paths: BTreeMap<String, Touch> = paths.into_iter().collect();
        let mut folders: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut lacked: BTreeMap<String, Touch> = BTreeMap::new();
        for (path, touch) in &paths {
            if *touch == Touch::Edited {
                continue;
            }
            let mut at = path.as_str();
            loop {
                let folder = at.rsplit_once('/').map_or(TOP, |(folder, _)| folder);
                folders
                    .entry(folder.to_owned())
                    .or_default()
                    .insert(path.clone());
                if folder == TOP || held(folder, *touch) {
                    break;
                }
                lacked.insert(folder.to_owned(), *touch);
                at = folder;
            }
        }
        Self {
            paths,
            folders,
            lacked,
            escaped: BTreeSet::new(),
            nested: BTreeSet::new(),
        }
    }

    /// Returns the paths that `self` holds, with each path of `escaped`, one
    /// that the change touches and that is no text, spelled as the tree
    /// escapes it.
    #[must_use]
    pub fn with_escaped(mut self, escaped: impl IntoIterator<Item = String>) -> Self {
        self.escaped.extend(escaped);
        self
    }

    /// Returns the paths that `self` holds, where one of the two trees holds
    /// another repository's tree at each path of `nested`, so that no use
    /// that a recording shows explains one of them that the change touches.
    #[must_use]
    pub fn with_nested(mut self, nested: impl IntoIterator<Item = String>) -> Self {
        self.nested.extend(nested);
        self
    }

    /// Returns each path that the change touches, with how, in the order of
    /// the paths; a path that is no text apart.
    pub fn paths(&self) -> impl Iterator<Item = (&str, Touch)> {
        self.paths
            .iter()
            .map(|(path, touch)| (path.as_str(), *touch))
    }

    /// Returns how the change touches `path`, a path that is text; none
    /// where it does not touch it.
    #[must_use]
    pub fn touch(&self, path: &str) -> Option<Touch> {
        self.paths.get(path).copied()
    }

    /// Returns each path that the change touches that is no text, spelled as
    /// the tree escapes it, in the order of the spellings.
    pub fn escaped(&self) -> impl Iterator<Item = &str> {
        self.escaped.iter().map(String::as_str)
    }
}

/// The head's tests, each with its file on the base where the base holds it.
type Suite<'a> = [(&'a str, Option<FileId<Base>>)];

/// Returns whether a change that touches a path as `touch` touches its use
/// `used`, `opened` saying whether an actor opened or loaded the path:
/// opening and loading by its contents and its existence; checking by its
/// existence, and by its contents too where nobody opened or loaded the
/// path, as `path` says. Listing is touched by a folder's entries, and is
/// asked apart.
fn is_touched(touch: Touch, used: Use, path: &Used<'_>) -> bool {
    let opened = !path.of(Use::Opened).is_empty() || !path.of(Use::Loaded).is_empty();
    match used {
        Use::Opened | Use::Loaded => true,
        Use::Checked => !opened || !matches!(touch, Touch::Edited),
        Use::Listed => false,
    }
}

/// Who a recorded use joins to the walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum By {
    /// A file of the base, a test or a file of the codebase.
    File(FileId<Base>),
    /// A folder's tests, by the folder's place in [`Seen::folders`].
    Folder(usize),
}

/// What a recording shows of one change against one base: the edges that it
/// joins to the walk, the touched paths that the base holds no file at with
/// who used them, and what the run as a whole touched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    /// For each file of the base, who the recording shows loading it, or
    /// using it where the change touches the use: each an edge of the
    /// mechanism `recorded` into the file.
    pub(crate) into: BTreeMap<FileId<Base>, Vec<By>>,
    /// Each touched path, a folder that the change adds or removes among
    /// them, or folder whose entries are touched, that the base holds no
    /// file at, with who made a use of it that the change touches, and
    /// whether it is a list, of a folder or of every path, in the order of
    /// the paths.
    pub(crate) beyond: Vec<(String, Vec<By>, bool)>,
    /// For each folder actor, its path and the files of the base that are
    /// the head's tests beneath it.
    pub(crate) folders: Vec<(String, Vec<FileId<Base>>)>,
    /// Each touched path whose use by the run as a whole the change touches.
    pub(crate) ran: BTreeSet<String>,
    /// The files of the base that the run as a whole loaded.
    pub(crate) run_loads: Vec<FileId<Base>>,
    /// The path of each test of the head that the recording names as an
    /// actor.
    pub(crate) named: BTreeSet<String>,
    /// Each touched path that a touched use explains, one by an actor that
    /// owes a test, a list of the whole tree apart; none at which another
    /// repository's tree stands.
    pub(crate) explained: BTreeSet<String>,
    /// How many loads of a file of the base by a test or a folder that
    /// joins the walk no static edge explains, as [`Seen::unmodelled`]
    /// counts them.
    pub(crate) unmodelled: usize,
}

impl Seen {
    /// Returns what `recording` shows of the change that `touches` says,
    /// against the base `base` of the head `head`: each actor read as a file
    /// of the base, a folder as the head's tests beneath it that the base
    /// holds, and the run apart; an actor that the base does not hold joins
    /// nothing.
    pub(crate) fn of(
        recording: &Recording,
        touches: &Touches,
        (base, head): (&Graph<'_, Base>, &Graph<'_, Head>),
    ) -> Self {
        let suite: Vec<(&str, Option<FileId<Base>>)> = tests(head)
            .map(|(_, path)| (path, base.file(path)))
            .collect();
        let mut seen = Self::default();
        let actors = &recording.recorded().actors;
        let who: Vec<Option<Who>> = actors
            .iter()
            .map(|actor| seen.read(actor, (base, &suite)))
            .collect();
        let loads = seen.loaded(recording, base, &who);
        let reached = seen.reached(base, &suite, &loads);
        let who: Vec<Option<Who>> = who
            .into_iter()
            .zip(actors)
            .map(|(who, actor)| match (who, actor) {
                (Some(Who::By(By::File(file), _)), Actor::File(_)) => {
                    Some(Who::By(By::File(file), reached(file)))
                }
                (who, _) => who,
            })
            .collect();
        let who = |place: &u32| {
            let at = usize::try_from(*place).ok()?;
            who.get(at).copied().flatten()
        };
        let lacked = touches
            .lacked
            .iter()
            .map(|(path, touch)| (path.as_str(), *touch));
        for (path, touch) in touches.paths().chain(lacked) {
            let mut users: Vec<Who> = Vec::new();
            if let Some(used) = recording.used(path) {
                for used_as in [Use::Opened, Use::Checked] {
                    if is_touched(touch, used_as, &used) {
                        users.extend(used.of(used_as).iter().filter_map(who));
                    }
                }
                if base.file(path).is_none() {
                    users.extend(used.of(Use::Loaded).iter().filter_map(who));
                }
            }
            seen.joined((path, false), &users, base);
            if users.iter().any(Who::owes) {
                seen.explained.insert(path.to_owned());
            }
        }
        for (folder, paths) in &touches.folders {
            let listed = recording
                .used(folder)
                .map_or(&[][..], |used| used.of(Use::Listed));
            let users: Vec<Who> = listed.iter().filter_map(who).collect();
            seen.joined((folder, true), &users, base);
            if users.iter().any(Who::owes) {
                seen.explained.extend(paths.iter().cloned());
            }
        }
        if touches.paths().any(|(_, touch)| touch != Touch::Edited) {
            let listed = recording
                .used(WHOLE)
                .map_or(&[][..], |used| used.of(Use::Listed));
            let users: Vec<Who> = listed.iter().filter_map(who).collect();
            seen.joined((WHOLE, true), &users, base);
        }
        seen.explained.retain(|path| !touches.nested.contains(path));
        seen.beyond.sort_by(|(one, ..), (other, ..)| one.cmp(other));
        seen
    }

    /// Joins to the walk each load that `recording` shows of a file of
    /// `base`, by an actor that `who` reads, as an edge into the file; the
    /// run's apart, in [`Seen::run_loads`]. Counts those by a test or a
    /// folder that no static edge explains, and returns every load joined,
    /// with who made it.
    fn loaded(
        &mut self,
        recording: &Recording,
        base: &Graph<'_, Base>,
        who: &[Option<Who>],
    ) -> Vec<(By, FileId<Base>)> {
        let mut loads: Vec<(By, FileId<Base>)> = Vec::new();
        let mut counted: Vec<(By, FileId<Base>)> = Vec::new();
        for used in recording.paths() {
            let Some(to) = base.file(used.path) else {
                continue;
            };
            for place in used.of(Use::Loaded) {
                let at = usize::try_from(*place).ok();
                let actor = at.and_then(|at| recording.recorded().actors.get(at));
                match (at.and_then(|at| who.get(at).copied().flatten()), actor) {
                    (Some(Who::By(by, _)), Some(Actor::Test(_) | Actor::Folder(_))) => {
                        counted.push((by, to));
                        loads.push((by, to));
                    }
                    (Some(Who::By(by, _)), _) => loads.push((by, to)),
                    (Some(Who::Run), _) => self.run_loads.push(to),
                    (None, _) => {}
                }
            }
        }
        for (by, to) in &loads {
            self.into.entry(*to).or_default().push(*by);
        }
        self.unmodelled = self.unmodelled(&counted, base);
        loads
    }

    /// Returns whether a test of `suite`, the head's tests with their files
    /// on `base`, reaches a file of `base`: by every mechanism and hop word
    /// of the graph, by a load of `loads`, or by a chain of both, a load by a
    /// folder made by each test beneath it (2.9 of `docs/spec/impact.md`).
    fn reached(
        &self,
        base: &Graph<'_, Base>,
        suite: &Suite<'_>,
        loads: &[(By, FileId<Base>)],
    ) -> impl Fn(FileId<Base>) -> bool + use<> {
        let mut reaches = vec![false; base.files().len()];
        let mut from: BTreeSet<FileId<Base>> = suite.iter().filter_map(|(_, file)| *file).collect();
        let none = Set::of_files([], []);
        while !from.is_empty() {
            let asked = Set::of_files(from.iter().copied(), []);
            let found = base.reached(&asked, &followed(), &none, Direction::Reach);
            for file in from
                .iter()
                .copied()
                .chain(found.files.iter().map(|(file, _)| *file))
            {
                if let Some(slot) = reaches.get_mut(place(file)) {
                    *slot = true;
                }
            }
            let held = |file: &FileId<Base>| reaches.get(place(*file)).copied().unwrap_or(false);
            from = loads
                .iter()
                .filter(|(by, to)| !held(to) && self.files_of(by).iter().any(held))
                .map(|(_, to)| *to)
                .collect();
        }
        move |file| reaches.get(place(file)).copied().unwrap_or(false)
    }

    /// Returns the files of the base that `by` stands for: a file, or the
    /// tests beneath a folder that the base holds.
    pub(crate) fn files_of<'b>(&'b self, by: &'b By) -> &'b [FileId<Base>] {
        match by {
            By::File(file) => std::slice::from_ref(file),
            By::Folder(at) => self.folders.get(*at).map_or(&[][..], |(_, tests)| tests),
        }
    }

    /// Returns `actor` as the walk reads it, the head's tests being `suite`,
    /// each with its file on the base where the base holds it: none for a
    /// test that is no test of the head or that the base does not hold, or
    /// a file that the base does not hold; a folder is held in
    /// [`Seen::folders`], and a test in [`Seen::named`]. Whether a file owes
    /// a test is asked once every load is known, and is not said here.
    fn read(
        &mut self,
        actor: &Actor,
        (base, suite): (&Graph<'_, Base>, &Suite<'_>),
    ) -> Option<Who> {
        match actor {
            Actor::Run => Some(Who::Run),
            Actor::Test(path) => {
                let (_, file) = suite.iter().find(|(test, _)| test == path)?;
                self.named.insert(path.clone());
                Some(Who::By(By::File((*file)?), true))
            }
            Actor::File(path) => Some(Who::By(By::File(base.file(path)?), false)),
            Actor::Folder(folder) => {
                let beneath: Vec<&(&str, Option<FileId<Base>>)> = suite
                    .iter()
                    .filter(|(test, _)| {
                        let rest = test.strip_prefix(folder.as_str());
                        folder == TOP || rest.is_some_and(|rest| rest.starts_with('/'))
                    })
                    .collect();
                let tests = beneath.iter().filter_map(|(_, file)| *file).collect();
                self.folders.push((folder.clone(), tests));
                Some(Who::By(
                    By::Folder(self.folders.len() - 1),
                    !beneath.is_empty(),
                ))
            }
        }
    }

    /// Returns how many of `loads`, each a file of `base` that a test or a
    /// folder loaded as the recording shows, no static edge explains: no
    /// chain of edges of `base`, certain or possible, by the mechanisms and
    /// hop words that the walk follows, goes from the test, or from a test
    /// beneath the folder, to the file. A folder with no test beneath it
    /// explains none of its loads. The count widens nothing (section 4 of
    /// `docs/spec/impact.md`).
    fn unmodelled(&self, loads: &[(By, FileId<Base>)], base: &Graph<'_, Base>) -> usize {
        let loaded: BTreeSet<FileId<Base>> = loads.iter().map(|(_, to)| *to).collect();
        let loaded: Vec<FileId<Base>> = loaded.into_iter().collect();
        let columns: Vec<Set<Base>> = loaded
            .iter()
            .map(|file| Set::of_files([*file], []))
            .collect();
        let closure = base
            .view(Certainty::Possible, &followed())
            .closure(&columns);
        let explained = |(by, to): &&(By, FileId<Base>)| {
            let from = self.files_of(by);
            loaded
                .binary_search(to)
                .is_ok_and(|column| from.iter().any(|file| closure.reaches(*file, column)))
        };
        loads.iter().filter(|load| !explained(load)).count()
    }

    /// Joins to the walk a use of `path` that the change touches by each of
    /// `users`, `listed` whether it is a list: an edge into the file of the
    /// base at `path`, or a path that the base holds no file at; the run's
    /// apart.
    fn joined(&mut self, (path, listed): (&str, bool), users: &[Who], base: &Graph<'_, Base>) {
        let by: Vec<By> = users
            .iter()
            .filter_map(|user| match user {
                Who::By(by, _) => Some(*by),
                Who::Run => None,
            })
            .collect();
        if users.contains(&Who::Run) {
            self.ran.insert(path.to_owned());
        }
        if by.is_empty() {
            return;
        }
        match base.file(path) {
            Some(file) if !listed => self.into.entry(file).or_default().extend(by),
            Some(_) | None => self.beyond.push((path.to_owned(), by, listed)),
        }
    }
}

/// An actor as the walk reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// One who joins the walk, and whether a test of the head is owed by
    /// what it uses: a test of the head, a folder with a test beneath it, or
    /// a file that a test reaches.
    By(By, bool),
    /// The run as a whole, which owes every test.
    Run,
}

impl Who {
    /// Returns whether what the actor uses owes a test.
    const fn owes(&self) -> bool {
        match self {
            Self::By(_, owes) => *owes,
            Self::Run => true,
        }
    }
}

/// Returns the place of `file` in a list of its graph's files.
fn place(file: FileId<Base>) -> usize {
    usize::try_from(file.index()).unwrap_or(usize::MAX)
}
