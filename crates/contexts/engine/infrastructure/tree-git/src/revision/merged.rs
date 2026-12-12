// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commits of a history that a check is asked between: the commit
//! that a name names and when it was made, the merge bases of two, and the
//! default branch of the remote that the history follows.

use gix::bstr::ByteSlice as _;
use gix::refs::{Category, TargetRef};
use ports::{DefaultBase, OFFERED, ORIGIN, TreeError};

use super::named::resolved;

/// Returns `repository` as a fixed revision reads it: no replacement that
/// it keeps is followed.
fn unreplaced(repository: &gix::Repository) -> gix::Repository {
    let mut repository = repository.clone();
    repository.objects.ignore_replacements = true;
    repository
}

/// Returns the refusal of a history that cannot be read, as `why` says,
/// where `what` was asked of it.
fn unreadable(what: String, why: &impl ToString) -> TreeError {
    TreeError::Unreadable {
        what,
        why: why.to_string(),
    }
}

/// Returns the history's id of the commit that `name` names in
/// `repository`, as `named.rs` resolves a name for a fixed revision.
///
/// # Errors
///
/// Those of `named.rs`.
pub(crate) fn commit(repository: &gix::Repository, name: &str) -> Result<String, TreeError> {
    let (commit, _) = resolved(&unreplaced(repository), name)?;
    Ok(commit.to_string())
}

/// Returns when the commit that `name` names in `repository` was made: its
/// committer's time, in seconds from the start of 1970 in UTC.
///
/// # Errors
///
/// Those of `named.rs`; [`TreeError::Unreadable`], where the commit
/// cannot be read.
pub(crate) fn made(repository: &gix::Repository, name: &str) -> Result<i64, TreeError> {
    let repository = unreplaced(repository);
    let (id, _) = resolved(&repository, name)?;
    let what = || format!("The commit `{name}`");
    let commit = repository
        .find_commit(id)
        .map_err(|error| unreadable(what(), &error))?;
    let time = commit.time().map_err(|error| unreadable(what(), &error))?;
    Ok(time.seconds)
}

/// Returns each merge base of the commits that `one` and `other` name in
/// `repository`, by their ids in the order of the ids, as `git merge-base
/// --all` gives them over the parents that the history records; none where
/// they share no commit that the history holds. No replacement or graft is
/// followed, as for a fixed revision, so that where the repository keeps
/// one, git's own answer may differ. In a cut history the walk goes on
/// through a commit that the history marks as cut to each parent whose
/// commit it holds all the same, and a commit whose parents it does not
/// hold ends the walk there.
///
/// # Errors
///
/// Those of `named.rs`, for either name; [`TreeError::Unreadable`], where
/// a commit on the way cannot be read.
pub(crate) fn merge_bases(
    repository: &gix::Repository,
    one: &str,
    other: &str,
) -> Result<Vec<String>, TreeError> {
    let repository = unreplaced(repository);
    let (first, _) = resolved(&repository, one)?;
    let (second, _) = resolved(&repository, other)?;
    let bases = repository
        .merge_bases_many(first, &[second])
        .map_err(|error| {
            unreadable(format!("The history between `{one}` and `{other}`"), &error)
        })?;
    let mut ids: Vec<String> = bases.into_iter().map(|id| id.to_string()).collect();
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

/// Returns the remote of the upstream of the branch that `repository`'s
/// `HEAD` names, where that branch has one that is a remote by name: none
/// for a detached head, a branch with no upstream, an upstream that is
/// the repository itself (`.`) or a remote written as an address. A
/// branch has an upstream, as git reads it, only where its settings name
/// both its remote, `branch.<name>.remote`, and the branch to merge,
/// `branch.<name>.merge`.
fn upstream(repository: &gix::Repository) -> Option<String> {
    let head = repository.head_name().ok()??;
    let (category, short) = head.as_ref().category_and_short_name()?;
    (category == Category::LocalBranch).then_some(())?;
    let fetch = gix::remote::Direction::Fetch;
    repository
        .branch_remote_ref_name(head.as_ref(), fetch)?
        .ok()?;
    let remote = repository.branch_remote_name(short, fetch)?;
    let name = remote.as_symbol()?;
    (name != ".").then(|| name.to_owned())
}

/// Returns whether `repository` holds the reference `name` and it leads
/// to an object.
///
/// # Errors
///
/// [`TreeError::Unreadable`], where its references cannot be read.
fn holds(repository: &gix::Repository, name: &str) -> Result<bool, TreeError> {
    let found = repository
        .try_find_reference(name)
        .map_err(|error| unreadable(format!("The reference `{name}`"), &error))?;
    Ok(found.is_some_and(|mut reference| reference.peel_to_id().is_ok()))
}

/// Returns the default branch of the remote that `repository` follows,
/// the remote of the current branch's upstream where it has one and
/// [`ORIGIN`] otherwise: the branch that `refs/remotes/<remote>/HEAD`
/// names, where it names one that the history holds; or else the remote,
/// with each of its branches named in [`OFFERED`] that the history holds.
///
/// # Errors
///
/// [`TreeError::Unreadable`], where its references cannot be read.
pub(crate) fn default_base(repository: &gix::Repository) -> Result<DefaultBase, TreeError> {
    let remote = upstream(repository).unwrap_or_else(|| ORIGIN.to_owned());
    let head = format!("refs/remotes/{remote}/HEAD");
    let found = repository
        .try_find_reference(head.as_str())
        .map_err(|error| unreadable(format!("The reference `{head}`"), &error))?;
    if let Some(reference) = found {
        let full = match reference.target() {
            TargetRef::Symbolic(name) => name.as_bstr().to_str_lossy().into_owned(),
            TargetRef::Object(_) => head.clone(),
        };
        if holds(repository, &full)? {
            let shown = full
                .strip_prefix("refs/remotes/")
                .unwrap_or(&full)
                .to_owned();
            return Ok(DefaultBase::Found { name: full, shown });
        }
    }
    let mut branches = Vec::new();
    for branch in OFFERED {
        if holds(repository, &format!("refs/remotes/{remote}/{branch}"))? {
            branches.push(format!("{remote}/{branch}"));
        }
    }
    Ok(DefaultBase::Absent {
        branches: nearest_first(repository, branches),
        remote,
    })
}

/// Returns `branches`, each as git shows a remote's branch, the nearest to
/// `HEAD` first, as [`DefaultBase::Absent`] orders them: by the fewest
/// commits that `HEAD` reaches and a merge base of the branch and `HEAD`
/// does not, as `git rev-list --count <base>..HEAD` counts them; a branch
/// with no merge base, or whose distance cannot be read, and each where
/// `HEAD` names no commit, last; and those as near as each other in their
/// order. No replacement or graft is followed, as for the merge bases.
fn nearest_first(repository: &gix::Repository, mut branches: Vec<String>) -> Vec<String> {
    let repository = unreplaced(repository);
    let head = resolved(&repository, "HEAD").ok().map(|(head, _)| head);
    let distance = |branch: &String| {
        let head = head?;
        let (tip, _) = resolved(&repository, &format!("refs/remotes/{branch}")).ok()?;
        let bases = repository.merge_bases_many(tip, &[head]).ok()?;
        bases
            .into_iter()
            .filter_map(|base| {
                let walk = repository.rev_walk([head]).with_hidden([base]).all().ok()?;
                walk.map(|commit| commit.ok().map(|_| 1))
                    .sum::<Option<usize>>()
            })
            .min()
    };
    branches.sort_by_cached_key(|branch| distance(branch).unwrap_or(usize::MAX));
    branches
}
