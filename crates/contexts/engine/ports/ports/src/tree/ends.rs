// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a file but for its line ends, which git writes anew as it
//! checks a text out.

use std::borrow::Cow;

/// How many of a file's first bytes are looked at for a zero byte, which
/// makes the file binary.
const FIRST_FEW_BYTES: usize = 8000;

/// Returns whether git holds a file of `bytes` as binary, whose line ends
/// it never writes anew on its own: whether a zero byte stands among its
/// first 8,000.
#[must_use]
pub fn is_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(FIRST_FEW_BYTES).any(|byte| *byte == 0)
}

/// Returns `bytes` with each CRLF read as LF, as Python reads a file and as
/// git records a text, and nothing else read otherwise: a lone CR stays as
/// it is, and so does every byte of a file that git holds as binary
/// ([`is_binary`]).
///
/// # Examples
///
/// ```
/// use ordy_ports::lf_ends;
///
/// assert_eq!(*lf_ends(b"one\r\ntwo\n"), *b"one\ntwo\n");
/// assert_eq!(*lf_ends(b"one\rtwo\r\r\n"), *b"one\rtwo\r\n");
/// assert_eq!(*lf_ends(b"\0one\r\n"), *b"\0one\r\n");
/// ```
#[must_use]
pub fn lf_ends(bytes: &[u8]) -> Cow<'_, [u8]> {
    if !bytes.contains(&b'\r') || is_binary(bytes) {
        return Cow::Borrowed(bytes);
    }
    let mut rest = bytes.iter().copied().peekable();
    let read = std::iter::from_fn(|| {
        let byte = rest.next()?;
        let ends = (byte == b'\r').then(|| rest.next_if_eq(&b'\n')).flatten();
        Some(ends.unwrap_or(byte))
    });
    Cow::Owned(read.collect())
}
