// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a path, a glob and a dotted name stand for (1.2, 1.8 to 1.14 of `docs/spec/selector.md`).

/// Returns whether `path`, a glob or not, names the file at `file`: whether
/// it stands for the file's own path or for that of a folder above it, the
/// codebase's top among them (1.2, 1.8, 1.11).
#[must_use]
pub fn names(path: &str, file: &str) -> bool {
    let (path, file) = (parts(path), parts(file));
    (0..=file.len()).any(|above| {
        file.get(..above)
            .is_some_and(|folder| stands_for(&path, folder))
    })
}

/// Returns whether `glob`, a name or a glob over names, stands for the whole
/// of `name` (1.3, 1.13).
#[must_use]
pub fn is_named(glob: &str, name: &str) -> bool {
    stands_for(&parts(glob), &parts(name))
}

/// Returns whether the external package `package` is the one of the dotted
/// name `name`, or stands under it, by whole parts (1.14).
#[must_use]
pub fn holds_package(name: &str, package: &str) -> bool {
    let (name, package): (Vec<&str>, Vec<&str>) =
        (name.split('.').collect(), package.split('.').collect());
    package.starts_with(&name)
}

/// Returns the parts of `path`, and none for the codebase's top.
fn parts(path: &str) -> Vec<&str> {
    if path.is_empty() {
        Vec::new()
    } else {
        path.split('/').collect()
    }
}

/// Returns whether `glob`, part by part, stands for `path`: a part `**` for
/// any number of whole parts, and any other for one (1.9, 1.10).
fn stands_for(glob: &[&str], path: &[&str]) -> bool {
    match (glob, path) {
        ([], []) => true,
        (["**", rest @ ..], _) => {
            stands_for(rest, path)
                || path
                    .split_first()
                    .is_some_and(|(_, under)| stands_for(glob, under))
        }
        ([first, rest @ ..], [part, under @ ..]) => {
            let (first, part): (Vec<char>, Vec<char>) =
                (first.chars().collect(), part.chars().collect());
            run(&first, &part) && stands_for(rest, under)
        }
        ([], [_, ..]) | ([_, ..], []) => false,
    }
}

/// Returns whether `glob`, the characters of one part, stands for `part`:
/// each `*` for any run of characters, and any other character for itself
/// (1.9, 1.12).
fn run(glob: &[char], part: &[char]) -> bool {
    match (glob, part) {
        ([], []) => true,
        (['*', rest @ ..], _) => {
            run(rest, part) || part.split_first().is_some_and(|(_, more)| run(glob, more))
        }
        ([first, rest @ ..], [here, more @ ..]) => first == here && run(rest, more),
        ([], [_, ..]) | ([_, ..], []) => false,
    }
}
