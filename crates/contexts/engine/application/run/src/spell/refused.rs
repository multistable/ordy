// SPDX-License-Identifier: MIT OR Apache-2.0
//! A question refused: the refusal in the published language, and the folder that a next action may name.

use compat::Roots;
use formats::{Quoting, Refusal, echo};

use crate::Because;
use crate::check::Unjudged;
use crate::compatible::{Cure, Unchecked};
use crate::engine::Unanswered;
use crate::question::Posed;
use crate::resolve::{Side, Unresolved};

/// The option that names the revision of a profile, and the head of a change, as a refusal's `details.option` writes it.
pub(crate) const AT: &str = "--at";

/// The option that names the revision whose merge bases are a change's base.
pub(crate) const BASE: &str = "--base";

/// How many of the files of an `unread_change` its `details.files` names at most.
const SHOWN_FILES: usize = 10;

/// Returns `why` as a refusal's detail carries it, written again with fewer characters of each text that it quotes at each step that a line gives way.
pub(crate) fn quoting(why: &Because) -> Quoting {
    Quoting::new(|most| why.written(most))
}

/// What a face is handed for a question that is not answered: the refusal, and the folder of the program's own finding that a next action may name.
///
/// A next action names no word of the caller's, so a folder that it names
/// is one that the engine found, as the system gives it. The refusal's own
/// details may hold a folder that is not one, such as a repository's top
/// that the system could not resolve, which may hold the words by which
/// the caller reached it: `found` says which folder, if any, a next action
/// may name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The refusal, in the published language.
    pub refusal: Refusal,
    /// The repository's top, as the refusal carries it, where the refusal
    /// is `inside_repository` and the engine gave the top as the system
    /// gives it, every link resolved; nothing otherwise.
    pub found: Option<String>,
    /// Where a name of a question's set names nothing: where the name is
    /// one path that is no glob, or one package, the set's canonical form
    /// with the name replaced, wherever the set writes it, by each of the
    /// graph's files, or packages, nearest to it, each set none of whose
    /// names names nothing. Where `impact`'s test names none, or names one
    /// that the policy's suite leaves out (`outside_suite`), the paths of
    /// the tests of the suite nearest to it, each from the top. At most
    /// three, the nearest first; none otherwise.
    pub nearest: Vec<String>,
    /// Where a name of a question's set names nothing, the question as the
    /// program wrote it, which a next action asks again with a set of
    /// `nearest` in place of that set; nothing otherwise.
    pub posed: Option<Posed>,
    /// Where a check names no base and the history records no default
    /// branch, the branches of its remote named `main`, `master` or `dev`
    /// that the history holds, as git shows them, which a next action
    /// checks against; none otherwise.
    pub offered: Vec<String>,
    /// Where `impact` asks about one test, and its words read as one path,
    /// that path's canonical form, `//` and the path from the top, which a
    /// next action that asks the same change again carries; nothing
    /// otherwise.
    pub test: Option<String>,
}

impl Refused {
    /// Returns the refusal of a check of `folder`.
    pub(crate) fn unchecked(folder: &str, unchecked: Unchecked) -> Self {
        let refusal = match unchecked {
            Unchecked::Unanswered(unanswered) => return Self::of(folder, unanswered),
            Unchecked::NoFile { file, .. } => {
                Refusal::no_contract_file(&echo(folder), &echo(&file))
            }
            Unchecked::Unread { file, why, cure } => {
                let refusal = Refusal::invalid_contract_file(&echo(&file), &echo(&why));
                match cure {
                    Some(Cure { roots, stated }) => {
                        let roots = match roots {
                            Roots::Found(roots) => roots,
                            Roots::Unsure => Vec::new(),
                        };
                        if stated {
                            refusal.replacing_roots(&roots)
                        } else {
                            refusal.naming_roots(&roots)
                        }
                    }
                    None => refusal,
                }
            }
            Unchecked::UnreadFile { file, why } => Refusal::unread_file(&echo(&file), &echo(&why)),
        };
        Self::alone(refusal)
    }

    /// Returns `refusal`, with no folder, name or branch that a next action
    /// may name.
    pub(super) const fn alone(refusal: Refusal) -> Self {
        Self {
            refusal,
            found: None,
            nearest: Vec::new(),
            posed: None,
            offered: Vec::new(),
            test: None,
        }
    }

    /// Returns the refusal of a question of the folder `folder`, as it was
    /// asked, that has no answer as `unanswered` says, with the top that a
    /// next action may name where the engine gave it resolved: a revision
    /// refused is one that `--at` named.
    pub(crate) fn of(folder: &str, unanswered: Unanswered) -> Self {
        Self::named(folder, unanswered, AT)
    }

    /// Returns the refusal of [`Refused::of`], a revision refused being one
    /// that `option` named, or would have named.
    pub(crate) fn named(folder: &str, unanswered: Unanswered, option: &str) -> Self {
        let folder = echo(folder);
        let (refusal, found) = match unanswered {
            Unanswered::NoSuchFolder { .. } => (Refusal::unknown_folder(&folder), None),
            Unanswered::NoRepository { .. } => (Refusal::no_repository(&folder), None),
            Unanswered::InsideRepository { top, resolved, .. } => {
                let top = echo(&top);
                (
                    Refusal::inside_repository(&folder, &top),
                    resolved.then_some(top),
                )
            }
            Unanswered::BareRepository { .. } => (Refusal::bare_repository(&folder), None),
            Unanswered::Unreadable { why, .. } => {
                (Refusal::unreadable_folder(&folder, &echo(&why)), None)
            }
            Unanswered::NotATree { path, twice, .. } => {
                let why = if twice { "twice" } else { "beneath" };
                (Refusal::not_a_tree(&folder, &echo(&path), why), None)
            }
            Unanswered::NoSuchRevision { revision, .. } => (
                Refusal::no_such_revision(&folder, &echo(&revision), option),
                None,
            ),
            Unanswered::ShallowHistory { revision, .. } => (
                Refusal::shallow_history(&folder, &echo(&revision), option),
                None,
            ),
            Unanswered::MissingObjects { revision, path, .. } => {
                let path = echo(path.as_deref().unwrap_or("."));
                let refusal = Refusal::missing_objects(&folder, &revision, &path, option);
                (refusal, None)
            }
            Unanswered::InvalidPath {
                revision,
                path,
                why,
                ..
            } => {
                let (path, why) = (echo(&path), echo(&why));
                let refusal = Refusal::invalid_path(&folder, &revision, &path, &why, option);
                (refusal, None)
            }
            Unanswered::TwoConfigurations { .. } => (Refusal::two_configurations(&folder), None),
            Unanswered::InvalidConfiguration {
                file, line, why, ..
            } => (
                Refusal::invalid_configuration(&echo(&file), quoting(&why), line),
                None,
            ),
            Unanswered::Unbuilt { why, .. } => (Refusal::unbuilt_graph(&folder, &echo(&why)), None),
        };
        Self {
            found,
            ..Self::alone(refusal)
        }
    }

    /// Returns the refusal of a change of the folder `folder`, as it was
    /// asked, that has no head or no base: a revision refused names the
    /// option of its side; a change with no base and no default branch
    /// offers the branches that the history holds.
    pub(crate) fn unresolved(folder: &str, unresolved: Unresolved) -> Self {
        match unresolved {
            Unresolved::Unanswered { unanswered, side } => {
                let option = match side {
                    Side::Head => AT,
                    Side::Base => BASE,
                };
                Self::named(folder, unanswered, option)
            }
            Unresolved::NoDefaultBase {
                remote, branches, ..
            } => Self {
                offered: branches,
                ..Self::alone(Refusal::no_default_base(&echo(folder), &echo(&remote)))
            },
            Unresolved::NoMergeBase { revision, .. } => Self::alone(Refusal::no_merge_base(
                &echo(folder),
                &echo(&revision),
                BASE,
            )),
        }
    }

    /// Returns the refusal of a check in the native reading of the folder
    /// `folder`, as it was asked.
    pub(crate) fn unjudged(folder: &str, unjudged: Unjudged) -> Self {
        let refusal = match unjudged {
            Unjudged::Unresolved(unresolved) => return Self::unresolved(folder, unresolved),
            Unjudged::TwoConfigurations { .. } => Refusal::two_configurations(&echo(folder)),
            Unjudged::InvalidConfiguration { file, line, why } => {
                Refusal::invalid_configuration(&echo(&file), quoting(&why), line)
            }
            Unjudged::UnknownKey {
                file,
                key,
                nearest,
                line,
            } => Refusal::unknown_key(&echo(&file), &echo(&key), &nearest, line),
            Unjudged::UnreadChange { files, .. } => {
                let shown: Vec<String> = files
                    .iter()
                    .take(SHOWN_FILES)
                    .map(|file| echo(file))
                    .collect();
                Refusal::unread_change(&echo(folder), &shown, files.len())
            }
        };
        Self::alone(refusal)
    }
}
