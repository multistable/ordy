// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads facts from their bytes: the major first, then the minor and the
//! seal, and the facts only from bytes that hold their seal.

use std::fmt;

use super::coherent::incoherent;
use super::minor::{Minor0, Minor1, Minor2, Minor3, Minor4, Minor5, Minor6, Minor7, joined};
use super::seal::{SEAL, seal};
use super::version::VERSION;
use crate::file::Facts;

/// Why bytes were not read as facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// The bytes end before they state a major, or, under this reader's
    /// major, a minor: they hold no facts.
    Unversioned,
    /// The bytes state a major that this reader does not read; nothing
    /// after the major was read.
    UnknownMajor {
        /// The major that the bytes state.
        major: u32,
    },
    /// The bytes do not hold their seal: they end before it, or it is not
    /// the seal of the bytes around it, so they were damaged.
    Corrupt,
    /// The bytes after the seal are not facts of this reader's major, as
    /// the codec's own words say.
    Malformed(String),
    /// The bytes state this reader's minor, or an earlier one, and more
    /// bytes follow the facts than that minor writes.
    Trailing {
        /// The minor that the bytes state.
        minor: u32,
        /// How many bytes follow the facts.
        bytes: usize,
    },
    /// The facts do not hold together, as no type of theirs can say: what
    /// they say that cannot be. The writer refuses such facts by the same
    /// check, so no bytes that this crate wrote are refused so.
    Incoherent(&'static str),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        const AGAIN: &str = "Read the file's facts from its bytes again.";
        let major = VERSION.major;
        match self {
            Self::Unversioned => write!(
                formatter,
                "The bytes end before they state the codec's version, so they hold no facts. {AGAIN}"
            ),
            Self::UnknownMajor { major: found } => write!(
                formatter,
                "The facts are written in major {found} of the codec, and this reader reads major {major} alone. {AGAIN}"
            ),
            Self::Corrupt => write!(
                formatter,
                "The bytes do not hold their seal, so they were damaged. {AGAIN}"
            ),
            Self::Malformed(said) => write!(
                formatter,
                "The bytes after the seal are not facts of major {major}: {said}. {AGAIN}"
            ),
            Self::Trailing { minor, bytes } => write!(
                formatter,
                "The facts are written in version {major}.{minor} of the codec, and {bytes} bytes follow them that the minor does not write. {AGAIN}"
            ),
            Self::Incoherent(said) => {
                write!(formatter, "The facts do not hold together: {said}. {AGAIN}")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

impl Facts {
    /// Returns the facts that `bytes` hold, as [`Facts::encode`] wrote them.
    ///
    /// The major is judged as soon as it is read, and nothing after it is
    /// read under another. Then the minor and the seal are read, and the
    /// facts only from bytes that hold their seal: of an earlier minor, with
    /// each list that a later minor appends empty, since the earlier one
    /// writes none. What follows
    /// the facts is ignored when the minor is later than this reader's,
    /// which is what a later minor appends, and refused otherwise. Last, facts that do not
    /// hold together are refused, by the check that the writer refuses them
    /// with.
    ///
    /// # Errors
    ///
    /// Returns [`DecodeError::Unversioned`] for bytes that state no version,
    /// [`DecodeError::UnknownMajor`] for a major other than [`VERSION`]'s,
    /// [`DecodeError::Corrupt`] for bytes that do not hold their seal,
    /// [`DecodeError::Malformed`] for bytes after the seal that are not
    /// facts, [`DecodeError::Trailing`] for bytes after the facts of a
    /// minor that writes none, and [`DecodeError::Incoherent`] for facts
    /// that say what cannot be.
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let Ok((major, after_major)) = postcard::take_from_bytes::<u32>(bytes) else {
            return Err(DecodeError::Unversioned);
        };
        if major != VERSION.major {
            return Err(DecodeError::UnknownMajor { major });
        }
        let Ok((minor, sealed)) = postcard::take_from_bytes::<u32>(after_major) else {
            return Err(DecodeError::Unversioned);
        };
        let version = bytes
            .get(..bytes.len().saturating_sub(sealed.len()))
            .unwrap_or_default();
        let (Some(held), Some(body)) = (sealed.get(..SEAL), sealed.get(SEAL..)) else {
            return Err(DecodeError::Corrupt);
        };
        if held != seal(&[version, body]) {
            return Err(DecodeError::Corrupt);
        }
        let malformed = |error: postcard::Error| DecodeError::Malformed(error.to_string());
        let (minor0, after) = postcard::take_from_bytes::<Minor0>(body).map_err(malformed)?;
        // The bytes of an earlier minor write no list of a later one: each is
        // absent, and read as empty.
        let (minor1, after) = if minor < 1 {
            (Minor1::default(), after)
        } else {
            postcard::take_from_bytes::<Minor1>(after).map_err(malformed)?
        };
        let (minor2, after) = if minor < 2 {
            (Minor2::default(), after)
        } else {
            postcard::take_from_bytes::<Minor2>(after).map_err(malformed)?
        };
        let (minor3, after) = if minor < 3 {
            (Minor3::default(), after)
        } else {
            postcard::take_from_bytes::<Minor3>(after).map_err(malformed)?
        };
        let (minor4, after) = if minor < 4 {
            (Minor4::default(), after)
        } else {
            postcard::take_from_bytes::<Minor4>(after).map_err(malformed)?
        };
        let (minor5, after) = if minor < 5 {
            (Minor5::default(), after)
        } else {
            postcard::take_from_bytes::<Minor5>(after).map_err(malformed)?
        };
        let (minor6, after) = if minor < 6 {
            (Minor6::default(), after)
        } else {
            postcard::take_from_bytes::<Minor6>(after).map_err(malformed)?
        };
        let (minor7, after) = if minor < 7 {
            (Minor7::default(), after)
        } else {
            postcard::take_from_bytes::<Minor7>(after).map_err(malformed)?
        };
        let later_minors = (minor3, minor4, minor5, minor6, minor7);
        let mut facts = joined((minor0, minor1, minor2), later_minors);
        if minor < 6 {
            // The bytes of an earlier minor place no pragma: each stands at
            // the top level.
            facts.pragmas_within = vec![None; facts.pragmas.len()];
        }
        let later = minor > VERSION.minor;
        if !later && !after.is_empty() {
            return Err(DecodeError::Trailing {
                minor,
                bytes: after.len(),
            });
        }
        match incoherent(&facts) {
            Some(said) => Err(DecodeError::Incoherent(said)),
            None => Ok(facts),
        }
    }
}
