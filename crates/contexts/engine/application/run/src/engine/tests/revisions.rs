// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile of a fixed revision of the repository at the folder asked: the revision's own files, named by the history's id; the refusals of a name that its history does not hold; and the graph that a run of another revision with the same files kept, taken by the id of the files, and, as a working tree's, only under the context of this build's linking.

use ports::{Caches, MemoryCaches, MemoryFolders, MemoryRevisions, MemoryTree, Revision, TreePath};

use super::kept_graph::{Counted, FILES, answers, fresh, here, parser, projects, shop};
use crate::build::{self, Threads};
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};
use crate::profile::Profile;
use crate::question::Unasked;

/// Returns the tree of `files` at the revision `id`, whose files a history holds under `held`, standing at the place `here`.
fn at(id: &str, held: &str, files: &[(&str, &str)]) -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Fixed(id.to_owned()));
    for (path, bytes) in files {
        tree = tree
            .with_file(TreePath::new(*path).unwrap(), *bytes)
            .unwrap();
    }
    tree.standing_at(here()).holding_files_as(held)
}

/// Returns `FILES` with `src/shop/price.py` importing `shop.cart`, which closes a cycle of two files.
fn cyclic() -> Vec<(&'static str, &'static str)> {
    FILES
        .iter()
        .map(|(path, bytes)| match *path {
            "src/shop/price.py" => (*path, "import shop.cart\n"),
            _ => (*path, *bytes),
        })
        .collect()
}

/// Returns the engine over `shop`, a working tree of `README.md` alone, whose history is `history`, and `same`, a working tree of `FILES`, with `caches`.
fn engine(
    history: MemoryRevisions,
    caches: MemoryCaches,
) -> Building<MemoryFolders, ports::MemoryParser, ports::MemoryProjects, MemoryCaches> {
    let alone = MemoryTree::new(Revision::Working)
        .with_file(TreePath::new("README.md").unwrap(), "# shop\n")
        .unwrap();
    let mut same = MemoryTree::new(Revision::Working);
    for (path, bytes) in FILES {
        same = same.with_file(TreePath::new(path).unwrap(), bytes).unwrap();
    }
    Building::new(Outside {
        trees: MemoryFolders::new()
            .with("shop", alone)
            .with("same", same)
            .with_history("shop", history),
        parser: parser(),
        projects: projects(),
        caches,
        threads: Threads::ONE,
    })
}

/// Returns the parts of `profile` that its files decide: all but its revision.
fn of_the_files(profile: &Profile) -> String {
    format!(
        "{:?}",
        (
            profile.files(),
            profile.roots(),
            profile.imports(),
            profile.cycles(),
            profile.possible()
        )
    )
}

/// A profile at a revision reads that revision's files and names it by the history's id, and a name that the history does not hold is refused as the history says.
///
/// Scenario: the folder `shop` holds a working tree of `README.md` alone, and a history whose revision `v1`, of id `c1`, holds `FILES`; beside it, `same` is a working tree of `FILES`. The profile of `shop` is asked at `v1`, at `nope`, and at `nope` of the same history cut; the profile of `same` is asked as it stands, and at `v1`.
///
/// Expected behavior:
/// - the profile at `v1` names the fixed revision `c1`;
/// - all else that it holds is what the profile of `same`, the same files as they stand, holds;
/// - `nope` is refused as no such revision, and in the cut history as a history that is cut, each with the folder and the name asked;
/// - `same` at `v1`, a folder whose tree no history holds, is refused as no repository.
#[test]
fn a_profile_at_a_revision_reads_its_files_and_a_name_that_names_nothing_is_refused() {
    let history = MemoryRevisions::new().with("v1", at("c1", "t1", &FILES));
    let whole = engine(history.clone(), MemoryCaches::new());
    let cut = engine(history.cut(), MemoryCaches::new());

    let profile = whole.profile(&Asked::at("shop").at_revision("v1"));
    let standing = whole.profile(&Asked::at("same"));
    let nope = whole.profile(&Asked::at("shop").at_revision("nope"));
    let before_the_cut = cut.profile(&Asked::at("shop").at_revision("nope"));
    let no_history = whole.profile(&Asked::at("same").at_revision("v1"));

    let (profile, standing) = (profile.unwrap(), standing.unwrap());
    assert_eq!(profile.revision(), &Revision::Fixed("c1".to_owned()));
    assert_eq!(of_the_files(&profile), of_the_files(&standing));
    let named = |folder: &str| (folder.to_owned(), "nope".to_owned());
    let (folder, revision) = named("shop");
    assert_eq!(
        nope,
        Err(Unasked::Unanswered(Unanswered::NoSuchRevision {
            folder,
            revision
        }))
    );
    let (folder, revision) = named("shop");
    assert_eq!(
        before_the_cut,
        Err(Unasked::Unanswered(Unanswered::ShallowHistory {
            folder,
            revision
        }))
    );
    assert!(
        matches!(
            no_history,
            Err(Unasked::Unanswered(Unanswered::NoRepository { .. }))
        ),
        "{no_history:?}"
    );
}

/// A revision whose files a history holds under an id that a run kept a graph for is answered from that graph, and one under another id from its own files.
///
/// Scenario: the history of `shop` holds `v1`, of id `c1`, with `FILES` under the id `t1`; `v2`, of id `c2`, said to hold its files under `t1` too, though its `price.py` closes a cycle; and `v3`, of id `c3`, with those same files under `t3`. With one cache, the profile is asked at `v1`, then at `v2` and at `v3`; and at `v2` with a cache that holds nothing.
///
/// Expected behavior:
/// - the profile at `v1` holds no cycle;
/// - the profile at `v2` with the cache names `c2`, and holds no cycle: the graph kept for `t1` is taken, and no file of `v2` is read;
/// - the profile at `v2` with no cache holds the one cycle, as its own files say;
/// - the profile at `v3`, under an id that no run kept, holds the one cycle too.
#[test]
fn a_revision_whose_files_were_kept_under_their_id_is_answered_from_that_graph() {
    let history = MemoryRevisions::new()
        .with("v1", at("c1", "t1", &FILES))
        .with("v2", at("c2", "t1", &cyclic()))
        .with("v3", at("c3", "t3", &cyclic()));
    let caches = MemoryCaches::new();
    let kept = engine(history.clone(), caches.clone());
    let asked = |name: &str| Asked::at("shop").at_revision(name);

    let first = kept.profile(&asked("v1")).unwrap();
    let taken = kept.profile(&asked("v2")).unwrap();
    let own = kept.profile(&asked("v3")).unwrap();
    let fresh = engine(history, MemoryCaches::new())
        .profile(&asked("v2"))
        .unwrap();

    assert_eq!(first.cycles().len(), 0);
    assert_eq!(taken.revision(), &Revision::Fixed("c2".to_owned()));
    assert_eq!(taken.cycles().len(), 0);
    assert_eq!(fresh.cycles().len(), 1);
    assert_eq!(own.cycles().len(), 1);
}

/// A graph kept under the context of another linking's number is taken neither for a working tree nor for a revision's files, and each answer is the one that linking anew gives.
///
/// Scenario: the context of this build's runs, and the same context with linking's number one more, as a build that links otherwise keys what it keeps. Counted caches in memory are primed with the working tree `shop` at its place, and other caches with the profile of `shop` at `v1`, of id `c1`, whose files a history holds under the id `t1`. Each graph kept is kept again, its bytes as they were, in caches that hold nothing else: once under this build's context and once under the moved one. The working tree `shop` is answered with each of the first two caches, and the profile is asked at `v2`, of id `c2`, said to hold its files under `t1` too though its `price.py` closes a cycle, with each of the second two.
///
/// Expected behavior:
/// - the moved number gives another context, of the same extractor;
/// - the working tree asks for no cache of its facts where its graph was kept under this build's context, and for one where it was kept under the moved one, and each answer is the one that a run with no cache gives;
/// - the profile at `v2` holds no cycle where the graph of `t1` was kept under this build's context, and the one cycle that its own files close where it was kept under the moved one.
#[test]
fn a_graph_kept_under_another_linking_number_is_taken_for_no_working_tree_and_no_revision() {
    let extractor = super::importing(&[]).header.extractor;
    let now = build::Context::now(extractor, 0, &[]);
    let moved = build::Context {
        linker: now.linker + 1,
        ..now
    };
    let (this, other) = (now.key(), moved.key());
    let tree = shop();
    let primed = Counted::default();
    let _ = answers(
        &tree,
        &parser(),
        &projects(),
        primed.clone(),
        &Asked::at("shop"),
    );
    let graph = primed.caches.graph(&here(), &this).unwrap();
    let history = MemoryRevisions::new()
        .with("v1", at("c1", "t1", &FILES))
        .with("v2", at("c2", "t1", &cyclic()));
    let asked = |name: &str| Asked::at("shop").at_revision(name);
    let revisions = MemoryCaches::new();
    let _ = engine(history.clone(), revisions.clone()).profile(&asked("v1"));
    let repository = here().repository;
    let fixed = revisions.revision_graph(&repository, "t1", &this).unwrap();

    let [(kept, kept_answer), (passed, passed_answer)] = [&this, &other].map(|key| {
        let caches = Counted::default();
        let _ = caches.caches.keep_graph(&here(), key, &graph);
        let answered = answers(
            &tree,
            &parser(),
            &projects(),
            caches.clone(),
            &Asked::at("shop"),
        );
        (caches.asked(), answered)
    });
    let at_v2 = [&this, &other].map(|key| {
        let caches = MemoryCaches::new();
        let _ = caches.keep_revision_graph(&repository, "t1", key, &fixed);
        let profile = engine(history.clone(), caches).profile(&asked("v2"));
        profile.unwrap().cycles().len()
    });

    assert_ne!(this.context, other.context);
    assert_eq!(other.extractor, this.extractor);
    assert_eq!([kept, passed], [0, 1]);
    let expected = fresh(&tree);
    assert_eq!([&kept_answer, &passed_answer], [&expected; 2]);
    assert_eq!(at_v2, [0, 1]);
}
