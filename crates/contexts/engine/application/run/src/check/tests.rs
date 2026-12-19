// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check in the native reading, asked of the engine that builds both graphs over the in-memory forms of the ports and Ruff's parser: `heads.rs`, the head and its commit; `ignored.rs`, a missing import whose file would stand at an ignored path; `bases.rs`, the base, its refusals and several merge bases; `moved.rs`, a file that the change moves; `named.rs`, which rules and breaches a check names of those that it counts, and whether it refuses the change; `configured.rs`, the configuration at the top; `declared.rs`, the rules that it declares, judged beside the default rules; `drawn.rs`, every record that it writes over drawn trees, read back; `order.rs`, which refusal comes first; `refuses.rs`, whether a rule refuses the change as its mode says, and what of a declared rule matches nothing; `rules.rs`, the default rules judged and compared; `shared.rs`, a forbid whose subject and second set share a file; `unread.rs`, the files that a change touches and the head does not read whole.

use parse_ruff::Ruff;
use ports::{
    MemoryCaches, MemoryFolders, MemoryProjects, MemoryRevisions, MemoryTree, Revision, TreePath,
};

use std::collections::BTreeMap;

use ::rules::Declaration;
use graph::{Atoms, Base, Graph, Head};

use crate::build::{IgnoredAt, Threads};
use crate::check::judging::Ruled;
use crate::check::{Judged, Named, Unjudged};
use crate::check::{Moves, ruled_with};
use crate::engine::{Asked, Building, Engine, Outside};

mod bases;
mod configured;
mod declared;
mod drawn;
mod grants;
mod heads;
mod ids;
mod ignored;
mod moved;
mod named;
mod order;
mod refuses;
mod rules;
mod shared;
mod units;
mod unread;

/// The folder that every check here is asked of.
pub(crate) const FOLDER: &str = "shop";

/// The engine of these tests.
pub(crate) type Checking = Building<MemoryFolders, Ruff, MemoryProjects, MemoryCaches>;

/// Returns the tree of `files`, each a path and its bytes, of `revision`.
pub(crate) fn tree(revision: Revision, files: &[(&str, &str)]) -> MemoryTree {
    files
        .iter()
        .fold(MemoryTree::new(revision), |tree, (path, bytes)| {
            tree.with_file(TreePath::new(*path).unwrap(), *bytes)
                .unwrap()
        })
}

/// Returns the tree of `files` at the commit `id`.
pub(crate) fn commit(id: &str, files: &[(&str, &str)]) -> MemoryTree {
    tree(Revision::Fixed(id.to_owned()), files)
}

/// Returns the history whose commit `c1` holds `base` and its child `c2`
/// holds `head`, `HEAD` at `c2`, and whose remote's default branch,
/// `origin/main`, stands at `c1`.
pub(crate) fn history(base: &[(&str, &str)], head: &[(&str, &str)]) -> MemoryRevisions {
    MemoryRevisions::new()
        .with("c1", commit("c1", base))
        .with_parents("c2", commit("c2", head), &["c1"])
        .named("HEAD", "c2")
        .named("origin/main", "c1")
        .with_default("origin/main")
}

/// Returns the engine over the folder `shop`, whose working tree holds
/// `working` and whose history is `history`, its projects read by
/// `projects`.
pub(crate) fn engine(
    working: &[(&str, &str)],
    history: MemoryRevisions,
    projects: MemoryProjects,
) -> Checking {
    engine_of(tree(Revision::Working, working), history, projects)
}

/// Returns the engine of [`engine`], whose working tree is `working`.
pub(crate) fn engine_of(
    working: MemoryTree,
    history: MemoryRevisions,
    projects: MemoryProjects,
) -> Checking {
    Building::new(Outside {
        trees: MemoryFolders::new()
            .with(FOLDER, working)
            .with_history(FOLDER, history),
        parser: Ruff,
        projects,
        caches: MemoryCaches::new(),
        threads: Threads::ONE,
    })
}

/// How many rules and breaches of each the checks of these tests name, as
/// `ordy check` names them.
pub(crate) const NAMED: usize = 20;

/// Returns what `rules` say of `head` compared with each of `bases`, as
/// [`ruled_with`](crate::check::ruled_with) says it, with no rule that units
/// make and none held to its unit.
pub(crate) fn ruled(
    head: &Graph<'_, Head>,
    bases: &[(Graph<'_, Base>, &Moves)],
    rules: &[Declaration],
    outside: (&[String], &[IgnoredAt]),
) -> Ruled {
    let narrowed = BTreeMap::new();
    let ruling = (
        (rules, &[][..], &narrowed, (&[][..], &[][..])),
        &[][..],
        Vec::new(),
    );
    ruled_with(
        &Atoms::of(head),
        bases,
        ruling,
        (outside, Named::AtMost(NAMED)),
    )
}

/// Returns the check of `shop` that `engine` answers, against the default
/// branch.
fn judged(engine: &Checking) -> Result<Judged, Unjudged> {
    engine.judge(&Asked::at(FOLDER), None, Named::AtMost(NAMED))
}
