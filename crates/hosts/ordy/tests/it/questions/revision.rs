// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's questions at a revision of a repository's history, asked with `--at`: from its top, from a folder below it and in a repository with no working tree, each of the revision's files and saying its commit by its id, with next actions that carry that id.

use std::path::Path;

use super::{SHOP, asked, field, listed, reason};
use crate::lines::{committed, git};
use crate::profile::{fresh, placed, ran};

/// Returns the id of the commit that `name` names in the repository at `folder`, as `git` gives it, as the user whose home is `home`.
///
/// # Errors
///
/// Where `git` cannot be started.
fn commit(folder: &Path, home: &Path, name: &str) -> std::io::Result<String> {
    let said = ran("git", &["rev-parse", name], folder, &[("HOME", home)])?;
    Ok(String::from_utf8_lossy(&said.stdout).trim().to_owned())
}

/// Returns the commands of the next actions that `output` carries.
fn next(output: &formats::Output) -> Vec<String> {
    let actions = output.next_actions().iter();
    actions.map(|action| action.command.clone()).collect()
}

/// The program answers each question at the revision that `--at` names, of the files that the history records for it, from the top, from a folder below it, and in a repository with no working tree, and says the commit that it read by its id, which each next action carries.
///
/// Scenario: in a folder of its own, a repository records the shop's five files, where `app.py` imports `shop.cart`; then a second revision, where `app.py` imports `shop` alone; then `app.py` is written to import nothing, and not recorded. A clone of it with no working tree stands in a folder of its own. The program is run as the user whose home the test made: at the top, asked `reach app.py --at HEAD~1`, `reach app.py` and `why app.py --to shop/cart.py --at HEAD~1`; in the folder `shop`, `dependents cart.py --at HEAD~1`; and in the clone, `reach app.py --at HEAD` and `reach app.py`.
///
/// Expected behavior:
/// - the repository, its second revision and the clone are made;
/// - at `HEAD~1`, the reach of `app.py` holds `app.py`, `shop/__init__.py` and `shop/cart.py`, and the package `httpx`, each certain, and its `revision` is that commit by its id, exiting `0`;
/// - as the files stand, the reach holds `app.py` alone, and its `revision` is `working`;
/// - at `HEAD~1`, the witness from `app.py` ends at `shop/cart.py` in one hop, and its next actions are `dependents //shop/cart.py --at <id>`, the commit's id and not `HEAD~1`, then the description of `why`;
/// - from `shop` at `HEAD~1`, `cart.py` is read as `//shop/cart.py`, and what can load it is `app.py`, `shop/cart.py` and `tests/test_app.py`, each certain;
/// - in the clone at `HEAD`, the reach of `app.py` holds `app.py` and `shop/__init__.py`, and its `revision` is that commit by its id, its paths read from the top;
/// - in the clone, with no `--at`, the question is refused `bare_repository`, exiting `6`.
#[test]
fn the_program_answers_each_question_at_a_revision_and_says_its_commit() {
    let (top, home) = fresh("questions-at").unwrap();
    let (beside, _) = fresh("questions-at-bare").unwrap();
    let made = committed(&top, &home, &SHOP).unwrap();
    placed(&top, "app.py", "import shop\n").unwrap();
    let second = git(
        &top,
        &home,
        &["commit", "--quiet", "--no-verify", "-am", "two"],
    )
    .unwrap();
    placed(&top, "app.py", "x = 1\n").unwrap();
    let origin = top.display().to_string();
    let cloned = git(
        &beside,
        &home,
        &["clone", "--quiet", "--bare", &origin, "shop.git"],
    )
    .unwrap();
    let bare = beside.join("shop.git");
    let (first, last) = (
        commit(&top, &home, "HEAD~1").unwrap(),
        commit(&top, &home, "HEAD").unwrap(),
    );

    let (then, exited) = asked(&["reach", "app.py", "--at", "HEAD~1"], &top, &home).unwrap();
    let (now, _) = asked(&["reach", "app.py"], &top, &home).unwrap();
    let (why, _) = asked(
        &["why", "app.py", "--to", "shop/cart.py", "--at", "HEAD~1"],
        &top,
        &home,
    )
    .unwrap();
    let (below, _) = asked(
        &["dependents", "cart.py", "--at", "HEAD~1"],
        &top.join("shop"),
        &home,
    )
    .unwrap();
    let (cloned_at, _) = asked(&["reach", "app.py", "--at", "HEAD"], &bare, &home).unwrap();
    let (cloned_now, refused) = asked(&["reach", "app.py"], &bare, &home).unwrap();

    assert_eq!((made, second, cloned), (true, true, true));
    let (then, now, why) = (then.unwrap(), now.unwrap(), why.unwrap());
    let (below, cloned_at, cloned_now) = (below.unwrap(), cloned_at.unwrap(), cloned_now.unwrap());
    let fixed = |id: &str| format!(r#"{{"fixed":{{"id":"{id}"}}}}"#);
    assert_eq!(exited, Some(0));
    assert_eq!(
        listed(&then, "files", "path"),
        [
            "app.py certain",
            "shop/__init__.py certain",
            "shop/cart.py certain"
        ]
    );
    assert_eq!(listed(&then, "packages", "name"), ["httpx certain"]);
    assert_eq!(field(&then, "revision"), Some(fixed(&first)));
    assert_eq!(listed(&now, "files", "path"), ["app.py certain"]);
    assert_eq!(
        field(&now, "revision").as_deref(),
        Some(r#"{"working":{}}"#)
    );
    assert_eq!(
        field(&why, "witness")
            .map(|witness| witness.contains(r#""end":"shop/cart.py","hops":[{"file":"app.py""#)),
        Some(true)
    );
    assert_eq!(
        next(&why),
        [
            format!("ordy dependents //shop/cart.py --at {first}"),
            "ordy describe why".to_owned(),
        ]
    );
    assert_eq!(
        field(&below, "selector").as_deref(),
        Some(r#""dependents(//shop/cart.py)""#)
    );
    assert_eq!(
        listed(&below, "files", "path"),
        [
            "app.py certain",
            "shop/cart.py certain",
            "tests/test_app.py certain"
        ]
    );
    assert_eq!(
        listed(&cloned_at, "files", "path"),
        ["app.py certain", "shop/__init__.py certain"]
    );
    assert_eq!(field(&cloned_at, "revision"), Some(fixed(&last)));
    assert_eq!(
        (reason(&cloned_now).as_deref(), refused),
        (Some("bare_repository"), Some(6))
    );
}
