// SPDX-License-Identifier: MIT OR Apache-2.0
//! The history that lies: revisions in memory behind one lie at a time.

use ports::{MemoryRevisions, MemoryTree, Revision, Revisions, Tree as _, TreeError, TreePath};

use crate::tree::prepared::Prepared;

/// Names the one way in which a planted history lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lie {
    /// It lies in no way.
    None,
    /// It gives the tree under `main` for a name that it does not hold.
    GivesATree,
    /// It refuses a name that it does not hold as a cut history does,
    /// though it is whole.
    CutThoughWhole,
    /// It refuses a name that it does not hold as a whole history does,
    /// though it is cut.
    WholeThoughCut,
    /// It refuses, as a cut history does, a name that it holds.
    RefusesWhatItHolds,
    /// Its trees say the name that was asked as their id.
    IdIsTheName,
    /// Its trees under `main` and `v1` say that they are the working tree.
    NamesSayWorking,
    /// Its tree under `next` says that it is the working tree.
    OtherSaysWorking,
    /// Its trees say one id, whatever their revision.
    OneIdForAll,
    /// Under every name it gives the files of `main`, each under the id
    /// of the name's own revision.
    FilesOfMain,
    /// Under `v1` it gives the files of `next`, under the id of `v1`'s
    /// own revision.
    OneNameGivesOtherFiles,
    /// Under `v1` it gives the entries of `v1`'s own revision, with other
    /// bytes in `README.md`.
    OneNameGivesOtherBytes,
    /// It says that each commit that it holds was made at the start of
    /// 1970, as the default of a history once did.
    MadeAtZero,
}

/// When the planted history's commits under `main` and `v1` were made, in
/// seconds from the start of 1970.
pub(super) const MAIN_MADE: i64 = 1_700_000_000;

/// When the planted history's commit under `next` was made.
pub(super) const NEXT_MADE: i64 = 1_700_003_600;

/// A history in memory that lies in one way.
pub(super) struct Planted {
    /// The honest history.
    honest: MemoryRevisions,
    /// The way in which this one lies.
    lie: Lie,
}

/// Names whether a planted history is whole or cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kept {
    /// The history is whole.
    Whole,
    /// The history is cut, as a shallow clone's is.
    Cut,
}

/// Returns a history, whole or cut as `kept` says, that holds the suite's
/// base as the revision `r1` under the names `main` and `v1`, and its head
/// as `r2` under `next`, and that lies as `lie` says.
pub(super) fn planted(kept: Kept, lie: Lie) -> Planted {
    let tree = |prepared: Prepared, id: &str| {
        prepared
            .in_memory(Revision::Fixed(id.to_owned()))
            .expect("a prepared tree stands in memory")
    };
    let base = tree(Prepared::base(), "r1");
    let honest = MemoryRevisions::new()
        .with("main", base.clone())
        .with("v1", base)
        .with("next", tree(Prepared::head(), "r2"))
        .with_time("main", MAIN_MADE)
        .with_time("v1", MAIN_MADE)
        .with_time("next", NEXT_MADE);
    Planted {
        honest: match kept {
            Kept::Whole => honest,
            Kept::Cut => honest.cut(),
        },
        lie,
    }
}

impl Revisions for Planted {
    type Tree = MemoryTree;

    fn tree(&self, name: &str) -> Result<MemoryTree, TreeError> {
        let revision = name.to_owned();
        match (self.honest.tree(name), self.lie) {
            (Ok(_), Lie::RefusesWhatItHolds) => Err(TreeError::Shallow { revision }),
            (Ok(tree), Lie::IdIsTheName) => Ok(tree.at(Revision::Fixed(revision))),
            (Ok(tree), Lie::NamesSayWorking) if name != "next" => Ok(tree.at(Revision::Working)),
            (Ok(tree), Lie::OtherSaysWorking) if name == "next" => Ok(tree.at(Revision::Working)),
            (Ok(tree), Lie::OneIdForAll) => Ok(tree.at(Revision::Fixed("one".to_owned()))),
            (Ok(tree), Lie::FilesOfMain) => Ok(self.honest.tree("main")?.at(tree.revision())),
            (Ok(tree), Lie::OneNameGivesOtherFiles) if name == "v1" => {
                Ok(self.honest.tree("next")?.at(tree.revision()))
            }
            (Ok(tree), Lie::OneNameGivesOtherBytes) if name == "v1" => {
                tree.with_file(TreePath::new("README.md")?, "other bytes\n")
            }
            (Err(TreeError::NoSuchRevision { .. }), Lie::GivesATree) => self.honest.tree("main"),
            (Err(TreeError::NoSuchRevision { .. }), Lie::CutThoughWhole) => {
                Err(TreeError::Shallow { revision })
            }
            (Err(TreeError::Shallow { .. }), Lie::WholeThoughCut) => {
                Err(TreeError::NoSuchRevision { revision })
            }
            (answer, _) => answer,
        }
    }

    fn commit(&self, name: &str) -> Result<String, TreeError> {
        self.honest.commit(name)
    }

    fn made(&self, name: &str) -> Result<i64, TreeError> {
        if self.lie == Lie::MadeAtZero {
            return self.honest.commit(name).map(|_| 0);
        }
        self.honest.made(name)
    }
}
