// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change owes, as the building engine answers them: the test asked about read, the head's tree and the history, the head's commit and the base, the graphs built, the paths that the change touches, and the recording read, with why it explains nothing where it does not (`docs/spec/impact.md`).

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use ::impact::{Policy, Ran, Recording, fresh};
use graph::{Alignment, Builder, Graph, Head, Selector, Snapshot};
use ports::{
    Caches, Changes, Entry, Parser, Projects, RecordingFile, Recordings, Revisions, Stamp, Tree,
    TreeError, TreePath, WorkingTrees,
};

use super::asked::Asked;
use super::building::{Building, through};
use crate::Because;
use crate::check::{self, Unjudged};
use crate::impact::{
    self, Asking, Deprecation, Given, Impacted, Impacting, Unimpacted, Unrecorded,
};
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
    /// The outcome is that of [`Engine::impact`](super::Engine::impact),
    /// beside the recording read where its file states a deprecated version,
    /// whatever the outcome.
    pub(super) fn impacted(&self, asked: &Asked, asking: &Asking<'_>) -> Impacting {
        let mut deprecation = None;
        let outcome = self.impacted_noting(asked, asking, &mut deprecation);
        Impacting {
            outcome,
            deprecation,
        }
    }

    /// Returns the outcome of [`Building::impacted`], and sets `deprecation`
    /// where the run reads a recording whose file states a deprecated
    /// version, before any refusal met after that read.
    fn impacted_noting(
        &self,
        asked: &Asked,
        asking: &Asking<'_>,
        deprecation: &mut Option<Deprecation>,
    ) -> Result<Impacted, Unimpacted> {
        let test = asking.test.map(impact::path).transpose()?;
        let folder = asked.folder();
        let trees = &self.outside().trees;
        let head = refused(folder, Side::Head);
        if let Some(at) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(&head)?;
            let tree = history.tree(at).map_err(&head)?;
            let asking = (asking, test.as_ref(), deprecation);
            return self.impacted_on(asked, (&tree, &history), asking);
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(&head)?;
        let history = trees.history(Path::new(folder)).map_err(&head)?;
        self.impacted_on(
            asked,
            (&tree, &history),
            (asking, test.as_ref(), deprecation),
        )
    }

    /// Returns the tests of [`Building::impacted`], whose head is `tree`, in
    /// the repository whose history is `history`; with the digest of each
    /// changed file that it holds, where it is the working tree and the
    /// answer is made for a decision's record; `test` is the one asked
    /// about, where one is, and `deprecation` is set as
    /// [`Building::impacted_noting`] says.
    fn impacted_on<T: Tree + Sync>(
        &self,
        asked: &Asked,
        (tree, history): (&T, &W::History),
        (asking, test, deprecation): (&Asking<'_>, Option<&Selector>, &mut Option<Deprecation>),
    ) -> Result<Impacted, Unimpacted> {
        let folder = asked.folder();
        let entries = self.entries_of(folder, tree).map_err(unbuilt(Side::Head))?;
        let listed = through(folder, &entries).map_err(unbuilt(Side::Head))?;
        let projects = &self.outside().projects;
        let configured = check::configuration((tree, &listed), projects, folder, |error| {
            refused(folder, Side::Head)(error).into()
        })
        .map_err(Unimpacted::Configuration)?;
        let empty = empty(folder)?;
        let empty = Graph::of(&empty);
        let (policy, stated) = policied(configured.as_ref(), &empty)?;
        let roots = self.roots_of((tree, &listed), folder, asked.roots());
        let roots = roots.map_err(Unimpacted::Configuration)?;
        let resolved = resolve::resolved(history, folder, asked.revision(), asking.base)?;
        let commits = &resolved.base.commits;
        let under = (roots.as_slice(), asked.roots(), commits.as_slice());
        let bases = self.bases_of(folder, (tree, history), (&entries, &listed), under)?;
        let (snapshot, said, _) = self
            .head_of(folder, tree, (&entries, &listed), (asked, &roots), &bases)
            .map_err(unbuilt(Side::Head))?;
        let (file, kept) = recorded_file(folder, asking.recording, &policy);
        let bound = policy.fresh_for.unwrap_or(::impact::FRESH_FOR);
        let recording = self.recording_of(tree, history, (file.as_deref(), bound), commits);
        deprecation.clone_from(&recording.deprecation);
        // The folders of each side matter only to a use that a recording shows.
        let here = recording.explains().then(|| folders(&entries));
        let mut moved = None;
        let (snapshots, touched) = bases
            .iter()
            .map(|(at_base, (snapshot, was, _))| {
                let touched = impact::touched((tree, &said), (at_base, was));
                let changes = tree
                    .changed_since(at_base)
                    .map_err(refused(folder, Side::Base))?;
                let changes = without(changes, kept.as_deref());
                let listed =
                    listing(at_base, here.as_ref()).map_err(refused(folder, Side::Base))?;
                if moved.is_none() {
                    moved = self.policy_moved(folder, (at_base, &listed), (&stated, &empty));
                }
                let there = here.as_ref().map(|_| folders(&listed));
                let held = (here.as_ref(), there.as_ref());
                let paths = impact::touches(&changes, (&touched, &said, was), held);
                Ok((snapshot, (touched, paths)))
            })
            .collect::<Result<(Vec<_>, Vec<_>), Unresolved>>()?;
        let head: Graph<'_, Head> = Graph::of(&snapshot);
        if let Some((file, policy)) = &stated
            && let Some(why) = impact::unmatched(policy, &head)
        {
            return Err(Unimpacted::Configuration(Unjudged::InvalidConfiguration {
                file: file.clone(),
                line: None,
                why: Because::of(why),
            }));
        }
        let bases: Vec<impact::Against<'_, '_>> = snapshots
            .iter()
            .map(|snapshot| Alignment::of(Graph::of(snapshot), head))
            .zip(touched)
            .map(|(aligned, (touched, touches))| (aligned, touched, touches))
            .collect();
        let working = asked.revision().is_none();
        let asked = (test, asking.chained);
        let mut impacted = impact::impacted(
            (&head, &said),
            &bases,
            (resolved, working),
            asked,
            (recording, (&policy, moved.as_deref())),
        )?;
        if working && asking.chained {
            let standing = (listed.files.as_slice(), &said);
            impacted.digests = Some(impact::digests(tree, standing, &impacted.changed));
        }
        Ok(impacted)
    }

    /// Returns the file of the configuration that holds the policy, where
    /// the policy of the base `at_base`, whose entries are `listed` where
    /// they were listed, differs from `stated`, the head's, both read as
    /// their values, a selector by its canonical form: the head's file, or
    /// the base's where the head states none. A configuration that states
    /// no table `impact` states no policy; a base whose configuration, or
    /// policy, is refused, read on `empty`, states none that could be the
    /// head's, and keeps the file that it was read from.
    fn policy_moved(
        &self,
        folder: &str,
        (at_base, listed): (&<W::History as Revisions>::Tree, &[Entry]),
        (stated, empty): (&Stated, &Graph<'_, Head>),
    ) -> Option<String> {
        let projects = &self.outside().projects;
        let read = through(folder, listed)
            .map_err(|_| None)
            .and_then(|through| {
                let refused = |_| Unjudged::TwoConfigurations {
                    folder: folder.to_owned(),
                };
                let read = check::configuration((at_base, &through), projects, folder, refused);
                read.map_err(|refused| file_of(&refused))
            });
        let was: Result<Stated, Option<String>> = read.and_then(|read| match read {
            Some((configured, Some(table), _)) => {
                let read = impact::policy(&configured.file, (&table.0, &table.1), empty);
                read.map(|policy| Some((configured.file.clone(), policy)))
                    .map_err(|refused| file_of(&refused).or(Some(configured.file)))
            }
            Some((_, None, _)) | None => Ok(None),
        });
        let refused = match was {
            Ok(was) if was == *stated => return None,
            Ok(was) => was.map(|(file, _)| file),
            Err(file) => file,
        };
        let file = stated.as_ref().map(|(file, _)| file.clone()).or(refused);
        Some(file.unwrap_or_else(|| OWN.to_owned()))
    }

    /// Returns the recording that the file at `file` holds, where it is
    /// given and reads, with why it explains nothing, where it does not: it
    /// is of part of the suite, or not fresh for each of `bases` in the
    /// history `history`, its commit a full commit id, each base or an
    /// ancestor of it, and each base made at most `bound` seconds after it,
    /// both as the history records them; and with its deprecation, where its
    /// file states a deprecated version. Kept beside the facts of `tree`'s
    /// place, by its file's stamp and the reader's number.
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
            Ok(RecordingFile {
                recording,
                deprecated,
            }) => Given {
                unrecorded: fresh_for(&recording, history, (bases, bound)).err(),
                deprecation: deprecated.map(|version| Deprecation {
                    recording: recording.recorded().name.clone(),
                    version,
                }),
                read: Some(recording),
            },
            Err(unrecorded) => Given {
                read: None,
                deprecation: None,
                unrecorded: Some(unrecorded),
            },
        }
    }

    /// Returns the recording that the file at `file` holds: the one that the
    /// last run of `tree`'s place kept, where it was kept under the file's
    /// stamp and the reader's number, else the file read and kept so for the
    /// next run, where its stamp is settled and it states the format's own
    /// version. A file of a deprecated version is never kept, so that each
    /// run reads it and says so. What a write did changes no answer.
    ///
    /// # Errors
    ///
    /// [`Unrecorded::NotRead`], with what the reader says, where the file
    /// does not read.
    fn recording_read(&self, tree: &impl Tree, file: &Path) -> Result<RecordingFile, Unrecorded> {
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
            return Ok(recording.into());
        }
        let read = recordings
            .read(file)
            .map_err(|refused| Unrecorded::NotRead(refused.to_string()))?;
        if let (Some(place), Some(key), true, None) = (&place, &key, settled, &read.deprecated) {
            let _ = caches.keep_recording(place, extractor, key, &read.recording);
        }
        Ok(read)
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
                bound: bound / HOUR,
            });
        }
    }
    Ok(())
}

/// The file of the configuration's own, and of the project's.
const OWN: &str = "ordy.toml";

/// The project's file that may hold the configuration as a table.
const PROJECT: &str = "pyproject.toml";

/// The policy that one side states: the configuration's file, by its path
/// from the top, and the policy read; none where no table `impact` stands.
type Stated = Option<(String, Policy)>;

/// Returns the file that a refusal of a configuration names, where it
/// names one.
fn file_of(refused: &Unjudged) -> Option<String> {
    match refused {
        Unjudged::InvalidConfiguration { file, .. } | Unjudged::UnknownKey { file, .. } => {
            Some(file.clone())
        }
        Unjudged::Unresolved(_)
        | Unjudged::TwoConfigurations { .. }
        | Unjudged::UnreadChange { .. } => None,
    }
}

/// Returns the policy that the configuration `configured` holds, read on
/// `empty`, a graph of nothing, the default where it holds none, with what
/// it states.
///
/// # Errors
///
/// [`Unimpacted::Configuration`], where the policy is refused.
fn policied(
    configured: Option<&check::Read>,
    empty: &Graph<'_, Head>,
) -> Result<(Policy, Stated), Unimpacted> {
    let Some((configured, Some((table, paths)), _)) = configured else {
        return Ok((Policy::default(), None));
    };
    let policy = impact::policy(&configured.file, (table, paths), empty)
        .map_err(Unimpacted::Configuration)?;
    Ok((policy.clone(), Some((configured.file.clone(), policy))))
}

/// Returns the graph of no file, which a policy is read on, as a check
/// reads it.
///
/// # Errors
///
/// [`Unanswered::Unbuilt`], of the head, where it cannot be built: a fault
/// of the engine's own.
fn empty(folder: &str) -> Result<Snapshot, Unresolved> {
    Builder::default()
        .freeze()
        .map_err(|refused| Unanswered::Unbuilt {
            folder: folder.to_owned(),
            why: refused.to_string(),
        })
        .map_err(unbuilt(Side::Head))
}

/// Returns the file of the recording to read, from where the command runs:
/// the one that `given` names, else the policy's, from the repository's
/// top, `folder`; with its path from the top, where it stands beneath it.
fn recorded_file(
    folder: &str,
    given: Option<&Path>,
    policy: &Policy,
) -> (Option<PathBuf>, Option<String>) {
    let file = match (given, &policy.recording) {
        (Some(given), _) => given.to_path_buf(),
        (None, Some(kept)) => Path::new(folder).join(kept),
        (None, None) => return (None, None),
    };
    let kept = within(folder, &file);
    (Some(file), kept)
}

/// Returns the entries of the base `at_base` where the answer needs them:
/// where `here`, the head's folders, are read, as a recording that explains
/// the change asks them, or where a
/// link, or a folder, stands at a configuration's name of its top, which
/// only the listing reads through; none else.
///
/// # Errors
///
/// The tree's refusal, where it is listed and cannot be.
fn listing(at_base: &impl Tree, here: Option<&BTreeSet<String>>) -> Result<Vec<Entry>, TreeError> {
    let linked = [OWN, PROJECT].iter().any(|name| {
        let path = TreePath::new(name.as_bytes());
        path.is_ok_and(|path| matches!(at_base.bytes(&path), Err(TreeError::NotAFile { .. })))
    });
    if here.is_some() || linked {
        return at_base.entries();
    }
    Ok(Vec::new())
}

/// Returns the path from the repository's top, `folder`, of the file at
/// `file`, each read from where the command runs and made whole from it,
/// where it stands beneath the top: a recording's file, which the change
/// then leaves out, however its path is written, from the top or from the
/// system's root, with `.` or a doubled `/` in it.
fn within(folder: &str, file: &Path) -> Option<String> {
    let parts = |path: &Path| -> Option<Vec<String>> {
        let whole = std::path::absolute(path).ok()?;
        let parts = whole
            .components()
            .filter(|part| !matches!(part, Component::CurDir));
        Some(
            parts
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect(),
        )
    };
    let (top, file) = (parts(Path::new(folder))?, parts(file)?);
    let rest = file.strip_prefix(top.as_slice())?;
    (!rest.is_empty() && !rest.iter().any(|part| part == "..")).then(|| rest.join("/"))
}

/// Returns `changes` without the path `left`, where one is given: a file
/// that the change does not touch whatever stands there.
fn without(mut changes: Changes, left: Option<&str>) -> Changes {
    let Some(left) = left else {
        return changes;
    };
    let other = |path: &TreePath| path.text() != Some(left);
    changes.added.retain(other);
    changes.removed.retain(other);
    changes.changed.retain(other);
    changes
        .moved
        .retain(|moved| other(&moved.from) && other(&moved.to));
    changes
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
