// SPDX-License-Identifier: MIT OR Apache-2.0
//! The file that `--out` names, read as a path from the repository's top, as `--config` reads one: one that climbs above the top, or one from the root of the file system outside the repository, names no file of it (7.1 of `docs/spec/migrate.md`).

use std::path::{Component, Path, PathBuf};

/// Returns `path` with each `.` dropped and each `..` taking away the part
/// before it, its root kept; none where a `..` would climb above its first
/// part.
fn lexical(path: &Path) -> Option<PathBuf> {
    let mut parts: Vec<Component<'_>> = Vec::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !matches!(parts.last(), Some(Component::Normal(_))) {
                    return None;
                }
                parts.pop();
            }
            Component::Normal(_) | Component::RootDir | Component::Prefix(_) => parts.push(part),
        }
    }
    Some(parts.iter().collect())
}

/// Returns the forms of the absolute path `path`: as it is written, and
/// with the longest of its folders that stands read through its links, as
/// the system resolves it.
fn forms(path: &Path) -> Vec<PathBuf> {
    let mut forms = vec![path.to_path_buf()];
    let mut above = path;
    let mut below: Vec<&std::ffi::OsStr> = Vec::new();
    while let Some(parent) = above.parent() {
        if let Ok(resolved) = above.canonicalize() {
            forms.push(
                below
                    .iter()
                    .rev()
                    .fold(resolved, |path, part| path.join(part)),
            );
            break;
        }
        if let Some(name) = above.file_name() {
            below.push(name);
        }
        above = parent;
    }
    forms
}

/// Returns the path from the top of the repository at `folder` that `out`
/// names, as the engine is asked it: a relative one as it is, and one from
/// the root of the file system with the top taken away. None where `out`
/// names a file outside the repository: a path that climbs above the top,
/// or one from the root of the file system that the top does not hold.
pub(super) fn from_top(folder: &str, out: &str) -> Option<String> {
    let named = Path::new(out);
    if !named.is_absolute() {
        return lexical(named).map(|_| out.to_owned());
    }
    let out = lexical(named)?;
    let top = std::path::absolute(folder)
        .ok()
        .and_then(|top| lexical(&top))?;
    let tops = forms(&top);
    forms(&out).iter().find_map(|out| {
        tops.iter().find_map(|top| {
            let rest = out.strip_prefix(top).ok()?;
            let parts: Vec<&str> = rest.iter().filter_map(std::ffi::OsStr::to_str).collect();
            Some(parts.join("/"))
        })
    })
}
