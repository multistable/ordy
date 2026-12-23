// SPDX-License-Identifier: MIT OR Apache-2.0
//! How many tests each of some files pulls, where it may load any file: the tests that reach it, which every change but an empty one owes for it (2.7 of `docs/spec/impact.md`).

use graph::{Certainty, Graph, Head, Set};

use crate::change::tests;
use crate::walk::followed;

/// Returns, for each of `files`, in their order, how many tests of `head`
/// reach it, a test that is one of them among them: by the edges that the
/// walk follows, of every mechanism and every hop word, certain or
/// possible. Where a file may load any file, these are the tests that every
/// change that leaves it alone owes for it (2.7 of `docs/spec/impact.md`).
/// A test that reaches two of the files is counted for each; a path that
/// names no file of `head` pulls none.
///
/// # Examples
///
/// ```
/// use graph::{Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};
/// use ordy_impact::pulled;
///
/// let mut builder = Builder::default();
/// builder.file("plugins.py", Kind::Source);
/// builder.file("test_plugins.py", Kind::Test);
/// builder.file("test_alone.py", Kind::Test);
/// builder.edge(
///     "test_plugins.py",
///     "plugins.py",
///     Certainty::Possible,
///     Loads::Later,
///     "import statement",
///     None,
/// );
/// let kept = Snapshot::open(builder.freeze()?.into_bytes())?;
/// let head: Graph<'_, Head> = Graph::of(&kept);
///
/// assert_eq!(pulled(&head, &["plugins.py", "test_alone.py"]), [1, 1]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn pulled(head: &Graph<'_, Head>, files: &[&str]) -> Vec<u64> {
    let columns: Vec<Set<Head>> = files
        .iter()
        .map(|path| Set::of_files(head.file(path), []))
        .collect();
    let closure = head
        .view(Certainty::Possible, &followed())
        .closure(&columns);
    let mut pulled = vec![0_u64; files.len()];
    for (test, _) in tests(head) {
        for column in closure.reached(test) {
            if let Some(count) = pulled.get_mut(column) {
                *count += 1;
            }
        }
    }
    pulled
}
