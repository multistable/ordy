// SPDX-License-Identifier: MIT OR Apache-2.0
//! The encoding that a file declares for itself, as Python reads the
//! declaration: a comment on the first line, or on the second where the
//! first holds a comment or nothing, in which `coding` is followed by `:`
//! or `=`, then spaces or tabs, then the encoding's name. A line ends at
//! `\r\n`, at a bare `\r` and at `\n`, as Python's tokenizer reads lines.

/// The names under which a file declares UTF-8, once the name is written in
/// small letters with `-` for each `_`: Python's own names for the codec,
/// and for the one that reads UTF-8 past a byte order mark. A name that
/// opens with `utf-8-` declares UTF-8 too, as Python's tokenizer reads it.
const UTF_8: [&str; 9] = [
    "utf-8",
    "utf8",
    "u8",
    "utf",
    "csutf8",
    "cp65001",
    "utf8-ucs2",
    "utf8-ucs4",
    "utf8-sig",
];

/// The names, written so too, under which a file may declare an encoding
/// other than UTF-8 and still be read: Python's names for encodings that
/// read each byte of ASCII as that character, so that a file of such bytes
/// alone is the same text in each of them and in UTF-8. The list is short,
/// and an encoding that is not on it, as `shift-jis`, is not read.
const OVER_ASCII: [&str; 17] = [
    "ascii",
    "us-ascii",
    "latin-1",
    "latin1",
    "iso-8859-1",
    "iso8859-1",
    "iso-8859-2",
    "iso8859-2",
    "iso-8859-15",
    "iso8859-15",
    "cp1250",
    "cp1251",
    "cp1252",
    "windows-1250",
    "windows-1251",
    "windows-1252",
    "koi8-r",
];

/// Returns the encoding that the file of `bytes` declares, as written,
/// where it declares one in which its text may not be what its bytes read
/// as UTF-8: any but UTF-8, and but those of [`OVER_ASCII`] where every
/// byte is ASCII.
pub(crate) fn declared(bytes: &[u8]) -> Option<String> {
    let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let (first, rest) = line(text);
    let name = match named(first) {
        Line::Names(name) => name,
        Line::Code => return None,
        Line::Silent => match named(line(rest).0) {
            Line::Names(name) => name,
            Line::Code | Line::Silent => return None,
        },
    };
    let written = String::from_utf8_lossy(name).into_owned();
    let normal = written.to_ascii_lowercase().replace('_', "-");
    let utf_8 = UTF_8.contains(&normal.as_str()) || normal.starts_with("utf-8-");
    let ascii = OVER_ASCII.contains(&normal.as_str()) && bytes.is_ascii();
    (!utf_8 && !ascii).then_some(written)
}

/// Returns the first line of `text`, without its end, and what stands after
/// that end: `\r\n`, a bare `\r` or `\n`.
fn line(text: &[u8]) -> (&[u8], &[u8]) {
    let Some(end) = text.iter().position(|byte| matches!(byte, b'\n' | b'\r')) else {
        return (text, &[]);
    };
    let after = match (text.get(end), text.get(end + 1)) {
        (Some(b'\r'), Some(b'\n')) => end + 2,
        _ => end + 1,
    };
    (
        text.get(..end).unwrap_or_default(),
        text.get(after..).unwrap_or_default(),
    )
}

/// What one of a file's first two lines says of its encoding.
enum Line<'a> {
    /// A comment that names an encoding.
    Names(&'a [u8]),
    /// A comment that names none, or a line of nothing but spaces: the next
    /// line may name one.
    Silent,
    /// Anything else: no line after it names the encoding.
    Code,
}

/// Returns what `line` says of the file's encoding.
fn named(line: &[u8]) -> Line<'_> {
    let Some(start) = line
        .iter()
        .position(|byte| !matches!(byte, b' ' | b'\t' | b'\x0c'))
    else {
        return Line::Silent;
    };
    let comment = line.get(start..).unwrap_or_default();
    match comment.first() {
        Some(b'#') => {}
        None => return Line::Silent,
        Some(_) => return Line::Code,
    }
    let mut rest = comment;
    while let Some(at) = rest.windows(6).position(|window| window == b"coding") {
        let after = rest.get(at + 6..).unwrap_or_default();
        if let Some(b':' | b'=') = after.first() {
            let name = after.get(1..).unwrap_or_default();
            let skipped = name
                .iter()
                .take_while(|byte| matches!(byte, b' ' | b'\t'))
                .count();
            let name = name.get(skipped..).unwrap_or_default();
            let length = name
                .iter()
                .take_while(|byte| {
                    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
                })
                .count();
            if length > 0 {
                return Line::Names(name.get(..length).unwrap_or_default());
            }
        }
        rest = after;
    }
    Line::Silent
}
