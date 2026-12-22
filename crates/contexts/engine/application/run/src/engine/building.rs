// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine that builds the graph asked: from the working tree at a folder, read by a parser, to the profile of its graph and the answers of the questions.

use std::path::Path;

use graph::{Builder, Direction, Graph, Snapshot};
use ports::{
    Cache, Caches, Changes, Entry, NotATree, Parser, Projects, ReadThrough, RecordingFile,
    Recordings, RecordingsError, Revisions, Stamp, Tree, TreeError, WorkingTrees, read_through,
};

use super::asked::Asked;
use super::frozen::{again, frozen, opened};
use super::heads::Heads;
use super::port::Engine;
use crate::build::{self, Here, Linked, NotRead, Pool, Readers, Reads, Said, Threads};
use crate::check::{Judged, Named, Unjudged};
use crate::compatible::{Checked, Unchecked};
use crate::drafted::Draft;
use crate::flat::{Frozen, Unfrozen};
use crate::impact::{Asking, Impacting};
use crate::migrated::{Migrated, Text, Unmigrated};
use crate::profile::Profile;
use crate::question::{
    self as questions, Chain, Counted, Members, Question, Read, Unanswered, Unasked, unanswered,
};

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
    pub(super) heads: Heads,
    readers: Pool,
    /// The files whose declarations every check judges, in place of those
    /// of the trees it reads; none where each tree's own are judged.
    pub(super) declaring: Option<Vec<Text>>,
}

/// Reads no recording: what an engine reads recordings through until the
/// host gives it a reader, each file given as one that no file stands at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoRecordings;

impl Recordings for NoRecordings {
    fn stamp(&self, _: &Path) -> Option<Stamp> {
        None
    }

    fn read(&self, file: &Path) -> Result<RecordingFile, RecordingsError> {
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
    pub fn new(outside: Outside<W, P, J, C>) -> Self {
        Self {
            outside,
            recordings: NoRecordings,
            heads: Heads::default(),
            readers: Pool::default(),
            declaring: None,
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
            heads: self.heads,
            readers: self.readers,
            declaring: self.declaring,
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

/// Returns why the question of the graph under `folder` has no answer, when its tree was not read into a codebase as `refused` says: the tree's own refusal; entries that are no tree's, named with the path that shows it as the tree writes a path; or no thread given to read the files on, unreadable in the system's words.
pub(super) fn not_read(folder: &str, refused: NotRead) -> Unanswered {
    let (path, twice) = match refused {
        NotRead::Tree(refused) => return unanswered(folder, refused),
        NotRead::NoReader(refused) => {
            return Unanswered::Unreadable {
                folder: folder.to_owned(),
                why: refused.to_string(),
            };
        }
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
pub(super) fn unbuilt(folder: &str, why: &impl ToString) -> Unanswered {
    Unanswered::Unbuilt {
        folder: folder.to_owned(),
        why: why.to_string(),
    }
}

/// Returns `question`, asked from `folder`, read with its relative paths
/// from `home`, the folder's path from the top.
///
/// # Errors
///
/// Those of [`Read::of`]; and [`Unanswered::Unbuilt`], where the graph of
/// nothing that a selector is first asked of cannot be made, a fault of the
/// engine's own.
fn read(folder: &str, question: &Question, home: &str) -> Result<Read, Unasked> {
    let empty = opened(Builder::default()).map_err(|refused| unbuilt(folder, &refused))?;
    Read::of(question, home, &Graph::of(&empty))
}

/// Returns the graph `taken`, taken from where the last run of the tree's place kept it, with what the codebase listed as `listed` says beside its facts, as `taken` keeps it, and what linking found, its roots found anew under the roots `given`.
///
/// # Errors
///
/// [`Unanswered::Unbuilt`], when the codebase has no roots for a fault of the engine's own, as [`frozen`] says.
fn taken_as_built(
    folder: &str,
    listed: &build::Listed<'_>,
    taken: build::Taken,
    given: &[String],
) -> Result<(Snapshot, Said, Linked), Unanswered> {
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
    Ok((taken.snapshot, said, linked))
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the engine's readers, which its builds read files on at once: as many as its threads, each with the stack that its parser states, the same at every build, and asked of the system the first time that a step has files to read.
    pub(super) fn readers(&self) -> &Readers {
        let outside = &self.outside;
        self.readers
            .readers(outside.threads, outside.parser.stack())
    }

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
        let listed = (entries, through);
        self.built_reading(folder, tree, listed, (given, Reads::Every), from_base)
    }

    /// Returns the graph of [`Building::built_or_written`], the facts of
    /// the files that `reads` holds read alone, every other file standing
    /// with facts that say nothing; kept and taken under a key that names
    /// `reads`, so that a graph of a part is never taken for the whole, nor
    /// the whole for a part.
    ///
    /// # Errors
    ///
    /// Those of [`Building::built`], save those of its listing.
    pub(super) fn built_reading<T: Tree + Sync>(
        &self,
        folder: &str,
        tree: &T,
        (entries, through): (&[Entry], &ReadThrough<'_>),
        (given, reads): (&[String], Reads<'_>),
        from_base: Option<(&build::Base<'_>, &Changes)>,
    ) -> Result<(Snapshot, Said, Linked), Unanswered> {
        let (outside, readers) = (&self.outside, self.readers());
        let refused = |refused: NotRead| not_read(folder, refused);
        let (place, files) = (tree.place(), tree.files_id());
        let listed = build::listed(through).reading(reads);
        let (extractor, reader) = (outside.parser.extractor(), outside.projects.reader());
        let context = build::context_reading(extractor, reader, given, reads);
        let here = place.as_ref().map(|place| Here {
            place,
            files: files.as_deref(),
            context: &context,
            tree,
            entries,
            listed: &listed,
            readers,
        });
        let taken = here
            .as_ref()
            .map(|here| build::taken(&outside.caches, here));
        // A graph not taken leaves what was read for its key, so that no file is read twice, and the record kept where its key differs.
        let missed = match taken {
            Some(Err(missed)) => missed,
            None => build::Missed::new(),
            Some(Ok(taken)) => {
                if from_base.is_some() {
                    self.had("taken");
                }
                return taken_as_built(folder, &listed, taken, given);
            }
        };
        let cache = place.as_ref().and_then(|place| self.cache_of(tree, place));
        let (parser, projects) = (&outside.parser, &outside.projects);
        if let Some(from_base) = from_base {
            let head = (tree, &listed, through);
            let written = self.written_from(head, from_base, (cache.as_ref(), readers), given);
            if let Some(head) = written {
                // What the write did changes no answer; a head written so is never kept.
                let _ = cache.map(Cache::write);
                return Ok(head);
            }
        }
        let read = build::read_listed(
            &listed,
            through,
            tree,
            parser,
            projects,
            readers,
            (cache.as_ref(), missed.read),
        )
        .map_err(refused)?;
        // The last graph is taken again where linking reads the codebase alike, as the facts that the cache kept for the last content ids say: asked before the cache is written, which drops them.
        let alike = missed.last.and_then(|last| {
            let (here, cache) = (here.as_ref()?, cache.as_ref()?);
            build::alike(*last, here, &read, (cache, parser.extractor()))
        });
        // What the write did, written, unchanged or not written and why, is the run's record's, which no command writes yet: the answer is the same whatever it did. It is written before linking, so that the cache's bytes are let go before linking's peak.
        let _ = cache.map(|cache| reads.written(cache));
        let (snapshot, said, linked) = if let Some(alike) = alike {
            again(folder, &read, given, alike)?
        } else {
            let linked = frozen(folder, &read, given, &|path| tree.ignored(path), readers)?;
            #[cfg(test)]
            super::heads::saw_linked(linked.0.as_bytes());
            linked
        };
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
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the graph that `question` asks of, frozen, and the question
    /// read: its point first, then the working tree of the repository that
    /// holds the folder that `asked` names, or, where `asked` names a
    /// revision, the history of that repository and the revision's tree,
    /// then its parts read from the folder's path from the top, then the
    /// graph built.
    fn asked_of(&self, asked: &Asked, question: &Question) -> Result<(Snapshot, Read), Unasked> {
        let folder = asked.folder();
        questions::point(question)?;
        let refused = |refused| unanswered(folder, refused);
        let trees = &self.outside.trees;
        if let Some(name) = asked.revision() {
            let (history, home) = trees.history_holding(Path::new(folder)).map_err(refused)?;
            let tree = history.tree(name).map_err(refused)?;
            let words = read(folder, question, &home)?.of_revision(&tree.revision());
            let (snapshot, _, _) = self.built(folder, &tree, asked.roots())?;
            return Ok((snapshot, words));
        }
        let (tree, home) = trees.holding(Path::new(folder)).map_err(refused)?;
        let words = read(folder, question, &home)?;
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
        questions::reached(&Graph::of(&snapshot), &words, direction, Counted::FIRST)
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
    fn snapshot(&self, asked: &Asked) -> Result<(Profile, Vec<u8>), Unanswered> {
        let folder = asked.folder();
        let refused = |refused| unanswered(folder, refused);
        let trees = &self.outside.trees;
        if let Some(name) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(refused)?;
            let tree = history.tree(name).map_err(refused)?;
            let (snapshot, said, linked) = self.built(folder, &tree, asked.roots())?;
            let profile = build::profiled(&snapshot, &said, &linked, tree.revision());
            return Ok((profile, snapshot.into_bytes()));
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(refused)?;
        let (snapshot, said, linked) = self.built(folder, &tree, asked.roots())?;
        let profile = build::profiled(&snapshot, &said, &linked, tree.revision());
        Ok((profile, snapshot.into_bytes()))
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
        self.compatible(asked, file)
    }

    fn migrate(&self, asked: &Asked, file: Option<&str>) -> Result<Migrated, Unmigrated> {
        self.migrated(asked, file)
    }

    fn freeze(&self, asked: &Asked, out: &str) -> Result<Frozen, Unfrozen> {
        self.frozen(asked, out)
    }

    fn draft(&self, asked: &Asked) -> Result<Draft, Unmigrated> {
        self.drafted(asked)
    }

    fn judge(&self, asked: &Asked, base: Option<&str>, named: Named) -> Result<Judged, Unjudged> {
        self.judged(asked, base, named)
    }

    fn impacting(&self, asked: &Asked, asking: &Asking<'_>) -> Impacting {
        self.impacted(asked, asking)
    }
}
