// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codec's version, which the bytes of every facts open with, and what
//! a minor may change.

use serde::{Deserialize, Serialize};

/// Names a version of the codec by its major and its minor.
///
/// A minor appends values after the whole of the facts of the minor before
/// it, never inside one of their parts, and changes nothing that an earlier
/// minor wrote, so that a reader of an earlier minor reads a later one whole
/// and ignores what it appends: a field appended to an import would be read
/// by such a reader as other facts. Each minor's golden is kept, so that an
/// older reader's test reads it; and a reader of a later minor reads an
/// earlier minor's bytes by taking the values that they lack as absent:
/// each list that a later minor appends, empty, and its flag false. Any
/// other change, a field or an alternative added to a value of minor 0
/// among them, is a new major, which a reader of another major refuses.
/// The facts are a cache, so a new major costs one extraction of each file.
/// The goldens of the codec's tests hold what minor 0, minor 1, minor 2,
/// minor 3, minor 4, minor 5 and minor 6 wrote and what minor 7 writes, and a test
/// whose matches name every alternative stops building where one is added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version {
    /// The major: a reader reads its own alone.
    pub major: u32,
    /// The minor: a reader reads every minor of its major.
    pub minor: u32,
}

/// The version that this crate writes, and the major that it reads: 2.7.
/// Major 1 wrote, with each definition and each import, the whole list of
/// what it stands in, and no enclosures. Minor 1 appends, after the name
/// lists of minor 0, the strings, the chains, the fixtures, the requests,
/// the list of `pytest_plugins` and the pragmas, in that order; minor 2
/// appends, after them, the folded strings; minor 3 appends, after those,
/// the `try` clauses that catch an import's failure, then whether the file
/// installs names; minor 4 appends, after those, the main guards; minor 5
/// appends, after those, the calls that import, list or run modules by
/// their names; minor 6 appends, after those, where each pragma stands;
/// minor 7 appends, after those, the named guards.
pub const VERSION: Version = Version { major: 2, minor: 7 };
