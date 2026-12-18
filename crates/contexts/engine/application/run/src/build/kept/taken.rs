// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph taken from where the last run of its tree's place kept it, where the key is the same, and a graph kept for the next run.

use std::collections::BTreeMap;

use graph::{Snapshot, Statements, UnresolvedCall};
use ports::{Caches, Entry, GraphKey, Place, Stored, Tree, TreePath};

use super::key::{self, Found};
use super::record::{Layer, Record};
use crate::build::facts::Read;
use crate::build::link::IgnoredAt;
use crate::build::listed::{Listed, Said};
use crate::build::read::{AsRead, Stated};
use crate::build::readers::Readers;

/// Holds a graph taken from where it was kept: its snapshot, opened with every check, and what was kept beside it.
#[derive(Debug)]
pub(crate) struct Taken {
    /// The snapshot.
    pub(crate) snapshot: Snapshot,
    /// What the statements name outside the codebase, counted at link.
    pub(crate) statements: Statements,
    /// Each project's file, with what it states of its roots.
    pub(crate) projects: Vec<Stated>,
    /// The files not admitted and the capped ones.
    pub(crate) unread: (Vec<String>, Vec<String>),
    /// The files that install names.
    pub(crate) installers: Vec<String>,
    /// Each call whose name its file does not work out.
    pub(crate) unresolved: Vec<UnresolvedCall>,
    /// Each missing import whose file would stand at an ignored path.
    pub(crate) ignored: Vec<IgnoredAt>,
    /// The content id of each file that linking reads.
    pub(crate) contents: BTreeMap<TreePath, [u8; 32]>,
    /// The names that each file's lookups asked.
    pub(crate) layer: Layer,
}

/// Holds where a tree's graph is kept, and what the tree holds now: its place, the id of its files where a history holds them, the key's context, the tree, the entries that it lists, and what they list; and the readers that its files are read on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Here<'a, 't, T> {
    /// The tree's place.
    pub(crate) place: &'a Place,
    /// The id under which a history holds the tree's files, by which, with its place's repository, the graph of a fixed revision is kept; none for a tree that no history holds.
    pub(crate) files: Option<&'a str>,
    /// The context of the key that the graph is kept under.
    pub(crate) context: &'a GraphKey,
    /// The tree.
    pub(crate) tree: &'a T,
    /// The entries that the tree lists, in their order.
    pub(crate) entries: &'a [Entry],
    /// What those entries list: the files whose bytes linking reads.
    pub(crate) listed: &'a Listed<'t>,
    /// The readers that its files are read on.
    pub(crate) readers: &'a Readers,
}

/// Returns the graph that `caches` keep for the fixed revisions of the repository of `place` whose files a history holds under `files`, under `context`: the files and the context are every input of linking, so no file is read and no key is computed. None where none was kept, or where what was kept is no record, or its snapshot does not open.
fn taken_fixed(
    caches: &impl Caches,
    place: &Place,
    files: &str,
    context: &GraphKey,
) -> Option<Taken> {
    let record = Record::decode(caches.revision_graph(&place.repository, files, context)?)?;
    let snapshot = Snapshot::open(record.snapshot).ok()?;
    let contents = record
        .table
        .into_iter()
        .map(|row| Some((TreePath::new(row.path).ok()?, row.content)))
        .collect::<Option<_>>()?;
    Some(Taken {
        snapshot,
        statements: record.statements,
        projects: record.projects,
        unread: (record.not_admitted, record.capped),
        installers: record.installers,
        unresolved: record.unresolved,
        ignored: record.ignored,
        contents,
        layer: record.layer,
    })
}

/// Holds why no graph was taken: each file read for the key, with what it gave, so that a run that links anew reads no file twice; and the record that the last run of a tree that no history holds kept at its place, where its key is not the one that the tree gives now, from which [`alike`](super::alike) may take the graph again once the codebase is read.
#[derive(Debug)]
pub(crate) struct Missed<'t> {
    /// Each file read for the key, with what it gave.
    pub(crate) read: Read<'t>,
    /// The record that the last run kept, where its key differs.
    pub(crate) last: Option<Box<Record>>,
}

impl Missed<'_> {
    /// Returns what a run that read no file and kept no record misses.
    pub(crate) fn new() -> Self {
        Self {
            read: Read::new(),
            last: None,
        }
    }
}

/// Returns the graph that `caches` keep at `here`, where the key that the tree gives now is the key that it was kept under, or, for a fixed revision, where its files and the context are those that it was kept under; else each file read for the key, with what it gave, so that a run that links anew reads no file twice: none where no graph was kept or what was kept cannot be read, some where a file's bytes cannot be read, where the key differs or where the snapshot does not open; and the record kept, where the key differs. Where a file was read for its content id, for its stamp was not the one kept or not settled, the graph taken is kept again with the stamps that the tree gives now.
///
/// # Errors
///
/// [`Missed`], where no graph is taken.
pub(crate) fn taken<'t, T: Tree + Sync>(
    caches: &impl Caches,
    here: &Here<'_, 't, T>,
) -> Result<Taken, Missed<'t>> {
    let Here {
        place,
        files,
        context,
        tree,
        entries,
        listed,
        readers,
    } = *here;
    if let Some(files) = files {
        return taken_fixed(caches, place, files, context).ok_or_else(Missed::new);
    }
    let Some(record) = caches.graph(place, context).and_then(Record::decode) else {
        return Err(Missed::new());
    };
    let needed = listed.needed();
    let now = caches.begun();
    let projects = listed.projects();
    let Found { contents, read } = key::contents(tree, &record, &needed, &projects, now, readers);
    let Some(contents) = contents else {
        let last = Some(Box::new(record));
        return Err(Missed { read, last });
    };
    if key::key(context, entries, &contents, &tree.rules_read()) != record.key {
        let last = Some(Box::new(record));
        return Err(Missed { read, last });
    }
    let Record {
        key,
        table,
        statements,
        not_admitted,
        capped,
        installers,
        unresolved,
        projects,
        ignored,
        layer,
        snapshot,
        ..
    } = record;
    let Ok(snapshot) = Snapshot::open(snapshot) else {
        return Err(Missed { read, last: None });
    };
    let contents: BTreeMap<&TreePath, [u8; 32]> = contents.into_iter().collect();
    if !read.is_empty() {
        let again = Record {
            key,
            begun: now,
            table: key::table(tree, &needed, &contents).unwrap_or(table),
            statements: statements.clone(),
            not_admitted: not_admitted.clone(),
            capped: capped.clone(),
            installers: installers.clone(),
            unresolved: unresolved.clone(),
            projects: projects.clone(),
            ignored: ignored.clone(),
            layer: layer.clone(),
            snapshot: snapshot.as_bytes().to_vec(),
        };
        // What the write did changes no answer: a graph not kept again is taken again, its files read once more.
        let _ = caches.keep_graph(place, context, &again.encode());
    }
    Ok(Taken {
        snapshot,
        statements,
        projects,
        unread: (not_admitted, capped),
        installers,
        unresolved,
        ignored,
        contents: contents
            .into_iter()
            .map(|(path, content)| (path.clone(), content))
            .collect(),
        layer,
    })
}

/// Keeps at `here`, for the next run of the tree, or of a fixed revision that holds the same files, the graph `snapshot` that this run linked from `read`, with `said`, what the codebase says beside its facts, `statements`, what linking counted, `ignored`, the missing imports whose file would stand at an ignored path, and `layer`, the names that each file's lookups asked; and says what the write did.
pub(crate) fn keep<T: Tree>(
    caches: &impl Caches,
    here: &Here<'_, '_, T>,
    read: (&AsRead, &Said),
    built: (&Statements, &[IgnoredAt], &Layer, &Snapshot),
) -> Stored {
    let Here {
        place,
        files,
        context,
        tree,
        entries,
        listed,
        ..
    } = *here;
    let (read, said) = read;
    let (statements, ignored, layer, snapshot) = built;
    let needed = listed.needed();
    let contents: BTreeMap<&TreePath, [u8; 32]> = read
        .contents
        .iter()
        .map(|(path, content)| (path, *content.bytes()))
        .collect();
    let Some(table) = key::table(tree, &needed, &contents) else {
        return Stored::NotWritten("a file that linking read has no content id".to_owned());
    };
    let pairs: Vec<(&TreePath, [u8; 32])> = needed
        .iter()
        .zip(&table)
        .map(|(path, row)| (*path, row.content))
        .collect();
    let record = Record {
        key: key::key(context, entries, &pairs, &tree.rules_read()),
        begun: caches.begun(),
        table,
        statements: statements.clone(),
        not_admitted: said.not_admitted.clone(),
        capped: said.capped.clone(),
        installers: said.installers.clone(),
        unresolved: said.unresolved.clone(),
        projects: said.projects.clone(),
        ignored: ignored.to_vec(),
        layer: layer.clone(),
        snapshot: snapshot.as_bytes().to_vec(),
    };
    match files {
        Some(files) => {
            caches.keep_revision_graph(&place.repository, files, context, &record.encode())
        }
        None => caches.keep_graph(place, context, &record.encode()),
    }
}
