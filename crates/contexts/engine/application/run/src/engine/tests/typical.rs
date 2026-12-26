// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a profile says of a typical change, read back from the head of the history at the folder, or from the revision that `--at` names, up to the bound: the quartiles of the changes found, or why they are not known; and the profile otherwise the same bytes, whatever it says of them.

use std::ops::RangeInclusive;

use ports::{MemoryCaches, MemoryFolders, MemoryRevisions, MemoryTree, Revision, TreePath};

use super::kept_graph::{FILES, parser, projects};
use crate::build::Threads;
use crate::engine::{Asked, Building, Outside};

/// The test, which imports `shop.cart`, which imports `shop.price`.
const TEST: (&str, &str) = ("src/tests/test_cart.py", "import shop.cart\n");

/// Returns the tree of `revision` that holds `files`, its `price.py` written as `price`.
fn tree(revision: Revision, files: &[(&str, &str)], price: &str) -> MemoryTree {
    files
        .iter()
        .fold(MemoryTree::new(revision), |tree, (path, bytes)| {
            let bytes = if *path == "src/shop/price.py" {
                price
            } else {
                bytes
            };
            tree.with_file(TreePath::new(*path).unwrap(), bytes)
                .unwrap()
        })
}

/// Returns the history of `files` at the commits of `commits`, each the first parent of the next and each changing `price.py` but those up to `still`, which hold it as the commit `still` does, `HEAD` naming the last: whole from the first commit, and cut before any other, whose parent it does not hold.
fn history(
    files: &[(&str, &str)],
    commits: RangeInclusive<usize>,
    still: usize,
) -> MemoryRevisions {
    let head = format!("c{}", commits.end());
    commits
        .fold(MemoryRevisions::new(), |history, at| {
            let (id, parent) = (format!("c{at}"), format!("c{}", at - 1));
            let parents = if at == 1 {
                Vec::new()
            } else {
                vec![parent.as_str()]
            };
            let price = format!("# {}\n", at.max(still));
            let tree = tree(Revision::Fixed(id.clone()), files, &price);
            history.with_parents(&id, tree, &parents)
        })
        .named("HEAD", &head)
}

/// Returns the published profile of `shop`, whose working tree holds `files` and whose history is `history`, asked as `asked`: all of it but `impact`, then `impact`.
fn profiled(files: &[(&str, &str)], history: MemoryRevisions, asked: &Asked) -> (String, String) {
    let trees = MemoryFolders::new()
        .with("shop", tree(Revision::Working, files, "import os\n"))
        .with_history("shop", history);
    let engine = Building::new(Outside {
        trees,
        parser: parser(),
        projects: projects(),
        caches: MemoryCaches::new(),
        threads: Threads::ONE,
    });
    let mut value = crate::spell::profile(&engine, asked, "1.2.3")
        .unwrap()
        .value();
    let impact = value.as_object_mut().unwrap().remove("impact").unwrap();
    (value.to_string(), impact.to_string())
}

/// A profile says how many tests a typical change can affect from the history behind what it reads, or why it cannot, and is otherwise the same bytes for each reason.
///
/// Scenario: `shop`, whose working tree holds a test of `shop.cart`, which imports `shop.price`, is profiled over three histories of commits that each change `price.py`: twelve from a root; the last four of them, cut before the first; and three from a root. Its files without the test are profiled over the twelve and the four. The twelve are profiled at `c11`, the eleventh. And `shop` is profiled over 1,001 commits from a root, of which the last three alone change `price.py` after it, so that the walk stops at the bound before the root.
///
/// Expected behavior:
/// - the twelve say `1`, `1` and `1` of 12 changes and 1 test, and the same as soon as they load, since the test imports at import; the four, `cut` after 3, since the first of them has no parent held, with no `at_import`; and the three, `few`;
/// - without the test, each says `no_tests`, of 12 and of 3 changes;
/// - at `c11`, the eleven changes from there back are read;
/// - the 1,001 say `few`, of 3: the history holds more, and a walk stopped at the bound is not cut;
/// - each profile of one working tree, `impact` taken out, is the same bytes whatever its history says.
#[test]
fn a_profile_says_a_typical_change_from_its_history_and_is_otherwise_the_same_bytes() {
    let tested: Vec<(&str, &str)> = FILES.iter().copied().chain([TEST]).collect();
    let head = Asked::at("shop");

    let (answered, twelve) = profiled(&tested, history(&tested, 1..=12, 0), &head);
    let (cut, four) = profiled(&tested, history(&tested, 9..=12, 0), &head);
    let (few, three) = profiled(&tested, history(&tested, 1..=3, 0), &head);
    let (bare, untested) = profiled(&FILES, history(&FILES, 1..=12, 0), &head);
    let (bare_cut, untested_cut) = profiled(&FILES, history(&FILES, 9..=12, 0), &head);
    let bound = profiled(&tested, history(&tested, 1..=1_001, 998), &head).1;
    let at = profiled(
        &tested,
        history(&tested, 1..=12, 0),
        &head.at_revision("c11"),
    )
    .1;

    let quartiles = r#""lower_quartile":1,"median":1,"upper_quartile":1,"at_import":{"lower_quartile":1,"median":1,"upper_quartile":1}}"#;
    assert_eq!(twelve, format!(r#"{{"changes":12,"tests":1,{quartiles}"#));
    assert_eq!(four, r#"{"changes":3,"tests":1,"why":"cut"}"#);
    assert_eq!(three, r#"{"changes":3,"tests":1,"why":"few"}"#);
    assert_eq!(untested, r#"{"changes":12,"tests":0,"why":"no_tests"}"#);
    assert_eq!(untested_cut, r#"{"changes":3,"tests":0,"why":"no_tests"}"#);
    assert_eq!(at, format!(r#"{{"changes":11,"tests":1,{quartiles}"#));
    assert_eq!(bound, three);
    assert_eq!((&cut, &few), (&answered, &answered));
    assert_eq!(bare_cut, bare);
}
