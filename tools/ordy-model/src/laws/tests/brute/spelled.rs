// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a path and a glob stand for, read a second time by brute force: the places of a glob that a text can stand at, one character after another (1.2 and 1.8 to 1.13 of the selector page).

use std::collections::BTreeSet;

/// Returns whether `path` stands for the file at `file`, or for a folder
/// above it: for the file's path cut at any of its `/`, or cut to nothing.
pub(crate) fn stands(path: &str, file: &str) -> bool {
    globbed(path, file)
        || path.is_empty()
        || globbed(path, "")
        || file
            .match_indices('/')
            .any(|(cut, _)| globbed(path, file.split_at(cut).0))
}

/// Returns whether `glob` stands for the whole of `text`.
pub(crate) fn globbed(glob: &str, text: &str) -> bool {
    let glob: Vec<char> = format!("{glob}/").chars().collect();
    let whole = if text.is_empty() {
        String::new()
    } else {
        format!("{text}/")
    };
    let mut places = opened(&glob, 0);
    for here in whole.chars() {
        places = places
            .into_iter()
            .flat_map(|at| after(&glob, at, here))
            .collect();
    }
    places.contains(&glob.len())
}

/// Returns whether a part of `glob` that is `**` starts at `at`.
fn any_parts(glob: &[char], at: usize) -> bool {
    (at == 0 || glob[at - 1] == '/') && glob[at..].starts_with(&['*', '*', '/'])
}

/// Returns `at`, and each place of `glob` that it stands at as well, having
/// read nothing more: past a `*`, which may stand for nothing, and past a
/// part `**`, which may stand for no part.
fn opened(glob: &[char], at: usize) -> BTreeSet<usize> {
    let mut places = BTreeSet::from([at]);
    if any_parts(glob, at) {
        places.extend(opened(glob, at + 3));
    } else if glob.get(at) == Some(&'*') && !inside_any(glob, at) {
        places.extend(opened(glob, at + 1));
    }
    places
}

/// Returns whether `at` is inside a part `**`, past its first character.
fn inside_any(glob: &[char], at: usize) -> bool {
    (1..=2).any(|back| at >= back && any_parts(glob, at - back))
}

/// Returns the places of `glob` after reading `here` at `at`.
fn after(glob: &[char], at: usize, here: char) -> BTreeSet<usize> {
    if any_parts(glob, at) || inside_any(glob, at) {
        let first = (0..=2)
            .find(|back| at >= *back && any_parts(glob, at - back))
            .map_or(at, |back| at - back);
        return if here == '/' {
            opened(glob, first)
        } else {
            BTreeSet::from([first + 1])
        };
    }
    match glob.get(at) {
        Some('*') if here != '/' => opened(glob, at),
        Some('*') | None => BTreeSet::new(),
        Some(there) if *there == here => opened(glob, at + 1),
        Some(_) => BTreeSet::new(),
    }
}
