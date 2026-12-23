// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files differ by more than their line ends, and between which trees that is asked.

use super::given::path;
use crate::tree::{Changes, MemoryTree, Revision, Tree, edited, is_binary};

/// Returns a tree at `revision` that holds a file `a.txt` of `bytes`.
fn holding(revision: Revision, bytes: &[u8]) -> MemoryTree {
    MemoryTree::new(revision)
        .with_file(path("a.txt"), bytes)
        .expect("a tree can hold the file")
}

/// Returns the fixed revision `id`.
fn fixed(id: &str) -> Revision {
    Revision::Fixed(id.to_owned())
}

/// Returns the change of `a.txt` and of nothing else.
fn only_the_file() -> Changes {
    Changes {
        changed: vec![path("a.txt")],
        ..Changes::default()
    }
}

/// Returns a file whose zero byte stands after `before` others, with a line end of `end` after it.
fn zero_after(before: usize, end: &str) -> Vec<u8> {
    let mut bytes = vec![b'x'; before];
    bytes.push(0);
    bytes.extend_from_slice(end.as_bytes());
    bytes
}

/// A file of a working tree that differs from its commit's by line ends alone, each CRLF of either side read as LF, is no change; one that differs by anything else is, and so is any file that git holds as binary.
///
/// Scenario: a commit and a working tree each hold `a.txt`, with two spellings of its bytes. The members with the same text: LF and CRLF, each way round, line ends mixed on one side, and a file whose first zero byte is its 8,001st, past those that git looks at. The members with another: a line edited beside its new ends, a lone CR where the commit holds an LF, a CR more before a CRLF, a line end that one side alone holds at the file's end, and the two ends beside a zero byte, the file's first and its 8,000th.
///
/// Expected behavior:
/// - nothing is changed for each member with the same text, whichever of the two trees is the working one;
/// - `a.txt` alone is for each of the others.
#[test]
fn a_file_whose_line_ends_alone_differ_from_its_commit_s_is_no_change_of_a_working_tree() {
    let (past, past_too) = (zero_after(8000, "\n"), zero_after(8000, "\r\n"));
    let (last, last_too) = (zero_after(7999, "\n"), zero_after(7999, "\r\n"));
    let same: [(&[u8], &[u8]); 4] = [
        (b"one\ntwo\n", b"one\r\ntwo\r\n"),
        (b"one\r\ntwo\r\n", b"one\ntwo\n"),
        (b"one\r\ntwo\n", b"one\r\ntwo\r\n"),
        (&past, &past_too),
    ];
    let other: [(&[u8], &[u8]); 6] = [
        (b"one\ntwo\n", b"one\r\nthree\r\n"),
        (b"one\ntwo\n", b"one\rtwo\n"),
        (b"one\n", b"one\r\r\n"),
        (b"one", b"one\r\n"),
        (b"\0one\n", b"\0one\r\n"),
        (&last, &last_too),
    ];
    let told = |(was, is): (&[u8], &[u8])| {
        let (base, head) = (holding(fixed("c1"), was), holding(Revision::Working, is));
        [head.changed_since(&base), base.changed_since(&head)]
    };

    for (at, pair) in same.into_iter().enumerate() {
        assert_eq!(
            told(pair),
            [Ok(Changes::default()), Ok(Changes::default())],
            "{at}"
        );
    }
    for (at, pair) in other.into_iter().enumerate() {
        assert_eq!(
            told(pair),
            [Ok(only_the_file()), Ok(only_the_file())],
            "{at}"
        );
    }
    assert_eq!((is_binary(&past), is_binary(&last)), (false, true));
}

/// A file whose line ends alone differ between two fixed revisions is changed, since the history holds the two spellings; and one that a working tree alone says may be run is changed whatever its line ends.
///
/// Scenario: the revisions `c1` and `c2` hold `a.txt` with LF and with CRLF; and a working tree holds it with CRLF, as a file that may be run.
///
/// Expected behavior:
/// - `a.txt` is changed from `c1` to `c2`, and from `c1` to the working tree.
#[test]
fn line_ends_that_a_history_holds_are_a_change_and_so_is_a_file_that_became_one_to_run() {
    let base = holding(fixed("c1"), b"one\n");
    let recorded = holding(fixed("c2"), b"one\r\n");
    let run = holding(Revision::Working, b"one\r\n").with_executable(path("a.txt"));

    assert_eq!(recorded.changed_since(&base), Ok(only_the_file()));
    assert_eq!(run.changed_since(&base), Ok(only_the_file()));
}

/// A file that one of two trees cannot give is taken as edited, so that nothing that could not be compared is passed over.
///
/// Scenario: a base holds `a.txt`, and the head holds nothing at that path.
///
/// Expected behavior:
/// - the file is edited, asked either way.
#[test]
fn a_file_that_a_tree_cannot_give_is_taken_as_edited() {
    let base = holding(fixed("c1"), b"one\n");
    let head = MemoryTree::new(Revision::Working);
    let file = path("a.txt");

    assert!(edited((&head, &file), (&base, &file)));
    assert!(edited((&base, &file), (&head, &file)));
}
