// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of a base and a head paired: by their paths, and across the moves of a change, each breach then named in the other graph's paths (7.11 and 7.12 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{File, Graph};
use crate::selector::Node;

use super::super::breach::{Identity, Member};

/// The moves of a change, as whatever gives the two graphs gives them:
/// each from a path of the base to a path of the head, in the order given,
/// a move given twice read once (7.11).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moves(Vec<(File, File)>);

impl Moves {
    /// Returns the moves `given`, each from a path of the base to a path of
    /// the head.
    #[must_use]
    pub fn of(given: &[(&str, &str)]) -> Self {
        Self(
            given
                .iter()
                .map(|(from, to)| ((*from).to_owned(), (*to).to_owned()))
                .collect(),
        )
    }

    /// Returns each move, from a path of the base to a path of the head, in
    /// the order given.
    pub fn each(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(from, to)| (from.as_str(), to.as_str()))
    }

    /// Returns the same moves, given in the order of `order`, a list of
    /// their places.
    #[must_use]
    pub fn in_order(&self, order: &[usize]) -> Self {
        Self(
            order
                .iter()
                .filter_map(|at| self.0.get(*at).cloned())
                .collect(),
        )
    }

    /// Returns how many moves were given.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns whether no move was given.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The files of a base and a head paired (7.11): a file of the base and a
/// file of the head where their paths are the same, or where a move takes
/// the one to the other, the base holding no file at the head's path and
/// the head none at the base's, and no other move naming either path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    /// The base's files, each with the head's file that it is paired with.
    heads: BTreeMap<File, File>,
    /// The head's files, each with the base's file that it is paired with.
    bases: BTreeMap<File, File>,
}

impl Moved {
    /// Returns the head's file paired with the base's file `file`, none
    /// where the head holds none paired with it.
    #[must_use]
    pub fn head(&self, file: &str) -> Option<&str> {
        self.heads.get(file).map(String::as_str)
    }

    /// Returns the base's file paired with the head's file `file`, none
    /// where the base holds none paired with it.
    #[must_use]
    pub fn base(&self, file: &str) -> Option<&str> {
        self.bases.get(file).map(String::as_str)
    }
}

/// Returns the files of `base` and `head` paired, by their paths and across
/// `moves` (7.11): a move pairs where the base holds a file at its first
/// path and none at its second, the head a file at its second and none at
/// its first, and no other move names either path; any other move pairs
/// nothing.
#[must_use]
pub fn moved(base: &Graph, head: &Graph, moves: &Moves) -> Moved {
    let (olds, news): (BTreeSet<&str>, BTreeSet<&str>) = (
        base.files().iter().map(String::as_str).collect(),
        head.files().iter().map(String::as_str).collect(),
    );
    let given: BTreeSet<(&str, &str)> = moves.each().collect();
    let mut named: BTreeMap<&str, usize> = BTreeMap::new();
    for (from, to) in &given {
        *named.entry(from).or_default() += 1;
        *named.entry(to).or_default() += 1;
    }
    let once = |path: &str| named.get(path) == Some(&1);
    let mut paired = Moved::default();
    for both in olds.intersection(&news) {
        paired.heads.insert((*both).to_owned(), (*both).to_owned());
        paired.bases.insert((*both).to_owned(), (*both).to_owned());
    }
    for (from, to) in given {
        let stands = olds.contains(from) && !news.contains(from);
        let arrives = news.contains(to) && !olds.contains(to);
        if stands && arrives && once(from) && once(to) {
            paired.heads.insert(from.to_owned(), to.to_owned());
            paired.bases.insert(to.to_owned(), from.to_owned());
        }
    }
    paired
}

/// Returns `identity` with each file that names it, its member at the grain
/// of files, the file that it reaches, each member of an acyclic pair and a
/// bound's member, read through `path` into the other graph's file paired
/// with it, an acyclic pair's members in the order of their new names;
/// none where a file has no file paired with it (7.12). A unit, an external
/// package and a missing name are named as they are.
#[must_use]
pub fn named(identity: &Identity, path: impl Fn(&str) -> Option<String>) -> Option<Identity> {
    let member = |member: &Member| match member {
        Member::File(file) => path(file).map(Member::File),
        Member::Unit(name) => Some(Member::Unit(name.clone())),
    };
    match identity {
        Identity::Forbid {
            rule,
            member: one,
            reached,
        } => Some(Identity::Forbid {
            rule: rule.clone(),
            member: member(one)?,
            reached: match reached {
                Node::File(file) => Node::File(path(file)?),
                Node::External(name) => Node::External(name.clone()),
                Node::Missing(name) => Node::Missing(name.clone()),
            },
        }),
        Identity::Acyclic {
            rule,
            first,
            second,
        } => {
            let (one, other) = (member(first)?, member(second)?);
            let (first, second) = if one <= other {
                (one, other)
            } else {
                (other, one)
            };
            Some(Identity::Acyclic {
                rule: rule.clone(),
                first,
                second,
            })
        }
        Identity::Bound {
            rule,
            side,
            member: one,
        } => Some(Identity::Bound {
            rule: rule.clone(),
            side: *side,
            member: match one {
                Some(one) => Some(member(one)?),
                None => None,
            },
        }),
    }
}
