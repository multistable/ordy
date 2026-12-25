// SPDX-License-Identifier: MIT OR Apache-2.0
//! An `__init__.py` that no move names, paired with that of the folder that the moves take its own folder to (7.11 of `docs/spec/rules.md`).

use super::{frozen, paired_across};

/// Returns `paths` as the pairs that [`paired_across`] gives.
fn named(paths: &[Option<&str>]) -> Vec<Option<String>> {
    paths.iter().map(|path| path.map(str::to_owned)).collect()
}

/// An `__init__.py` that no move names is paired with that of the folder that the moves take its folder to, at each folder of the part of the paths that they keep, and a move that renames its file takes no folder.
///
/// Scenario: a base of `a/__init__.py`, `a/p/__init__.py`, `a/p/s/__init__.py`, `a/p/s/b.py`, `a/p/x.py`, `m/__init__.py` and `m/f.py`, and a head of `a/__init__.py`, `a/q/__init__.py`, `a/q/s/__init__.py`, `a/q/s/b.py`, `a/q/x.py`, `n/__init__.py` and `n/g.py`, aligned across three moves: `a/p/s/b.py` to `a/q/s/b.py`, `a/p/x.py` to `a/q/x.py`, and `m/f.py` to `n/g.py`. Each file of the base is asked its pair.
///
/// Expected behavior:
/// - `a/p/__init__.py` is paired with `a/q/__init__.py` and `a/p/s/__init__.py` with `a/q/s/__init__.py`, and `a/__init__.py` with itself, by its path;
/// - `m/__init__.py` is paired with none, since its folder's one file moves under another name;
/// - each moved file is paired with the file that it moves to.
#[test]
fn an_init_is_paired_with_that_of_the_folder_that_the_moves_take_its_folder_to() {
    let (old, new) = (
        frozen(
            &[
                "a/__init__.py",
                "a/p/__init__.py",
                "a/p/s/__init__.py",
                "a/p/s/b.py",
                "a/p/x.py",
                "m/__init__.py",
                "m/f.py",
            ],
            &[],
            &[],
        ),
        frozen(
            &[
                "a/__init__.py",
                "a/q/__init__.py",
                "a/q/s/__init__.py",
                "a/q/s/b.py",
                "a/q/x.py",
                "n/__init__.py",
                "n/g.py",
            ],
            &[],
            &[],
        ),
    );
    let moves = [
        ("a/p/s/b.py", "a/q/s/b.py"),
        ("a/p/x.py", "a/q/x.py"),
        ("m/f.py", "n/g.py"),
    ];

    let (heads, _) = paired_across(&old, &new, &moves);

    assert_eq!(
        heads,
        named(&[
            Some("a/__init__.py"),
            Some("a/q/__init__.py"),
            Some("a/q/s/__init__.py"),
            Some("a/q/s/b.py"),
            Some("a/q/x.py"),
            None,
            Some("n/g.py"),
        ])
    );
}

/// A folder that the moves split in two, two that they join in one, a folder whose `__init__.py` the head still holds, and an `__init__.py` that a move names pair no `__init__.py` with that of a folder.
///
/// Scenario: a base of `k/__init__.py`, `k/e.py`, `p/__init__.py`, `p/a.py`, `p/b.py`, `t/__init__.py`, `t/c.py`, `u/__init__.py`, `u/d.py`, `w/__init__.py` and `w/f.py`, and a head of `k/__init__.py`, `l/__init__.py`, `l/e.py`, `p1/__init__.py`, `p1/a.py`, `p2/__init__.py`, `p2/b.py`, `v/__init__.py`, `v/c.py`, `v/d.py`, `y/__init__.py`, `z/__init__.py` and `z/f.py`, aligned across seven moves: `k/e.py` to `l/e.py`, `p/a.py` to `p1/a.py`, `p/b.py` to `p2/b.py`, `t/c.py` to `v/c.py`, `u/d.py` to `v/d.py`, `w/f.py` to `z/f.py`, and `w/__init__.py` to `y/__init__.py`. Each file of the base is asked its pair.
///
/// Expected behavior:
/// - `p/__init__.py`, `t/__init__.py` and `u/__init__.py` are paired with none;
/// - `k/__init__.py` is paired with itself, by its path, and `w/__init__.py` with `y/__init__.py`, by its move;
/// - each other file is paired with the file that it moves to.
#[test]
fn a_folder_split_or_joined_or_kept_pairs_no_init_with_its_folder() {
    let (old, new) = (
        frozen(
            &[
                "k/__init__.py",
                "k/e.py",
                "p/__init__.py",
                "p/a.py",
                "p/b.py",
                "t/__init__.py",
                "t/c.py",
                "u/__init__.py",
                "u/d.py",
                "w/__init__.py",
                "w/f.py",
            ],
            &[],
            &[],
        ),
        frozen(
            &[
                "k/__init__.py",
                "l/__init__.py",
                "l/e.py",
                "p1/__init__.py",
                "p1/a.py",
                "p2/__init__.py",
                "p2/b.py",
                "v/__init__.py",
                "v/c.py",
                "v/d.py",
                "y/__init__.py",
                "z/__init__.py",
                "z/f.py",
            ],
            &[],
            &[],
        ),
    );
    let moves = [
        ("k/e.py", "l/e.py"),
        ("p/a.py", "p1/a.py"),
        ("p/b.py", "p2/b.py"),
        ("t/c.py", "v/c.py"),
        ("u/d.py", "v/d.py"),
        ("w/f.py", "z/f.py"),
        ("w/__init__.py", "y/__init__.py"),
    ];

    let (heads, _) = paired_across(&old, &new, &moves);

    assert_eq!(
        heads,
        named(&[
            Some("k/__init__.py"),
            Some("l/e.py"),
            None,
            Some("p1/a.py"),
            Some("p2/b.py"),
            None,
            Some("v/c.py"),
            None,
            Some("v/d.py"),
            Some("y/__init__.py"),
            Some("z/f.py"),
        ])
    );
}
