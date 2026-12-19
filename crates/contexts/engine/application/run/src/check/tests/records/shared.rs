// SPDX-License-Identifier: MIT OR Apache-2.0
//! A declared forbid whose subject and second set share a file: each member that holds a file of the second set breaches by that file alone, and its finding stands at that file, new or owed, in a record that the program's own reader takes (1.5 of `docs/spec/rules.md`, 4.2 of `docs/spec/record.md`).

use formats::Record;

use super::super::declared::{asked, declaring, rule, text};
use super::super::{FOLDER, NAMED, judged};
use crate::check::{Finding, Named};
use crate::engine::Asked;

/// The base: the package `a` and its package `b`, whose one module `x.py`
/// imports nothing.
const BASE: [(&str, &str); 3] = [
    ("a/__init__.py", ""),
    ("a/b/__init__.py", ""),
    ("a/b/x.py", "x = 1\n"),
];

/// A finding as these tests read it: its fingerprint's two names, its
/// span, how many hops its chain holds and its cause.
type Said<'f> = (
    [&'f str; 2],
    (&'f str, Option<u32>),
    usize,
    Option<&'f [usize]>,
);

/// Returns each finding of `findings` as [`Said`] reads it.
fn said(findings: &[Finding]) -> Vec<Said<'_>> {
    findings
        .iter()
        .map(|finding| {
            let [member, reached] = &finding.fingerprint;
            (
                [member.as_str(), reached.as_str()],
                (finding.span.0.as_str(), finding.span.1),
                finding.chain.len(),
                finding.cause.as_deref(),
            )
        })
        .collect()
}

/// A member of a forbid that holds a file of its second set breaks it by that file alone, its finding at that file with no line and a chain of no hop, new or owed, and the record of the check is read back by the program's own reader.
///
/// Scenario: the base holds `a/__init__.py`, `a/b/__init__.py` and `a/b/x.py`, none of which imports another; the head adds `a/b/y.py`, which imports nothing. `ordy.toml` declares, at line 3, a forbid of `a` loading `a/b`, whose members, the files of `a`, hold every file of `a/b`. The check is asked against the default branch, and its record written and read back.
///
/// Expected behavior:
/// - the one new breach is `a/b/y.py` with itself, its span at `a/b/y.py` with no line, its chain of no hop and its cause empty;
/// - the owed breaches are `a/b/__init__.py` and `a/b/x.py`, each with itself, each span at its file with no line, each chain of no hop and no cause;
/// - the record that the check writes is read back, its new finding's span at `a/b/y.py` with no line.
#[test]
fn a_member_that_holds_a_file_of_the_second_set_breaches_at_that_file_in_a_record_read_back() {
    let head = [BASE.as_slice(), &[("a/b/y.py", "x = 1\n")]].concat();
    let forbid = vec![
        text("id", 4, "a-loads-no-b"),
        text("from", 5, "a"),
        text("to", 6, "a/b"),
    ];
    let engine = asked((&BASE, &head), declaring(vec![rule("forbid", 3, forbid)]));

    let judged = judged(&engine).unwrap();
    let most = Named::AtMost(NAMED);
    let written = crate::native(&engine, &Asked::at(FOLDER), None, (most, "1.2.3")).unwrap();
    let read = Record::read(&written.record.value().to_string()).unwrap();

    let new = ("a/b/y.py", None);
    assert_eq!(
        said(&judged.new),
        [(["a/b/y.py", "a/b/y.py"], new, 0, Some(&[][..]))]
    );
    assert_eq!(
        said(&judged.owed),
        [
            (
                ["a/b/__init__.py", "a/b/__init__.py"],
                ("a/b/__init__.py", None),
                0,
                None
            ),
            (["a/b/x.py", "a/b/x.py"], ("a/b/x.py", None), 0, None),
        ]
    );
    let spans: Vec<(&str, Option<u64>)> = read
        .findings
        .items()
        .iter()
        .map(|finding| (finding.span.file.as_str(), finding.span.line))
        .collect();
    assert_eq!(spans, [("a/b/y.py", None)]);
}
