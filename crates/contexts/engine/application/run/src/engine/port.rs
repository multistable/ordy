// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trait of an engine: one method for each question, answered in the engine's own words.

use super::asked::Asked;
use crate::check::{Judged, Named, Unjudged};
use crate::compatible::{Checked, Unchecked};
use crate::drafted::Draft;
use crate::flat::{Frozen, Unfrozen};
use crate::impact::{Asking, Impacted, Impacting, Unimpacted};
use crate::migrated::{Migrated, Unmigrated};
use crate::profile::Profile;
use crate::question::{Chain, Members, Question, Unanswered, Unasked};

/// Answers the questions of a run, each in the engine's own words.
///
/// A face never calls an engine: it holds one, and hands it to the
/// function of its question, [`profile`](crate::profile()) today, which
/// spells the answer.
pub trait Engine: Send + Sync {
    /// Returns the profile of the graph that `asked` names.
    ///
    /// # Errors
    ///
    /// [`Unanswered::NoSuchFolder`], when the folder asked of is not
    /// there, or is no folder; [`Unanswered::NoRepository`], when it is in
    /// no repository; [`Unanswered::InsideRepository`], when it lies inside
    /// one and is not its top; [`Unanswered::BareRepository`], when it is,
    /// or lies inside, a repository with no working tree;
    /// [`Unanswered::Unreadable`], when it, or what it holds, cannot be
    /// read; [`Unanswered::NotATree`], when the entries that its tree
    /// lists are no tree's; and [`Unanswered::Unbuilt`], when no graph is
    /// built of what was read, a fault of the engine's own.
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered> {
        self.snapshot(asked).map(|(profile, _)| profile)
    }

    /// Returns the profile of the graph that `asked` names, as
    /// [`Engine::profile`] does, with that graph frozen: the bytes of its
    /// snapshot, which [`Opened::read`](crate::Opened::read) opens again.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::profile`].
    fn snapshot(&self, asked: &Asked) -> Result<(Profile, Vec<u8>), Unanswered>;

    /// Returns the witness that `question` asks of the graph of the
    /// repository that holds the folder that `asked` names: from its set
    /// to its second set, narrowed, avoiding its set to avoid.
    ///
    /// # Errors
    ///
    /// [`Unasked::NoPoint`], where its point is none; the refusals of
    /// [`Engine::profile`] that finding the repository gives, as
    /// [`Unasked::Unanswered`], save that a folder inside one is asked
    /// from; [`Unasked::NoSelector`], where a part writes no selector; the
    /// refusals of reading and building the graph; and
    /// [`Unasked::NamesNothing`], where a name of one of its sets names
    /// nothing of the graph: in this order.
    fn why(&self, asked: &Asked, question: &Question) -> Result<Chain, Unasked>;

    /// Returns what the set of `question` reaches on that graph: every
    /// file and package that the code could load from it, each with how
    /// surely, narrowed.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::why`], save that only its set may name nothing.
    fn reach(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked>;

    /// Returns what reaches the set of `question` on that graph: every
    /// file that could load it, each with how surely, narrowed.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::reach`].
    fn dependents(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked>;

    /// Returns the set that the selector of `question` names on that graph,
    /// each member with how surely: certain where the selector's lenient
    /// reading names it too.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::reach`], save that `question` gives no point;
    /// and, after [`Unasked::NoSelector`] and before the graph is built,
    /// [`Unasked::HoldsUnits`], where the selector holds a unit, and
    /// [`Unasked::HoldsMissing`], where it holds missing names, each at any
    /// depth.
    fn query(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked>;

    /// Returns the report of import-linter's contracts, read from the file
    /// that `file` names at the top of the repository that `asked` names,
    /// or from the first that holds them, and judged on its graph in the
    /// compatible reading.
    ///
    /// # Errors
    ///
    /// The refusals of [`Engine::profile`], as [`Unchecked::Unanswered`];
    /// [`Unchecked::NoFile`], where no file holds the contracts; and
    /// [`Unchecked::Unread`], where the file does not read, or names a root
    /// package that the graph lacks.
    fn check(&self, asked: &Asked, file: Option<&str>) -> Result<Checked, Unchecked>;

    /// Returns what a migration of import-linter's contracts writes in the
    /// repository that `asked` names, read from the file that `file` names
    /// at its top, or from the first that holds them, as [`Engine::check`]
    /// reads them: each file with its whole text, which the caller writes.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::check`], as [`Unmigrated::Unchecked`];
    /// [`Unmigrated::Unread`], where a check would not read the
    /// configuration, as it stands or as it would be written;
    /// [`Unmigrated::AlreadyDeclared`], where a configuration declares
    /// something; [`Unmigrated::OutputExists`], where a file stands where
    /// one is made; and [`Unmigrated::Unwritten`], where a file's text is
    /// not written, or git ignores the file or a link leads to it.
    fn migrate(&self, asked: &Asked, file: Option<&str>) -> Result<Migrated, Unmigrated>;

    /// Returns the flat file of import-linter's contracts that the
    /// declarations of the repository that `asked` names freeze to, read as
    /// [`Engine::judge`] reads them, on the graph of its head, to be made at
    /// `out`, a path from its top as `--config` reads one: with what of
    /// them it writes otherwise than declared, or not at all, and the file
    /// with its whole text, which the caller writes.
    ///
    /// # Errors
    ///
    /// The refusals of [`Engine::judge`] that what stands gives, as
    /// [`Unfrozen::Unread`]; [`Unfrozen::NoConfiguration`], where no
    /// configuration declares a rule or a unit;
    /// [`Unfrozen::OutputExists`], where a file of the tree stands at `out`;
    /// and [`Unfrozen::NothingToFreeze`], where the declarations hold no
    /// rule that a contract says.
    fn freeze(&self, asked: &Asked, out: &str) -> Result<Frozen, Unfrozen>;

    /// Returns the draft of the repository that `asked` names, its working
    /// tree, which declares nothing: the units that its package tree holds,
    /// each closed, with what it reads and publishes as the code stands, so
    /// that a check of it keeps every rule; and the configuration at the
    /// top that declares them, with its whole text, which the caller
    /// writes. A draft of no unit writes none.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::migrate`] that what stands, and what is written,
    /// give: [`Unmigrated::Unread`], [`Unmigrated::AlreadyDeclared`],
    /// [`Unmigrated::OutputExists`] and [`Unmigrated::Unwritten`]; a draft
    /// that a check would not keep is [`Unmigrated::Unread`] as a graph that
    /// is not built is, since either is a fault of the program.
    fn draft(&self, asked: &Asked) -> Result<Draft, Unmigrated>;

    /// Returns the check of the change of the repository that `asked`
    /// names, in the native reading: the default rules judged on its head,
    /// the working tree, or the revision that `asked` names, and on each
    /// merge base of the head's commit and `base`, or of the default branch
    /// of the history's remote where `base` names none
    /// (`docs/spec/check.md`).
    ///
    /// # Errors
    ///
    /// The refusals of [`Engine::profile`] and of `profile --at`, as
    /// [`Unresolved::Unanswered`](crate::resolve::Unresolved::Unanswered), with the side of the revision refused;
    /// [`Unjudged::InvalidConfiguration`], [`Unjudged::TwoConfigurations`]
    /// and [`Unjudged::UnknownKey`], of the configuration at the head's
    /// top; [`Unresolved::NoDefaultBase`](crate::resolve::Unresolved::NoDefaultBase), where no base is named and the
    /// history records no default branch; a cut history's refusal, or
    /// [`Unresolved::NoMergeBase`](crate::resolve::Unresolved::NoMergeBase), where the head and the base share no
    /// commit; and [`Unjudged::UnreadChange`], where a file that the change
    /// adds or changes, and that a held rule could judge, is not read whole
    /// on the head: in this order. It names as many rules and breaches of
    /// each as `named` says, and counts the rest.
    fn judge(&self, asked: &Asked, base: Option<&str>, named: Named) -> Result<Judged, Unjudged>;

    /// Returns the tests that the change of the repository that `asked`
    /// names owes, its head and its base, that `asking` names, as
    /// [`Engine::judge`] has them, with what the recording that it names
    /// shows, each test with its chain where it asks for them, and with the
    /// chain of the test module at the path that it writes, where it gives
    /// one (`docs/spec/impact.md`). A recording that does not read is a
    /// ground, and refuses nothing.
    ///
    /// # Errors
    ///
    /// [`Unimpacted::NoPath`], where the test writes no one path; the
    /// refusals of [`Engine::judge`] that the folder, the head and the base
    /// give, as [`Unimpacted::Unresolved`]; [`Unimpacted::NoTest`], where
    /// no test module of the head stands at that path; and
    /// [`Unimpacted::OutsideSuite`], where the policy's `suite` leaves out
    /// the one that stands there: in this order.
    fn impact(&self, asked: &Asked, asking: &Asking<'_>) -> Result<Impacted, Unimpacted> {
        self.impacting(asked, asking).outcome
    }

    /// Returns what [`Engine::impact`] returns, as the outcome, beside the
    /// recording that the run read where its file states a deprecated
    /// version, whatever the outcome: a refusal met after the recording was
    /// read carries it as an answer does, and one met before carries none.
    fn impacting(&self, asked: &Asked, asking: &Asking<'_>) -> Impacting;
}
