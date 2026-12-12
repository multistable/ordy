// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine that builds the graph asked: from the working tree at a folder, read by a parser, to the profile of its graph and the answers of the questions.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use graph::{BuildError, Builder, Direction, Graph, Head, Snapshot, extends_its_path};
use ports::{
    Cache, Caches, Changes, Entry, Ignoring, NotATree, Parser, Projects, ReadThrough, Recordings,
    RecordingsError, Revisions, Stamp, Tree, TreeError, TreePath, WorkingTrees, read_through,
};

use super::asked::Asked;
use super::contracts::contracts;
use super::port::Engine;
use crate::build::{self, AsRead, Here, IgnoredAt, Layer, Linked, NotRead, Said, Threads};
use crate::check::{Judged, Unjudged};
use crate::compatible::{Checked, Unchecked};
use crate::impact::{Asking, Impacted, Unimpacted};
use crate::profile::Profile;
use crate::question::{
    self as questions, Chain, Members, Question, Read, Unanswered, Unasked, unanswered,
};

#[cfg(test)]
thread_local! {
    /// How many heads this thread's runs wrote from their base.
    static WRITTEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many heads this thread's runs wrote from their base, and
/// starts the count again.
#[cfg(test)]
pub(crate) fn written_heads() -> usize {
    WRITTEN.with(std::cell::Cell::take)
}

/// Holds what the engine reads the outside through: `trees`, which give the working tree at a folder, `parser`, which reads a file's bytes into its facts, `projects`, which reads a project's file into what it states of its roots, and `caches`, which give what an earlier run kept of a tree; and on how many `threads` a codebase's files are read, which the host gives, one where none is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outside<W, P, J, C> {
    /// What gives the working tree at a folder.
    pub trees: W,
    /// What reads a file's bytes into its facts.
    pub parser: P,
    /// What reads a project's file into what it states of its roots.
    pub projects: J,
    /// What gives the cache of a tree's place.
    pub caches: C,
    /// How many threads read a codebase's files at once.
    pub threads: Threads,
}

/// Answers each question by building the graph asked from the outside: the working tree at the folder asked of, read through its links, each file read by the parser or taken from what an earlier run of the tree's place kept, which this run keeps in its turn, each project's file read for what it states of its roots, the codebase linked under the roots given, or under those that its projects state or that are inferred from them where none is given, and the frozen graph's profile; or the graph that the last run of the tree's place kept, where the key of what linking reads is the one that it was kept under.
///
/// The host composes it from the adapters it chooses; a face holds it as
/// an [`Engine`] and never names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Building<W, P, J, C, R = NoRecordings> {
    outside: Outside<W, P, J, C>,
    recordings: R,
}

/// Reads no recording: what an engine reads recordings through until the
/// host gives it a reader, each file given as one that no file stands at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoRecordings;

impl Recordings for NoRecordings {
    fn stamp(&self, _: &Path) -> Option<Stamp> {
        None
    }

    fn read(&self, file: &Path) -> Result<impact::Recording, RecordingsError> {
        Err(RecordingsError::Absent {
            file: file.to_path_buf(),
        })
    }

    fn reader(&self) -> u32 {
        0
    }
}

impl<W, P, J, C> Building<W, P, J, C> {
    /// Returns the engine that reads the outside through `outside`, and no
    /// recording.
    #[must_use]
    pub const fn new(outside: Outside<W, P, J, C>) -> Self {
        Self {
            outside,
            recordings: NoRecordings,
        }
    }
}

impl<W, P, J, C, R> Building<W, P, J, C, R> {
    /// Returns the engine that reads a recording of a run through
    /// `recordings`, and the rest of the outside as this one does.
    #[must_use]
    pub fn recorded_by<S>(self, recordings: S) -> Building<W, P, J, C, S> {
        Building {
            outside: self.outside,
            recordings,
        }
    }

    /// Returns what the engine reads the outside through.
    pub(super) const fn outside(&self) -> &Outside<W, P, J, C> {
        &self.outside
    }

    /// Returns what the engine reads a recording through.
    pub(super) const fn recordings(&self) -> &R {
        &self.recordings
    }
}

/// Returns why the question of the graph under `folder` has no answer, when its tree was not read into a codebase as `refused` says: the tree's own refusal, or entries that are no tree's, named with the path that shows it as the tree writes a path.
fn not_read(folder: &str, refused: NotRead) -> Unanswered {
    let (path, twice) = match refused {
        NotRead::Tree(refused) => return unanswered(folder, refused),
        NotRead::NotATree(NotATree::Twice(path)) => (path, true),
        NotRead::NotATree(NotATree::Beneath(path)) => (path, false),
    };
    Unanswered::NotATree {
        folder: folder.to_owned(),
        path: path.to_string(),
        twice,
    }
}

/// Returns `entries`, those of the tree at `folder`, read through their links (1.33 of `docs/spec/graph.md`).
///
/// # Errors
///
/// Those of [`not_read`], where the entries are no tree's.
pub(super) fn through<'e>(
    folder: &str,
    entries: &'e [Entry],
) -> Result<ReadThrough<'e>, Unanswered> {
    read_through(entries).map_err(|error| not_read(folder, error.into()))
}

/// Returns why the question of the graph under `folder` has no answer, when what was read makes no graph for the reason `why`.
fn unbuilt(folder: &str, why: &impl ToString) -> Unanswered {
    Unanswered::Unbuilt {
        folder: folder.to_owned(),
        why: why.to_string(),
    }
}

/// Returns the graph of the codebase `read` from the files under `folder`, frozen, linked under the roots `given`, or under those that its projects state or that are inferred from them where none is given, with what the codebase says beside its facts and what linking found.
///
/// # Errors
///
/// [`Unanswered::Unbuilt`], when the codebase has no roots for a fault of
/// the engine's own, a root given that holds no file or a project's folder
/// found twice, neither of which a command line gives, or when what it
/// links makes no graph.
fn frozen(
    folder: &str,
    read: &AsRead,
    given: &[String],
    rules: &dyn Fn(&TreePath) -> Result<Option<Ignoring>, TreeError>,
) -> Result<(Snapshot, Said, Linked), Unanswered> {
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    let found = build::roots_found(&files, &read.projects, given)
        .map_err(|unfound| unbuilt(folder, &unfound))?;
    // Linking asks of each path once; the first refusal of the tree's is
    // the run's, once linking is done.
    let answers: RefCell<BTreeMap<String, Ignoring>> = RefCell::default();
    let failed: RefCell<Option<TreeError>> = RefCell::default();
    let ignored = |path: &str| {
        let Ok(asked) = TreePath::new(path.as_bytes().to_vec()) else {
            return false;
        };
        match rules(&asked) {
            Ok(Some(rule)) => {
                answers.borrow_mut().insert(path.to_owned(), rule);
                true
            }
            Ok(None) => false,
            Err(error) => {
                failed.borrow_mut().get_or_insert(error);
                false
            }
        }
    };
    let builder = build::linked(read, &found, &ignored).map_err(|twice| unbuilt(folder, &twice))?;
    if let Some(error) = failed.into_inner() {
        return Err(not_read(folder, error.into()));
    }
    let answers = answers.into_inner();
    let ignored = builder.ignored().into_iter().filter_map(|each| {
        let by = answers.get(&each.at)?.clone();
        Some(IgnoredAt {
            file: each.file,
            name: each.name,
            loads: each.loads,
            at: each.at,
            by,
        })
    });
    let ignored = ignored.collect();
    let statements = builder.statements();
    let unresolved = builder.unresolved_calls();
    let mut paths = files;
    paths.sort_unstable();
    paths.dedup();
    // A codebase whose names asked the bytes do not count keeps none, and a change against it is linked whole.
    let extending: BTreeSet<String> = read
        .files
        .iter()
        .filter(|(path, facts)| path.ends_with("__init__.py") && extends_its_path(facts))
        .map(|(path, _)| path.clone())
        .collect();
    let layer = builder
        .asks_written(&paths)
        .map_or_default(|asks| Layer::of(&asks, &extending));
    let snapshot = opened(builder).map_err(|refused| unbuilt(folder, &refused))?;
    let linked = Linked {
        found,
        statements,
        ignored,
        layer,
    };
    Ok((snapshot, read.said(unresolved), linked))
}

/// Returns the profile of the codebase `read` from the files at `revision` under `folder`, as [`frozen`] links it, with no graph kept or taken: what the tests ask of a codebase that no tree gives.
///
/// # Errors
///
/// Those of [`frozen`].
#[cfg(test)]
pub(super) fn answered(
    folder: &str,
    read: &AsRead,
    given: &[String],
    revision: ports::Revision,
) -> Result<crate::profile::Profile, Unanswered> {
    let (snapshot, said, linked) = frozen(folder, read, given, &|_| Ok(None))?;
    Ok(build::profiled(&snapshot, &said, &linked, revision))
}

/// Returns the graph that `builder` holds, frozen and opened to be asked:
/// the one place where a graph is opened, so that a graph kept between
/// questions changes this alone.
///
/// # Errors
///
/// The [`BuildError`] of a content that makes no graph.
fn opened(builder: Builder) -> Result<Snapshot, BuildError> {
    builder.freeze()
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the cache of the facts of `tree`, standing at `place`: that of the fixed revisions of its repository, where a history holds its files, else that of its place.
    fn cache_of(&self, tree: &impl Tree, place: &ports::Place) -> Option<C::Cache> {
        let (caches, extractor) = (&self.outside.caches, self.outside.parser.extractor());
        match tree.files_id() {
            Some(_) => caches.of_revisions(&place.repository, extractor),
            None => caches.at(place, extractor),
        }
    }

    /// Returns the entries that `tree` lists, given the memory of its folders that the last run of its place kept, where the tree is no fixed revision's, and keeping the memory of this listing where a folder was read anew: what the write did changes no answer.
    ///
    /// # Errors
    ///
    /// The tree's refusal.
    fn listed_of(&self, tree: &impl Tree) -> Result<Vec<Entry>, TreeError> {
        let (caches, extractor) = (&self.outside.caches, self.outside.parser.extractor());
        let begun = caches.begun();
        let place = tree.place().filter(|_| tree.files_id().is_none());
        if let Some(memory) = place
            .as_ref()
            .and_then(|place| caches.folders(place, extractor))
        {
            tree.recall(&memory, begun);
        }
        let entries = tree.entries()?;
        if let (Some(place), Some(memory)) = (&place, tree.memory(begun)) {
            let _ = caches.keep_folders(place, extractor, &memory);
        }
        Ok(entries)
    }

    /// Returns the graph of the tree `tree`, the working tree at `folder` or a fixed revision of the repository there, listed with the memory of its folders that the last run of its place kept and keeping its own, linked under the roots `given`, or under those that its projects state or that are inferred from them where none is given, with what its codebase says beside its facts and what linking found: the graph that the last run of the tree's place kept, where the key of what linking reads is the one that it was kept under, or that a run kept of a fixed revision that holds the same files under the same context; else the codebase read, each file by the parser or taken from what an earlier run of the place, or of a fixed revision of its repository, kept, which this run keeps in its turn, linked and frozen, and kept with its key for the next run. The one step that a profile and every question share.
    ///
    /// # Errors
    ///
    /// Those of [`not_read`], when the tree is not read into a codebase,
    /// and [`Unanswered::Unbuilt`], when the codebase has no roots for a
    /// fault of the engine's own, a root given that holds no file or a
    /// project's folder found twice, neither of which a command line
    /// gives, or when what it links makes no graph.
    pub(super) fn built<T: Tree + Sync>(
        &self,
        folder: &str,
        tree: &T,
        given: &[String],
    ) -> Result<(Snapshot, Said, Linked), Unanswered> {
        let entries = self.entries_of(folder, tree)?;
        let through = through(folder, &entries)?;
        self.built_through(folder, tree, (&entries, &through), given)
    }

    /// Returns the entries that `tree`, the tree at `folder`, lists, as
    /// [`Building::built`] lists them.
    ///
    /// # Errors
    ///
    /// Those of [`not_read`], with the tree's refusal.
    pub(super) fn entries_of(
        &self,
        folder: &str,
        tree: &impl Tree,
    ) -> Result<Vec<Entry>, Unanswered> {
        self.listed_of(tree)
            .map_err(|error| not_read(folder, error.into()))
    }

    /// Returns the graph of [`Building::built`] of the tree `tree`, whose
    /// entries are `entries`, read through their links as `through`.
    ///
    /// # Errors
    ///
    /// Those of [`Building::built`], save those of its listing.
    pub(super) fn built_through<T: Tree + Sync>(
        &self,
        folder: &str,
        tree: &T,
        (entries, through): (&[Entry], &ReadThrough<'_>),
        given: &[String],
    ) -> Result<(Snapshot, Said, Linked), Unanswered> {
        self.built_or_written(folder, tree, (entries, through), given, None)
    }

    /// Returns the graph of [`Building::built_through`], where no graph is
    /// taken of the tree: written from `from_base`, a base and the change
    /// from it, where it is given and the base's layer of names answers the
    /// change, as [`build::overlaid`] writes it, and not kept; else linked
    /// whole, as [`Building::built_through`] links it.
    ///
    /// # Errors
    ///
    /// Those of [`Building::built`], save those of its listing.
    pub(super) fn built_or_written<T: Tree + Sync>(
        &self,
        folder: &str,
        tree: &T,
        (entries, through): (&[Entry], &ReadThrough<'_>),
        given: &[String],
        from_base: Option<(&build::Base<'_>, &Changes)>,
    ) -> Result<(Snapshot, Said, Linked), Unanswered> {
        let outside = &self.outside;
        let refused = |refused: NotRead| not_read(folder, refused);
        let (place, files) = (tree.place(), tree.files_id());
        let listed = build::listed(through);
        let context = build::context(outside.parser.extractor(), outside.projects.reader(), given);
        let here = place.as_ref().map(|place| Here {
            place,
            files: files.as_deref(),
            context: &context,
            tree,
            entries,
            listed: &listed,
            threads: outside.threads,
        });
        let taken = here
            .as_ref()
            .map(|here| build::taken(&outside.caches, here));
        // A graph not taken leaves what was read for its key, so that no file is read twice.
        let hashed = match taken {
            Some(Err(hashed)) => hashed,
            None => build::Read::new(),
            Some(Ok(taken)) => {
                let said = listed.said(
                    taken.projects,
                    taken.unread,
                    (taken.installers, taken.unresolved),
                    taken.contents,
                );
                let files: Vec<&str> = said
                    .bytes_of
                    .iter()
                    .map(|(path, _)| path.as_str())
                    .collect();
                let found = build::roots_found(&files, &said.projects, given)
                    .map_err(|unfound| unbuilt(folder, &unfound))?;
                let linked = Linked {
                    found,
                    statements: taken.statements,
                    ignored: taken.ignored,
                    layer: taken.layer,
                };
                return Ok((taken.snapshot, said, linked));
            }
        };
        let cache = place.as_ref().and_then(|place| self.cache_of(tree, place));
        let (parser, projects) = (&outside.parser, &outside.projects);
        if let Some((base, changes)) = from_base {
            let reading = (parser, cache.as_ref(), outside.threads);
            if let Ok(head) = build::overlaid((tree, &listed), base, changes, reading, given) {
                // What the write did changes no answer; a head written so is never kept.
                let _ = cache.map(Cache::write);
                #[cfg(test)]
                WRITTEN.with(|written| written.set(written.get() + 1));
                return Ok(head);
            }
        }
        let read = build::read_listed(
            &listed,
            through,
            tree,
            parser,
            projects,
            outside.threads,
            (cache.as_ref(), hashed),
        )
        .map_err(refused)?;
        // What the write did, written, unchanged or not written and why, is the run's record's, which no command writes yet: the answer is the same whatever it did. It is written before linking, so that the cache's bytes are let go before linking's peak.
        let _ = cache.map(Cache::write);
        let (snapshot, said, linked) = frozen(folder, &read, given, &|path| tree.ignored(path))?;
        if let Some(here) = &here {
            // What the write did changes no answer, as for the cache of the facts.
            let built = (
                &linked.statements,
                linked.ignored.as_slice(),
                &linked.layer,
                &snapshot,
            );
            let _ = build::keep(&outside.caches, here, (&read, &said), built);
        }
        Ok((snapshot, said, linked))
    }

    /// Returns the graph that `question` asks of, frozen, and the question
    /// read: its point first, then the working tree of the repository that
    /// holds the folder that `asked` names, then its parts read from the
    /// folder's path from that tree's top, then the graph built.
    fn asked_of(&self, asked: &Asked, question: &Question) -> Result<(Snapshot, Read), Unasked> {
        let folder = asked.folder();
        questions::point(question)?;
        let (tree, home) = self
            .outside
            .trees
            .holding(Path::new(folder))
            .map_err(|refused| unanswered(folder, refused))?;
        let empty = opened(Builder::default()).map_err(|refused| unbuilt(folder, &refused))?;
        let words = Read::of(question, &home, &Graph::of(&empty))?;
        let (snapshot, _, _) = self.built(folder, &tree, asked.roots())?;
        Ok((snapshot, words))
    }

    /// Returns what `reach` or `dependents` answers, as `direction` says.
    fn reached(
        &self,
        asked: &Asked,
        question: &Question,
        direction: Direction,
    ) -> Result<Members, Unasked> {
        let (snapshot, words) = self.asked_of(asked, question)?;
        questions::reached(&Graph::of(&snapshot), &words, direction)
    }
}

impl<W, P, J, C, R> Engine for Building<W, P, J, C, R>
where
    W: WorkingTrees + Send + Sync,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Send + Sync,
    J: Projects + Send + Sync,
    C: Caches + Send + Sync,
    R: Recordings + Send + Sync,
{
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered> {
        let folder = asked.folder();
        let refused = |refused| unanswered(folder, refused);
        let trees = &self.outside.trees;
        if let Some(name) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(refused)?;
            let tree = history.tree(name).map_err(refused)?;
            let (snapshot, said, linked) = self.built(folder, &tree, asked.roots())?;
            return Ok(build::profiled(&snapshot, &said, &linked, tree.revision()));
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(refused)?;
        let (snapshot, said, linked) = self.built(folder, &tree, asked.roots())?;
        Ok(build::profiled(&snapshot, &said, &linked, tree.revision()))
    }

    fn why(&self, asked: &Asked, question: &Question) -> Result<Chain, Unasked> {
        let (snapshot, words) = self.asked_of(asked, question)?;
        questions::why(&Graph::of(&snapshot), &words)
    }

    fn reach(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.reached(asked, question, Direction::Reach)
    }

    fn dependents(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.reached(asked, question, Direction::Dependents)
    }

    fn check(&self, asked: &Asked, file: Option<&str>) -> Result<Checked, Unchecked> {
        let folder = asked.folder();
        let tree = self
            .outside
            .trees
            .working_tree(Path::new(folder))
            .map_err(|refused| unanswered(folder, refused))?;
        // The file is read before the graph is built, as import-linter reads it, so that a check with no contracts builds nothing.
        let (file, options) = contracts(&tree, &self.outside.projects, folder, file)?;
        let (snapshot, _, linked) = self.built(folder, &tree, asked.roots())?;
        // The roots, in their order, stand for Python's path, on which grimp finds the root packages.
        let folders: Vec<String> = linked
            .found
            .roots()
            .into_iter()
            .map(|root| root.folder)
            .collect();
        let graph = Graph::<Head>::of(&snapshot);
        let report =
            compat::check(&graph, &folders, &options).map_err(|why| Unchecked::Unread {
                file: file.clone(),
                why,
            })?;
        Ok(Checked { file, report })
    }

    fn judge(&self, asked: &Asked, base: Option<&str>) -> Result<Judged, Unjudged> {
        self.judged(asked, base)
    }

    fn impact(&self, asked: &Asked, asking: &Asking<'_>) -> Result<Impacted, Unimpacted> {
        self.impacted(asked, asking)
    }
}
