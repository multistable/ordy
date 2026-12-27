// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine in memory: what stands for the engine in tests.

use std::collections::BTreeMap;

use super::asked::Asked;
use super::port::Engine;
use crate::check::{Judged, Named, Unjudged};
use crate::compatible::{Checked, Unchecked};
use crate::drafted::Draft;
use crate::flat::{Frozen, Unfrozen};
use crate::impact::{Asking, Impacted, Unimpacted};
use crate::migrated::{Migrated, Unmigrated};
use crate::profile::Profile;
use crate::question::{Chain, Members, Question, Unanswered, Unasked};
use crate::resolve::{Side, Unresolved};

/// Names the question that an answer in memory is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Of {
    /// `reach`.
    Reach,
    /// `dependents`.
    Dependents,
    /// `query`.
    Query,
}

/// Holds an engine in memory: what a test states that the engine answers of each folder, and of each question asked from it.
///
/// It answers what it was given and composes nothing: a question that it
/// was given no answer for is refused as the profile of its folder was
/// given as refused, and a folder that it was given nothing for is not
/// there. A profile at a revision is answered as it was given for that
/// folder and revision, and else as the profile of the folder; one asked
/// with a cut is refused as `why` of its two sets was given as refused,
/// where it was. A question
/// at a revision is refused as the profile at that revision was given as
/// refused, where it was, and else answered as the question of the folder:
/// an answer says itself which commit it read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemory {
    answers: BTreeMap<String, Result<Profile, Unanswered>>,
    at_revisions: BTreeMap<(String, String), Result<Profile, Unanswered>>,
    snapshots: BTreeMap<String, Vec<u8>>,
    chains: BTreeMap<(String, Question), Result<Chain, Unasked>>,
    members: BTreeMap<(String, Of, Question), Result<Members, Unasked>>,
    checks: BTreeMap<(String, Option<String>), Result<Checked, Unchecked>>,
    migrations: BTreeMap<(String, Option<String>), Result<Migrated, Unmigrated>>,
    freezings: BTreeMap<(String, String), Result<Frozen, Unfrozen>>,
    drafts: BTreeMap<String, Result<Draft, Unmigrated>>,
    judged: BTreeMap<Judging, Result<Judged, Unjudged>>,
    impacted: BTreeMap<(Judging, Option<String>), Result<Impacted, Unimpacted>>,
}

/// What a check in the native reading is asked of: the folder, the head's
/// revision where one is named, and the base where one is named.
type Judging = (String, Option<String>, Option<String>);

/// Returns what a change is asked of: the folder `folder`, the head that
/// `at` names and the base that `base` names.
fn judging(folder: &str, at: Option<&str>, base: Option<&str>) -> Judging {
    (
        folder.to_owned(),
        at.map(str::to_owned),
        base.map(str::to_owned),
    )
}

impl InMemory {
    /// Returns an engine that holds no folder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            answers: BTreeMap::new(),
            at_revisions: BTreeMap::new(),
            snapshots: BTreeMap::new(),
            chains: BTreeMap::new(),
            members: BTreeMap::new(),
            checks: BTreeMap::new(),
            migrations: BTreeMap::new(),
            freezings: BTreeMap::new(),
            drafts: BTreeMap::new(),
            judged: BTreeMap::new(),
            impacted: BTreeMap::new(),
        }
    }

    /// Returns the engine, which answers the check in the native reading of
    /// the folder `folder`, at the head that `at` names and against the
    /// base that `base` names, with `answer`.
    #[must_use]
    pub fn with_judged(
        mut self,
        folder: impl Into<String>,
        (at, base): (Option<&str>, Option<&str>),
        answer: Result<Judged, Unjudged>,
    ) -> Self {
        self.judged
            .insert(judging(&folder.into(), at, base), answer);
        self
    }

    /// Returns the engine, which answers which tests the change of the
    /// folder `folder` can reach, at the head that `at` names and against
    /// the base that `base` names, where `test` is the one asked about, with
    /// `answer`.
    #[must_use]
    pub fn with_impact(
        mut self,
        folder: impl Into<String>,
        (at, base, test): (Option<&str>, Option<&str>, Option<&str>),
        answer: Result<Impacted, Unimpacted>,
    ) -> Self {
        let asked = (judging(&folder.into(), at, base), test.map(str::to_owned));
        self.impacted.insert(asked, answer);
        self
    }

    /// Returns the engine with `profile` as the profile of the graph under `folder`, in place of what stood there.
    #[must_use]
    pub fn with_profile(mut self, folder: impl Into<String>, profile: Profile) -> Self {
        self.answers.insert(folder.into(), Ok(profile));
        self
    }

    /// Returns the engine with `bytes` as the snapshot of the graph under `folder`, in place of what stood there: what [`Engine::snapshot`] hands beside the profile of that graph, at any revision. A folder given no bytes hands none.
    #[must_use]
    pub fn with_snapshot(mut self, folder: impl Into<String>, bytes: Vec<u8>) -> Self {
        self.snapshots.insert(folder.into(), bytes);
        self
    }

    /// Returns the engine with `unanswered` as why the question of the graph under `folder` has no answer, in place of what stood there.
    #[must_use]
    pub fn with_unanswered(mut self, folder: impl Into<String>, unanswered: Unanswered) -> Self {
        self.answers.insert(folder.into(), Err(unanswered));
        self
    }

    /// Returns the engine with `unanswered` as why the profile of the graph under `folder` at the revision `revision` has no answer, in place of what stood there.
    #[must_use]
    pub fn with_unanswered_at(
        mut self,
        folder: impl Into<String>,
        revision: impl Into<String>,
        unanswered: Unanswered,
    ) -> Self {
        self.at_revisions
            .insert((folder.into(), revision.into()), Err(unanswered));
        self
    }

    /// Returns the engine with `answer` as what `why` answers of `question` from `folder`, in place of what stood there.
    #[must_use]
    pub fn with_why(
        mut self,
        folder: impl Into<String>,
        question: Question,
        answer: Result<Chain, Unasked>,
    ) -> Self {
        self.chains.insert((folder.into(), question), answer);
        self
    }

    /// Returns the engine with `answer` as what `reach` answers of `question` from `folder`, in place of what stood there.
    #[must_use]
    pub fn with_reach(
        mut self,
        folder: impl Into<String>,
        question: Question,
        answer: Result<Members, Unasked>,
    ) -> Self {
        self.members
            .insert((folder.into(), Of::Reach, question), answer);
        self
    }

    /// Returns the engine with `answer` as what `dependents` answers of `question` from `folder`, in place of what stood there.
    #[must_use]
    pub fn with_dependents(
        mut self,
        folder: impl Into<String>,
        question: Question,
        answer: Result<Members, Unasked>,
    ) -> Self {
        self.members
            .insert((folder.into(), Of::Dependents, question), answer);
        self
    }

    /// Returns the engine with `answer` as what `query` answers of `question` from `folder`, in place of what stood there.
    #[must_use]
    pub fn with_query(
        mut self,
        folder: impl Into<String>,
        question: Question,
        answer: Result<Members, Unasked>,
    ) -> Self {
        self.members
            .insert((folder.into(), Of::Query, question), answer);
        self
    }

    /// Returns the engine, answering `check` of `folder`, with the file that `file` names or with none named, with `answer`; any other folder or file is refused as `profile` refuses its folder.
    #[must_use]
    pub fn with_check(
        mut self,
        folder: impl Into<String>,
        file: Option<&str>,
        answer: Result<Checked, Unchecked>,
    ) -> Self {
        self.checks
            .insert((folder.into(), file.map(str::to_owned)), answer);
        self
    }

    /// Returns the engine, answering `migrate` of `folder`, with the file that `file` names or with none named, with `answer`; any other folder or file is refused as `profile` refuses its folder.
    #[must_use]
    pub fn with_migration(
        mut self,
        folder: impl Into<String>,
        file: Option<&str>,
        answer: Result<Migrated, Unmigrated>,
    ) -> Self {
        self.migrations
            .insert((folder.into(), file.map(str::to_owned)), answer);
        self
    }

    /// Returns the engine, answering `freeze` of `folder`, with the file that `out` names, with `answer`; any other folder or file is refused as `profile` refuses its folder.
    #[must_use]
    pub fn with_freezing(
        mut self,
        folder: impl Into<String>,
        out: &str,
        answer: Result<Frozen, Unfrozen>,
    ) -> Self {
        self.freezings
            .insert((folder.into(), out.to_owned()), answer);
        self
    }

    /// Returns the engine, answering `draft` of `folder` with `answer`; any other folder is refused as `profile` refuses it.
    #[must_use]
    pub fn with_draft(
        mut self,
        folder: impl Into<String>,
        answer: Result<Draft, Unmigrated>,
    ) -> Self {
        self.drafts.insert(folder.into(), answer);
        self
    }

    /// Returns what was given for `question` of `of` from the folder that `asked` names, and no such folder where nothing was.
    fn members(&self, asked: &Asked, of: Of, question: &Question) -> Result<Members, Unasked> {
        if let Some(refused) = self.refused_at(asked) {
            return Err(refused.into());
        }
        self.members
            .get(&(asked.folder().to_owned(), of, question.clone()))
            .cloned()
            .unwrap_or_else(|| Err(self.unanswered(asked).into()))
    }

    /// Returns why the graph at the revision that `asked` names has no answer, where it names one and that was given.
    fn refused_at(&self, asked: &Asked) -> Option<Unanswered> {
        let revision = asked.revision()?;
        let at = (asked.folder().to_owned(), revision.to_owned());
        self.at_revisions.get(&at)?.as_ref().err().cloned()
    }

    /// Returns why a question from the folder that `asked` names, which the engine was given no answer for, has none: why the profile of the folder has none, where that was given, and no such folder otherwise.
    fn unanswered(&self, asked: &Asked) -> Unanswered {
        self.answers
            .get(asked.folder())
            .and_then(|answer| answer.as_ref().err())
            .cloned()
            .unwrap_or_else(|| absent(asked))
    }
}

/// Returns why a question of a folder that an engine in memory was given nothing for has no answer: no folder is there.
fn absent(asked: &Asked) -> Unanswered {
    Unanswered::NoSuchFolder {
        folder: asked.folder().to_owned(),
    }
}

impl Engine for InMemory {
    fn profile(&self, asked: &Asked) -> Result<Profile, Unasked> {
        if let Some((from, to)) = asked.cut() {
            let (from, to) = (from.to_owned(), Some(to.to_owned()));
            let why = Question {
                asked: from,
                to,
                ..Question::default()
            };
            if let Some(Err(refused)) = self.chains.get(&(asked.folder().to_owned(), why)) {
                return Err(refused.clone());
            }
        }
        let at = asked
            .revision()
            .map(|revision| (asked.folder().to_owned(), revision.to_owned()));
        at.and_then(|at| self.at_revisions.get(&at))
            .or_else(|| self.answers.get(asked.folder()))
            .cloned()
            .unwrap_or_else(|| Err(absent(asked)))
            .map_err(Unasked::from)
    }

    fn snapshot(&self, asked: &Asked) -> Result<(Profile, Vec<u8>), Unasked> {
        let bytes = self.snapshots.get(asked.folder()).cloned();
        self.profile(asked)
            .map(|profile| (profile, bytes.unwrap_or_default()))
    }

    fn why(&self, asked: &Asked, question: &Question) -> Result<Chain, Unasked> {
        if let Some(refused) = self.refused_at(asked) {
            return Err(refused.into());
        }
        self.chains
            .get(&(asked.folder().to_owned(), question.clone()))
            .cloned()
            .unwrap_or_else(|| Err(self.unanswered(asked).into()))
    }

    fn reach(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.members(asked, Of::Reach, question)
    }

    fn dependents(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.members(asked, Of::Dependents, question)
    }

    fn query(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.members(asked, Of::Query, question)
    }

    fn check(&self, asked: &Asked, file: Option<&str>) -> Result<Checked, Unchecked> {
        let key = (asked.folder().to_owned(), file.map(str::to_owned));
        self.checks
            .get(&key)
            .cloned()
            .unwrap_or_else(|| Err(self.unanswered(asked).into()))
    }

    fn migrate(&self, asked: &Asked, file: Option<&str>) -> Result<Migrated, Unmigrated> {
        let key = (asked.folder().to_owned(), file.map(str::to_owned));
        self.migrations
            .get(&key)
            .cloned()
            .unwrap_or_else(|| Err(Unchecked::Unanswered(self.unanswered(asked)).into()))
    }

    fn freeze(&self, asked: &Asked, out: &str) -> Result<Frozen, Unfrozen> {
        let key = (asked.folder().to_owned(), out.to_owned());
        self.freezings.get(&key).cloned().unwrap_or_else(|| {
            Err(Unjudged::from(Unresolved::of(self.unanswered(asked), Side::Head)).into())
        })
    }

    fn draft(&self, asked: &Asked) -> Result<Draft, Unmigrated> {
        self.drafts.get(asked.folder()).cloned().unwrap_or_else(|| {
            Err(Unjudged::from(Unresolved::of(self.unanswered(asked), Side::Head)).into())
        })
    }

    fn judge(&self, asked: &Asked, base: Option<&str>, _: Named) -> Result<Judged, Unjudged> {
        self.judged
            .get(&judging(asked.folder(), asked.revision(), base))
            .cloned()
            .unwrap_or_else(|| Err(Unresolved::of(self.unanswered(asked), Side::Head).into()))
    }

    fn impact(&self, asked: &Asked, asking: &Asking<'_>) -> Result<Impacted, Unimpacted> {
        let key = (
            judging(asked.folder(), asked.revision(), asking.base),
            asking.test.map(str::to_owned),
        );
        self.impacted
            .get(&key)
            .cloned()
            .unwrap_or_else(|| Err(Unresolved::of(self.unanswered(asked), Side::Head).into()))
    }
}
