// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository's own policy of selection, as data: which tests are chosen among, the ceiling, how long a recording stays fresh, the default groups declined, and the entries that give a ground, owe tests or explain a path, each with its `why`; and what it adds to a change, which never takes anything away (section 7 of `docs/spec/impact.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Certainty, Direction, Graph, Head, Selector, Set, Signs};

use crate::grounds::Group;
use crate::walk::followed;

/// The changed paths that an entry is read against: paths, folders or
/// globs, each a selector that is a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths(pub Vec<Selector>);

impl Paths {
    /// Returns whether one of the paths names `path`, a path from the
    /// repository's top: its own, or one under a folder that it names.
    #[must_use]
    pub fn hold(&self, path: &str) -> bool {
        self.0
            .iter()
            .any(|selector| selector.names_path(path).unwrap_or(false))
    }
}

/// An entry that holds some changed paths, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declared {
    /// The changed paths that it holds.
    pub change: Paths,
    /// Why, in the adopter's words.
    pub why: String,
}

/// An entry that owes some tests, on a change that touches one of its
/// paths or on every change where it names none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owes {
    /// The changed paths that it is owed on, or none for every change.
    pub change: Option<Paths>,
    /// The tests that it owes.
    pub tests: Selector,
    /// Why, in the adopter's words.
    pub why: String,
}

impl Owes {
    /// Returns whether the entry's `tests` names a test module of `head`.
    #[must_use]
    pub fn names_a_test(&self, head: &Graph<'_, Head>) -> bool {
        !tests(&self.tests, head).is_empty()
    }
}

/// What a changed path that an entry of `stands_for` holds stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    /// Its nearest package: the tests that reach the `__init__.py` of the
    /// nearest folder above it that holds one.
    Package,
    /// The tests beneath the folder that stands so many folders above it,
    /// `1` its own folder.
    Folder(usize),
}

/// An entry that lets a changed path stand for some tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandsFor {
    /// The changed paths that it holds.
    pub change: Paths,
    /// What each stands for.
    pub stands: Stand,
    /// Why, in the adopter's words.
    pub why: String,
}

/// A repository's policy of selection: each part where it is stated.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    /// The tests chosen among, where they are not every test of the head.
    pub suite: Option<Selector>,
    /// The share of the suite past which a selection is everything, as a
    /// fraction, where it is not one half.
    pub ceiling: Option<(usize, usize)>,
    /// How long after a recording's commit a base's commit may be made for
    /// the recording to be fresh, in seconds, where it is not 72 hours.
    pub fresh_for: Option<i64>,
    /// The recording's file, where no option names one.
    pub recording: Option<String>,
    /// The groups of the default inputs that the repository states itself.
    pub decline: BTreeSet<Group>,
    /// Each entry whose paths run every test.
    pub everything: Vec<Declared>,
    /// Each entry that owes tests.
    pub owes: Vec<Owes>,
    /// Each entry that lets a path stand for tests.
    pub stands_for: Vec<StandsFor>,
    /// Each entry whose paths no test uses.
    pub inert: Vec<Declared>,
}

/// What a policy adds to a change: tests owed, each with the `why` of the
/// first entry that owes it; changed paths that an entry explains; and
/// changed paths that an entry of `everything` holds, with its `why`. It
/// holds additions alone, so that a stage of policy returns at least what
/// it was given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Staged {
    /// Each test that an entry owes, by its path, with the first entry's
    /// `why`, in the order of the paths.
    pub tests: BTreeMap<String, String>,
    /// Each changed path that an entry explains, in the order of the paths.
    pub explained: BTreeSet<String>,
    /// Each changed path that an entry of `everything` holds, with its
    /// `why`, in the order of the paths, the first entry's.
    pub everything: BTreeMap<String, String>,
}

impl Policy {
    /// Returns whether the policy declines the default inputs of `group`.
    #[must_use]
    pub fn declines(&self, group: Group) -> bool {
        self.decline.contains(&group)
    }

    /// Returns the paths of the head's test modules that the policy
    /// chooses among, in the order of the paths: every one where it states
    /// no `suite`. The selector is asked once.
    #[must_use]
    pub fn suite_of(&self, head: &Graph<'_, Head>) -> BTreeSet<String> {
        let named = self.suite.as_ref().map(|suite| named(suite, head));
        let chosen = crate::change::tests(head)
            .filter(|(file, _)| named.as_ref().is_none_or(|named| named.contains(file)));
        chosen.map(|(_, path)| path.to_owned()).collect()
    }

    /// Returns what the policy adds to a change of `head` that touches
    /// `changed`, every path that it touches against any base, the tests
    /// chosen among being `suite`: each entry of `everything`, `owes`,
    /// `stands_for` and `inert` read against the changed paths, an `owes`
    /// with no paths on every change. An entry of `owes` or `stands_for`
    /// explains a path only where it owes a test of `suite` for it; each
    /// package or folder that a path stands for is walked once.
    #[must_use]
    pub fn staged(
        &self,
        head: &Graph<'_, Head>,
        changed: &BTreeSet<String>,
        suite: &BTreeSet<String>,
    ) -> Staged {
        let mut staged = Staged::default();
        let holding = |paths: &Paths| -> Vec<String> {
            changed
                .iter()
                .filter(|path| paths.hold(path))
                .cloned()
                .collect()
        };
        let chosen = |owed: &[String]| owed.iter().any(|test| suite.contains(test));
        for entry in &self.everything {
            for path in holding(&entry.change) {
                staged
                    .everything
                    .entry(path)
                    .or_insert_with(|| entry.why.clone());
            }
        }
        for entry in &self.inert {
            staged.explained.extend(holding(&entry.change));
        }
        for entry in &self.owes {
            let matched = entry.change.as_ref().map(holding);
            if matched.as_ref().is_some_and(Vec::is_empty) {
                continue;
            }
            let owed = tests(&entry.tests, head);
            if chosen(&owed) {
                staged.explained.extend(matched.unwrap_or_default());
            }
            owe(&mut staged, owed, &entry.why);
        }
        let mut walked: BTreeMap<Stood, Vec<String>> = BTreeMap::new();
        for entry in &self.stands_for {
            for path in holding(&entry.change) {
                let Some(stood) = stand_of(entry.stands, &path, head) else {
                    continue;
                };
                let owed = walked
                    .entry(stood)
                    .or_insert_with_key(|stood| tests_of(stood, head))
                    .clone();
                if chosen(&owed) {
                    staged.explained.insert(path);
                }
                owe(&mut staged, owed, &entry.why);
            }
        }
        staged
    }
}

/// What a changed path stands for: a folder, by its path, or a package, by
/// its `__init__.py`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stood {
    /// The tests beneath the folder at this path, the top where it is empty.
    Folder(String),
    /// The tests that reach this `__init__.py`.
    Package(graph::FileId<Head>),
}

/// Holds that `staged` owes each of `tests`, by `why` where no entry before
/// owes it.
fn owe(staged: &mut Staged, tests: Vec<String>, why: &str) {
    for test in tests {
        staged.tests.entry(test).or_insert_with(|| why.to_owned());
    }
}

/// Returns the files of `head` that `selector` names, read as a selector
/// outside a rule is (3.9 of `docs/spec/selector.md`); none where it names
/// the member in hand, which no policy has.
fn named(selector: &Selector, head: &Graph<'_, Head>) -> BTreeSet<graph::FileId<Head>> {
    let followed = followed();
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &followed,
    };
    selector
        .set(head, signs, None)
        .map_or_else(|_| BTreeSet::new(), |set| set.files(head).collect())
}

/// Returns the paths of the test modules of `head` that `selector` names.
fn tests(selector: &Selector, head: &Graph<'_, Head>) -> Vec<String> {
    let files = named(selector, head).into_iter();
    files
        .filter_map(|file| head.path(file))
        .filter(|path| graph::test_module(path))
        .map(str::to_owned)
        .collect()
}

/// Returns what the changed path `path` stands for on `head`, as `stands`
/// says; none where it stands for no folder: no package holds it, or it
/// climbs above the top.
fn stand_of(stands: Stand, path: &str, head: &Graph<'_, Head>) -> Option<Stood> {
    let folders: Vec<&str> = path.split('/').collect();
    let above = folders.len().saturating_sub(1);
    match stands {
        Stand::Folder(up) => {
            let kept = above.checked_sub(up.saturating_sub(1))?;
            Some(Stood::Folder(folders.get(..kept)?.join("/")))
        }
        Stand::Package => (1..=above).rev().find_map(|kept| {
            let folder = folders.get(..kept)?.join("/");
            head.file(&format!("{folder}/__init__.py"))
                .map(Stood::Package)
        }),
    }
}

/// Returns the paths of the test modules of `head` that `stood` stands for:
/// those beneath a folder, or those that reach a package's `__init__.py`.
fn tests_of(stood: &Stood, head: &Graph<'_, Head>) -> Vec<String> {
    match stood {
        Stood::Folder(folder) => {
            let beneath =
                |test: &&str| folder.is_empty() || test.starts_with(&format!("{folder}/"));
            let suite = crate::change::tests(head).map(|(_, test)| test);
            suite.filter(beneath).map(str::to_owned).collect()
        }
        Stood::Package(package) => {
            let none = Set::of_files([], []);
            let from = Set::of_files([*package], []);
            let reached = head.reached(&from, &followed(), &none, Direction::Dependents);
            let found = reached
                .files
                .into_iter()
                .filter_map(|(file, _)| head.path(file));
            found
                .filter(|test| graph::test_module(test))
                .map(str::to_owned)
                .collect()
        }
    }
}
