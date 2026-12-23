// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file read but for its line ends.

use crate::tree::{is_binary, lf_ends};

/// Returns a file whose zero byte stands after `before` others, with a line end of `end` after it.
fn zero_after(before: usize, end: &str) -> Vec<u8> {
    let mut bytes = vec![b'x'; before];
    bytes.push(0);
    bytes.extend_from_slice(end.as_bytes());
    bytes
}

/// Each CRLF is read as LF and nothing else is read otherwise, save in a file that git holds as binary, which is read as it is.
///
/// Scenario: the members are files with CRLF, with LF, with the two mixed, with a lone CR within and at the end, with a CR more before a CRLF, and empty; and files whose zero byte is their first, their 8,000th and their 8,001st, which is past those that git looks at.
///
/// Expected behavior:
/// - each CRLF is an LF in what is read of the first ones, and every other byte is the file's;
/// - the two files whose zero byte stands among their first 8,000 are binary, and read as they are, and the third is neither.
#[test]
fn each_crlf_is_read_as_lf_save_in_a_file_that_git_holds_as_binary() {
    let (last, past) = (zero_after(7999, "\r\n"), zero_after(8000, "\r\n"));
    let past_read = zero_after(8000, "\n");
    let members: [(&[u8], &[u8], bool); 10] = [
        (b"one\r\ntwo\r\n", b"one\ntwo\n", false),
        (b"one\ntwo\n", b"one\ntwo\n", false),
        (b"one\r\ntwo\nthree", b"one\ntwo\nthree", false),
        (b"one\rtwo\n", b"one\rtwo\n", false),
        (b"one\r", b"one\r", false),
        (b"one\r\r\n", b"one\r\n", false),
        (b"", b"", false),
        (b"\0one\r\n", b"\0one\r\n", true),
        (&last, &last, true),
        (&past, &past_read, false),
    ];

    for (at, (bytes, read, binary)) in members.into_iter().enumerate() {
        assert_eq!(*lf_ends(bytes), *read, "{at}");
        assert_eq!(is_binary(bytes), binary, "{at}");
    }
}
