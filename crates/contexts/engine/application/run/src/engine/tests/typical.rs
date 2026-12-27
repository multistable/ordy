// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a profile says of a typical change, read back from the head of the history at the folder, or from the revision that `--at` names, up to the bound: the quartiles of the changes found, or why they are not known; and the profile otherwise the same bytes, whatever it says of them; and, where a cut is asked, what it says of the same changes without what the cut takes.

use std::ops::RangeInclusive;

use ports::{MemoryCaches, MemoryFolders, MemoryRevisions, MemoryTree, Revision, TreePath};

use super::kept_graph::{FILES, parser, projects};
use crate::build::Threads;
use crate::engine::{Asked, Building, Outside};
use crate::spell::Refused;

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

/// Returns the published profile of `shop`, whose working tree holds `files` and whose history is `history`, asked as `asked`, or its refusal.
fn spelled(
    files: &[(&str, &str)],
    history: MemoryRevisions,
    asked: &Asked,
) -> Result<serde_json::Value, Box<Refused>> {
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
    crate::spell::profile(&engine, asked, "1.2.3").map(|profile| profile.value())
}

/// Returns the published profile of `shop`, whose working tree holds `files` and whose history is `history`, asked as `asked`: all of it but `impact`, then `impact`.
fn profiled(files: &[(&str, &str)], history: MemoryRevisions, asked: &Asked) -> (String, String) {
    let mut value = spelled(files, history, asked).unwrap();
    let impact = value.as_object_mut().unwrap().remove("impact").unwrap();
    (value.to_string(), impact.to_string())
}

/// A profile says how many tests a typical change can affect from the history behind what it reads, or why it cannot, and is otherwise the same bytes for each reason.
///
/// Scenario: `shop`, whose working tree holds a test of `shop.cart`, which imports `shop.price`, is profiled over three histories of commits that each change `price.py`: twelve from a root; the last four of them, cut before the first; and three from a root. Its files without the test are profiled over the twelve and the four. The twelve are profiled at `c11`, the eleventh. And `shop` is profiled over 1,001 commits from a root, of which the last three alone change `price.py` after it, so that the walk stops at the bound before the root.
///
/// Expected behavior:
/// - the twelve say `1`, `1` and `1` of 12 changes and 1 test, adding up to `12`, and the same as soon as they load, since the test imports at import; the four, `cut` after 3, since the first of them has no parent held, with no `at_import`; and the three, `few`;
/// - without the test, each says `no_tests`, of 12 and of 3 changes;
/// - at `c11`, the eleven changes from there back are read, adding up to `11`;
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

    let quartiles = |sum: u64| {
        let ones = r#""lower_quartile":1,"median":1,"upper_quartile":1"#;
        format!(r#"{ones},"sum":{sum},"at_import":{{{ones},"sum":{sum}}}}}"#)
    };
    assert_eq!(
        twelve,
        format!(r#"{{"changes":12,"tests":1,{}"#, quartiles(12))
    );
    assert_eq!(four, r#"{"changes":3,"tests":1,"why":"cut"}"#);
    assert_eq!(three, r#"{"changes":3,"tests":1,"why":"few"}"#);
    assert_eq!(untested, r#"{"changes":12,"tests":0,"why":"no_tests"}"#);
    assert_eq!(untested_cut, r#"{"changes":3,"tests":0,"why":"no_tests"}"#);
    assert_eq!(at, format!(r#"{{"changes":11,"tests":1,{}"#, quartiles(11)));
    assert_eq!(bound, three);
    assert_eq!((&cut, &few), (&answered, &answered));
    assert_eq!(bare_cut, bare);
}

/// A profile asked with a cut says, beside the typical change, how many imports the cut takes and the typical change of the same history without them, and is otherwise the same bytes; a set of the cut that writes no selector, or names nothing, is refused under its option.
///
/// Scenario: `shop`, whose test imports `shop.cart`, which imports `shop.price`, over twelve commits that each change `price.py`, is profiled with `--cut src/shop/cart.py --to src/shop/price.py`, and without a cut; with `--cut src/shop --to src/shop`, whose sets both hold `cart.py` and `price.py`; then with `src/shop/crat.py` in place of the first set, `src/shop/prise.py` in place of the second, and `reach(` in place of the first; and with `src/shop/crat.py` at `c11`.
///
/// Expected behavior:
/// - `assumed` names the two sets as they were given, `1` import, and a typical change of the same 12 changes and 1 test that affects none, adding up to `1`, the first commit's, which adds the test, both as the test loads and as soon as it loads;
/// - the profile with the cut, `assumed` taken out, is the same bytes as the one without;
/// - with `src/shop` as both sets, `assumed` says `0` imports, the import between the two files staying, and the same typical change as the profile without a cut;
/// - `src/shop/crat.py` is `names_nothing` of `--cut`, offering `//src/shop/cart.py`; `src/shop/prise.py` of `--to`, offering `//src/shop/price.py`; and `reach(` is `invalid_selector` of `--cut`, with no offer;
/// - at `c11`, `src/shop/crat.py` is refused as posed at the commit `c11`.
#[test]
fn a_profile_with_a_cut_says_the_typical_change_without_what_it_takes() {
    let tested: Vec<(&str, &str)> = FILES.iter().copied().chain([TEST]).collect();
    let asked = |from: &str, to: &str| {
        let history = history(&tested, 1..=12, 0);
        spelled(&tested, history, &Asked::at("shop").with_cut(from, to))
    };
    let part = |refused: Box<Refused>| {
        let option = refused.refusal.details().get("option").cloned();
        let reason = refused.refusal.reason().to_owned();
        (reason, option, refused.nearest.first().cloned())
    };

    let mut cut = asked("src/shop/cart.py", "src/shop/price.py").unwrap();
    let plain = spelled(&tested, history(&tested, 1..=12, 0), &Asked::at("shop")).unwrap();
    let overlapping = asked("src/shop", "src/shop").unwrap();
    let nothing_from = part(asked("src/shop/crat.py", "src/shop/price.py").unwrap_err());
    let nothing_to = part(asked("src/shop/cart.py", "src/shop/prise.py").unwrap_err());
    let unread = part(asked("reach(", "src/shop/price.py").unwrap_err());
    let at_c11 = Asked::at("shop").at_revision("c11");
    let at_c11 = at_c11.with_cut("src/shop/crat.py", "src/shop/price.py");
    let posed_at = spelled(&tested, history(&tested, 1..=12, 0), &at_c11).unwrap_err();

    let assumed = cut.as_object_mut().unwrap().remove("assumed").unwrap();
    let none = r#""lower_quartile":0,"median":0,"upper_quartile":0,"sum":1"#;
    let impact = format!(r#"{{"changes":12,"tests":1,{none},"at_import":{{{none}}}}}"#);
    assert_eq!(
        assumed.to_string(),
        format!(
            r#"{{"from":"src/shop/cart.py","to":"src/shop/price.py","imports":1,"impact":{impact}}}"#
        )
    );
    assert_eq!(cut, plain);
    let kept = |part: &str| {
        overlapping
            .get("assumed")
            .and_then(|assumed| assumed.get(part))
            .cloned()
    };
    assert_eq!(kept("imports"), Some(serde_json::Value::from(0)));
    assert_eq!(kept("impact"), plain.get("impact").cloned());
    let named = |option: &str, nearest: &str| {
        let option = Some(serde_json::Value::from(option));
        ("names_nothing".to_owned(), option, Some(nearest.to_owned()))
    };
    assert_eq!(nothing_from, named("--cut", "//src/shop/cart.py"));
    assert_eq!(nothing_to, named("--to", "//src/shop/price.py"));
    let option = Some(serde_json::Value::from("--cut"));
    assert_eq!(unread, ("invalid_selector".to_owned(), option, None));
    let posed_at = posed_at.posed.and_then(|posed| posed.given.at);
    assert_eq!(posed_at.as_deref(), Some("c11"));
}
