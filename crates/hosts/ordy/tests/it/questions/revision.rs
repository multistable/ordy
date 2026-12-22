// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's questions at a revision of a repository's history, asked with `--at`: from its top, from a folder below it and in a repository with no working tree, each of the revision's files and saying its commit by its id, with next actions that carry that id.

use std::path::{Path, PathBuf};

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

/// Returns the top and the home of a repository made in the folder `name`, and whether it was made: it records the shop's five files, where `app.py` imports `shop.cart`; then a second revision, where `app.py` imports `shop` alone; then `app.py` is written to import nothing, and not recorded.
///
/// # Errors
///
/// Where a folder or a file cannot be made, or `git` cannot be started.
fn revised(name: &str) -> std::io::Result<(PathBuf, PathBuf, bool)> {
    let (top, home) = fresh(name)?;
    let first = committed(&top, &home, &SHOP)?;
    placed(&top, "app.py", "import shop\n")?;
    let words = ["commit", "--quiet", "--no-verify", "-am", "two"];
    let second = git(&top, &home, &words)?;
    placed(&top, "app.py", "x = 1\n")?;
    Ok((top, home, first && second))
}

/// The program answers each question at the revision that `--at` names, of the files that the history records for it, from the top and from a folder below it, and says the commit that it read by its id, which each next action carries.
///
/// Scenario: the repository of [`revised`], its last revision importing `shop` alone and its working tree nothing. The program is run as the user whose home the test made: at the top, asked `reach app.py --at HEAD~1`, `reach app.py` and `why app.py --to shop/cart.py --at HEAD~1`; and in the folder `shop`, `dependents cart.py --at HEAD~1`.
///
/// Expected behavior:
/// - the repository and its second revision are made;
/// - at `HEAD~1`, the reach of `app.py` holds `app.py`, `shop/__init__.py` and `shop/cart.py`, and the package `httpx`, each certain, and its `revision` is that commit by its id, exiting `0`;
/// - as the files stand, the reach holds `app.py` alone, and its `revision` is `working`;
/// - at `HEAD~1`, the witness from `app.py` ends at `shop/cart.py` in one hop, and its next actions are `dependents //shop/cart.py --at <id>`, the commit's id and not `HEAD~1`, then the description of `why`;
/// - from `shop` at `HEAD~1`, `cart.py` is read as `//shop/cart.py`, and what can load it is `app.py`, `shop/cart.py` and `tests/test_app.py`, each certain.
#[test]
fn the_program_answers_each_question_at_a_revision_and_says_its_commit() {
    let (top, home, made) = revised("questions-at").unwrap();
    let first = commit(&top, &home, "HEAD~1").unwrap();

    let (then, exited) = asked(&["reach", "app.py", "--at", "HEAD~1"], &top, &home).unwrap();
    let (now, _) = asked(&["reach", "app.py"], &top, &home).unwrap();
    let to = ["why", "app.py", "--to", "shop/cart.py", "--at", "HEAD~1"];
    let (why, _) = asked(&to, &top, &home).unwrap();
    let from = ["dependents", "cart.py", "--at", "HEAD~1"];
    let (below, _) = asked(&from, &top.join("shop"), &home).unwrap();

    assert!(made);
    let (then, now) = (then.unwrap(), now.unwrap());
    let (why, below) = (why.unwrap(), below.unwrap());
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
}

/// A repository with no working tree is answered at a revision, its paths read from the top, and refused without one.
///
/// Scenario: a clone with no working tree, in a folder of its own, of the repository of [`revised`]. The program is run in it as the user whose home the test made, asked `reach app.py --at HEAD` and `reach app.py`.
///
/// Expected behavior:
/// - the repository and the clone are made;
/// - at `HEAD`, the reach of `app.py` holds `app.py` and `shop/__init__.py`, and its `revision` is the commit of the repository's `HEAD` by its id;
/// - with no `--at`, the question is refused `bare_repository`, exiting `6`.
#[test]
fn a_repository_with_no_working_tree_is_answered_at_a_revision_alone() {
    let (top, home, made) = revised("questions-at-cloned").unwrap();
    let (beside, _) = fresh("questions-at-bare").unwrap();
    let origin = top.display().to_string();
    let words = ["clone", "--quiet", "--bare", &origin, "shop.git"];
    let cloned = git(&beside, &home, &words).unwrap();
    let (bare, last) = (
        beside.join("shop.git"),
        commit(&top, &home, "HEAD").unwrap(),
    );

    let (at, _) = asked(&["reach", "app.py", "--at", "HEAD"], &bare, &home).unwrap();
    let (now, refused) = asked(&["reach", "app.py"], &bare, &home).unwrap();

    assert_eq!((made, cloned), (true, true));
    let (at, now) = (at.unwrap(), now.unwrap());
    assert_eq!(
        listed(&at, "files", "path"),
        ["app.py certain", "shop/__init__.py certain"]
    );
    assert_eq!(field(&at, "revision"), Some(fixed(&last)));
    assert_eq!(
        (reason(&now).as_deref(), refused),
        (Some("bare_repository"), Some(6))
    );
}

/// Returns a `revision` that says the commit `id`, as a line writes it.
fn fixed(id: &str) -> String {
    format!(r#"{{"fixed":{{"id":"{id}"}}}}"#)
}
