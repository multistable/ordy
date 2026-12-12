// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one test that `--test` asks about: its words read, and its chain (section 4 of `docs/spec/impact.md`).

use graph::{Graph, Head, Selector};
use impact::{Change, Selection};

use super::answer::{Sought, Unimpacted};
use super::joined::link;
use crate::question::nearest;

/// Why a selector that names more than one path, or a package, is no test.
const NOT_ONE: &str =
    "it names no one path: give the path of a test module, such as `tests/test_rates.py`";

/// Returns the selector that `text` writes, which names one path from the
/// top.
///
/// # Errors
///
/// [`Unimpacted::NoPath`], where it writes none, or one that is not one
/// path.
pub(crate) fn path(text: &str) -> Result<Selector, Unimpacted> {
    let read = Selector::read(text, "").map_err(|refusal| Unimpacted::NoPath {
        at: refusal.at,
        why: refusal.reason.to_string(),
    })?;
    if read.path().is_none() {
        return Err(Unimpacted::NoPath {
            at: 0,
            why: NOT_ONE.to_owned(),
        });
    }
    Ok(read)
}

/// Returns the test module of `head` at the path that `asked` names, with
/// its chain where `selection` owes it by one against a base of `changes`.
///
/// # Errors
///
/// [`Unimpacted::NoTest`], where no test module stands there.
pub(crate) fn sought(
    asked: &Selector,
    head: &Graph<'_, Head>,
    changes: &[Change<'_, '_, '_>],
    selection: &Selection,
) -> Result<Sought, Unimpacted> {
    let path = asked.path().unwrap_or_default();
    if !graph::test_module(path) || head.file(path).is_none() {
        let suite = head.files().filter_map(|file| head.path(file));
        let suite = suite.filter(|path| graph::test_module(path));
        return Err(Unimpacted::NoTest {
            selector: asked.to_string(),
            nearest: nearest(suite, path),
        });
    }
    let owed = selection.tests.iter().find(|test| test.path == path);
    let chain = owed
        .and_then(|test| changes.get(test.against))
        .and_then(|change| {
            let chain = change.chain(path)?;
            let hops = chain.steps.iter().map(|step| link(head, change, step));
            Some(hops.collect())
        });
    Ok(Sought {
        path: path.to_owned(),
        chain,
    })
}
