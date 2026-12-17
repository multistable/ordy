// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's kind, source or test, read from its path (1.21 and 1.22 of `docs/spec/graph.md`).

use crate::graph::Kind;

/// The name of the file that pytest reads for the tests of its folder.
const CONFTEST: &str = "conftest.py";

/// The name of a folder whose files are kept with the tests.
const TESTS: &str = "tests";

/// Returns the kind of the file at `path`, a path from the codebase's top
/// (1.21): a test file where its name is `conftest.py`, where its name
/// begins with `test_` or ends with `_test.py`, or where a folder on its
/// path is named `tests`; and a source file otherwise. The path is read as
/// it is written, and nothing else is read (1.22).
#[must_use]
pub fn kind(path: &str) -> Kind {
    let mut folders: Vec<&str> = path.split('/').collect();
    let name = folders.pop().unwrap_or_default();
    let named = name == CONFTEST || name.starts_with("test_") || name.ends_with("_test.py");
    if named || folders.contains(&TESTS) {
        Kind::Test
    } else {
        Kind::Source
    }
}
