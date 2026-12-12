// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change owes, as the building engine answers them: the test asked about read, the head's tree and the history, the head's commit and the base, the graphs built, the paths that the change touches, and the recording read, with why it explains nothing where it does not (`docs/spec/impact.md`).

use std::collections::BTreeSet;
use std::path::Path;

use ::impact::{Policy, Ran, Recording, fresh};
use graph::{Alignment, Builder, Graph, Head, Selector};
use ports::{
    Caches, Entry, Parser, Projects, Recordings, Revisions, Stamp, Tool, Tree, WorkingTrees,
};

use super::asked::Asked;
use super::building::{Building, through};
use crate::check::{self, Configured, Unjudged};
use crate::impact::{self, Asking, Given, Impacted, Unimpacted, Unrecorded};
use crate::question::Unanswered;
use crate::resolve::{self, Side, Unresolved, refused, unbuilt};

/// How many seconds an hour holds.
const HOUR: i64 = 60 * 60;

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
    R: Recordings,
{
    /// Returns the tests that the change of the folder that `asked` names
    /// owes: its head, the working tree there, or the revision that `asked`
    /// names, against the base, each merge base of the head's commit and the
    /// revision that `asking` names, or of the default branch of the
    /// history's remote where it names none; with what `asking` asks beside.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::impact`](super::Engine::impact).
    pub(super) fn impacted(
        &self,
        asked: &Asked,
        asking: &Asking<'_>,
    ) -> Result<Impacted, Unimpacted> {
        let test = asking.test.map(impact::path).transpose()?;
        let folder = asked.folder();
        let trees = &self.outside().trees;
        let head = refused(folder, Side::Head);
        if let Some(at) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(&head)?;
            let tree = history.tree(at).map_err(&head)?;
            return self.impacted_on(asked, (&tree, &history), asking, test.as_ref());
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(&head)?;
        let history = trees.history(Path::new(folder)).map_err(&head)?;
        self.impacted_on(asked, (&tree, &history), asking, test.as_ref())
    }

    /// Returns the tests of [`Building::impacted`], whose head is `tree`, in
    /// the repository whose history is `history`.
    fn impacted_on<T: Tree + Sync>(
        &self,
        asked: &Asked,
        (tree, history): (&T, &W::History),
        asking: &Asking<'_>,
        test: Option<&Selector>,
    ) -> Result<Impacted, Unimpacted> {
        let folder = asked.folder();
        let entries = self.entries_of(folder, tree).map_err(unbuilt(Side::Head))?;
        let listed = through(folder, &entries).map_err(unbuilt(Side::Head))?;
        let projects = &self.outside().projects;
        let configured = check::configuration((tree, &listed), projects, folder, |error| {
            refused(folder, Side::Head)(error).into()
        })
        .map_err(Unimpacted::Configuration)?;
        let resolved = resolve::resolved(history, folder, asked.revision(), asking.base)?;
        let (policy, stated) = policied(folder, configured.as_ref())?;
        let (snapshot, said, _) = self
            .built_through(folder, tree, (&entries, &listed), asked.roots())
            .map_err(unbuilt(Side::Head))?;
        let commits = &resolved.base.commits;
        let file = asking.recording.map(Path::to_path_buf).or_else(|| {
            let kept = policy.recording.as_ref()?;
            Some(Path::new(folder).join(kept))
        });
        let bound = policy.fresh_for.unwrap_or(::impact::FRESH_FOR);
        let recording = self.recording_of(tree, history, (file.as_deref(), bound), commits);
        // The folders of each side matter only to a use that a recording shows.
        let here = recording.explains().then(|| folders(&entries));
        let mut moved = None;
        let (snapshots, touched) = commits
            .iter()
            .map(|commit| {
                let at_base = history.tree(commit).map_err(refused(folder, Side::Base))?;
                let (snapshot, was, _) = self
                    .built(folder, &at_base, asked.roots())
                    .map_err(unbuilt(Side::Base))?;
                let touched = impact::touched((tree, &said), (&at_base, &was));
                let changes = tree
                    .changed_since(&at_base)
                    .map_err(refused(folder, Side::Base))?;
                let listed = at_base.entries().map_err(refused(folder, Side::Base))?;
                if moved.is_none() {
                    moved = self.policy_moved(folder, (&at_base, &listed), &stated);
                }
                let there = here.as_ref().map(|_| folders(&listed));
                let held = (here.as_ref(), there.as_ref());
                let paths = impact::touches(&changes, (&touched, &said, &was), held);
                Ok((snapshot, (touched, paths)))
            })
            .collect::<Result<(Vec<_>, Vec<_>), Unresolved>>()?;
        let head: Graph<'_, Head> = Graph::of(&snapshot);
        let bases: Vec<impact::Against<'_, '_>> = snapshots
            .iter()
            .map(|snapshot| Alignment::of(Graph::of(snapshot), head))
            .zip(touched)
            .map(|(aligned, (touched, touches))| (aligned, touched, touches))
            .collect();
        let working = asked.revision().is_none();
        let asked = (test, asking.chained);
        impact::impacted(
            (&head, &said),
            &bases,
            (resolved, working),
            asked,
            (recording, (&policy, moved.as_deref())),
        )
    }

    /// Returns the file of the configuration that holds the policy, where
    /// the policy of the base `at_base`, whose entries are `listed`, is not
    /// `stated`, the head's: the head's file, or the base's where the head
    /// holds none. A base whose configuration is refused holds no policy
    /// that could be the head's.
    fn policy_moved(
        &self,
        folder: &str,
        (at_base, listed): (&<W::History as Revisions>::Tree, &[Entry]),
        stated: &Stated,
    ) -> Option<String> {
        let projects = &self.outside().projects;
        let read = through(folder, listed).ok().and_then(|through| {
            let refused = |_| Unjudged::TwoConfigurations {
                folder: folder.to_owned(),
            };
            check::configuration((at_base, &through), projects, folder, refused).ok()
        });
        let was: Option<Stated> =
            read.map(|read| read.map(|(configured, table)| (configured.file, table)));
        let same = was.as_ref().is_some_and(|was| *was == *stated);
        if same {
            return None;
        }
        let named = |stated: &Stated| stated.as_ref().map(|(file, _)| file.clone());
        let file = named(stated).or_else(|| was.as_ref().and_then(named));
        Some(file.unwrap_or_else(|| "ordy.toml".to_owned()))
    }

    /// Returns the recording that the file at `file` holds, where it is
    /// given and reads, with why it explains nothing, where it does not:
    /// it is of part of the suite, or not fresh for each of `bases` in the
    /// history `history`, its commit a full commit id, each base or an
    /// ancestor of it, and each base made at most `bound` seconds after it,
    /// both as the history records them. Kept beside the facts
    /// of `tree`'s place, by its file's stamp and the reader's number.
    fn recording_of(
        &self,
        tree: &impl Tree,
        history: &W::History,
        (file, bound): (Option<&Path>, i64),
        bases: &[String],
    ) -> Given {
        let read = file
            .ok_or(Unrecorded::NotGiven)
            .and_then(|file| self.recording_read(tree, file));
        match read {
            Ok(recording) => Given {
                unrecorded: fresh_for(&recording, history, (bases, bound)).err(),
                read: Some(recording),
            },
            Err(unrecorded) => Given {
                read: None,
                unrecorded: Some(unrecorded),
            },
        }
    }

    /// Returns the recording that the file at `file` holds: the one that the
    /// last run of `tree`'s place kept, where it was kept under the file's
    /// stamp and the reader's number, else the file read and kept so for the
    /// next run, where its stamp is settled. What a write did changes no
    /// answer.
    ///
    /// # Errors
    ///
    /// [`Unrecorded::NotRead`], with what the reader says, where the file
    /// does not read.
    fn recording_read(&self, tree: &impl Tree, file: &Path) -> Result<Recording, Unrecorded> {
        let recordings = self.recordings();
        let (caches, extractor) = (&self.outside().caches, self.outside().parser.extractor());
        let begun = caches.begun();
        let place = tree.place();
        let stamp = recordings.stamp(file);
        let key = stamp.map(|stamp| {
            let mut key = file.to_string_lossy().into_owned().into_bytes();
            key.push(0);
            let Stamp {
                size,
                modified,
                changed,
                device,
                record,
                mode,
            } = stamp;
            let reader = recordings.reader();
            let said = format!("{size} {modified} {changed} {device} {record} {mode} {reader}");
            key.extend(said.into_bytes());
            key
        });
        let settled = stamp.is_some_and(|stamp| stamp.settled(begun, begun));
        if let (Some(place), Some(key), true) = (&place, &key, settled)
            && let Some(recording) = caches.recording(place, extractor, key)
        {
            return Ok(recording);
        }
        let recording = recordings
            .read(file)
            .map_err(|refused| Unrecorded::NotRead(refused.to_string()))?;
        if let (Some(place), Some(key), true) = (&place, &key, settled) {
            let _ = caches.keep_recording(place, extractor, key, &recording);
        }
        Ok(recording)
    }
}

/// Returns why `recording` explains nothing against `bases` in the history
/// `history`, the first that holds: it is of part of the suite; its commit,
/// read as a revision, is no base nor an ancestor of one, or is a name of
/// one, such as a branch's or a short id, and not its full id, which the
/// history gives it; a base was made too long after it.
///
/// # Errors
///
/// That reason, as [`Unrecorded`] says it.
fn fresh_for<R: Revisions>(
    recording: &Recording,
    history: &R,
    (bases, bound): (&[String], i64),
) -> Result<(), Unrecorded> {
    let recorded = recording.recorded();
    if recorded.ran == Ran::Part {
        return Err(Unrecorded::Part);
    }
    let named = &recorded.revision;
    let no_ancestor = |base: &String| Unrecorded::NoAncestor {
        commit: named.clone(),
        base: base.clone(),
    };
    let made = |commit: &str| history.made(commit).ok();
    for base in bases {
        let commit = history.commit(named).map_err(|_| no_ancestor(base))?;
        if commit != *named {
            return Err(Unrecorded::NoCommit(named.clone()));
        }
        let ancestor = commit == *base
            || history
                .merge_bases(&commit, base)
                .is_ok_and(|merged| merged.contains(&commit));
        let times = made(&commit).zip(made(base));
        let (Some((then, now)), true) = (times, ancestor) else {
            return Err(no_ancestor(base));
        };
        if !fresh(then, now, bound) {
            let hours = now.saturating_sub(then) / HOUR;
            return Err(Unrecorded::Stale {
                base: base.clone(),
                hours,
            });
        }
    }
    Ok(())
}

/// The configuration's file, by its path from the top, and its table
/// `impact`, as TOML gives it, where a configuration stands.
type Stated = Option<(String, Option<Tool>)>;

/// Returns the policy that the configuration `configured` of the folder at
/// `folder` holds, the default where it holds none, with what it states.
///
/// # Errors
///
/// [`Unimpacted::Configuration`], where the policy is refused.
fn policied(
    folder: &str,
    configured: Option<&(Configured, Option<Tool>)>,
) -> Result<(Policy, Stated), Unimpacted> {
    let stated: Stated =
        configured.map(|(configured, table)| (configured.file.clone(), table.clone()));
    let Some((configured, Some(table))) = configured else {
        return Ok((Policy::default(), stated));
    };
    let empty = Builder::default()
        .freeze()
        .map_err(|refused| Unanswered::Unbuilt {
            folder: folder.to_owned(),
            why: refused.to_string(),
        })
        .map_err(unbuilt(Side::Head))?;
    let policy = impact::policy(&configured.file, table, &Graph::of(&empty))
        .map_err(Unimpacted::Configuration)?;
    Ok((policy, stated))
}

/// Returns each folder below the top that `entries` stand in.
fn folders(entries: &[Entry]) -> BTreeSet<String> {
    let mut folders = BTreeSet::new();
    for entry in entries {
        let Some(path) = entry.path.text() else {
            continue;
        };
        let mut at = path;
        while let Some((folder, _)) = at.rsplit_once('/') {
            if !folders.insert(folder.to_owned()) {
                break;
            }
            at = folder;
        }
    }
    folders
}
