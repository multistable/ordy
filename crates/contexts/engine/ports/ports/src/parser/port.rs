// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trait of a parser.

use facts::{Extractor, Facts};

/// Reads one file's bytes into its facts.
///
/// A parser is given bytes and nothing else: no path, no other file and no
/// setting of a run, so that the same bytes give the same facts wherever
/// and whenever they are read. It refuses nothing: a file that declares an
/// encoding other than UTF-8, bytes that are not UTF-8, and bytes that the
/// grammar does not admit, give facts whose header says so.
///
/// A file is read as encoded, its text not read, where it declares an
/// encoding other than UTF-8, and under the name that it declares:
/// [`declared_encoding`](super::declared_encoding) reads the declaration
/// by the form that Python publishes, and an answer that a file is encoded
/// agrees with it. The declaration is read before the bytes are tried, so
/// a file that declares such an encoding is encoded whether its bytes are
/// UTF-8 or not; but a parser may read the text of a file of ASCII alone,
/// where it knows that the encoding reads each byte of ASCII as that
/// character. Any other file whose bytes are not UTF-8 is read as not
/// UTF-8 from the offset, in bytes, of its first byte that is not.
pub trait Parser {
    /// Returns what the file of `bytes` says, as written.
    ///
    /// The header of the facts states the extractor that read them, which
    /// is one for every file that this parser reads, and the content id of
    /// `bytes`, which is the key that the facts are kept under.
    fn facts(&self, bytes: &[u8]) -> Facts;

    /// Returns the extractor that reads every file that this parser reads,
    /// the one that the header of each of its facts states: facts that
    /// another extractor read are not this parser's, wherever they were
    /// kept.
    fn extractor(&self) -> Extractor;
    /// Returns the bytes of stack that reading one file takes on the thread
    /// that calls [`facts`](Self::facts), which the parser reads on: a
    /// caller gives each thread that it reads files on at least this many,
    /// so that the parser's bound of depth holds there.
    fn stack(&self) -> usize;
}
