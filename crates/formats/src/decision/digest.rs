// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's digest as a decision's record writes it: the SHA-256 of its bytes, as 64 hexadecimal digits in small letters; and the record's `digests`, read.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{Map, Value};

use super::read::refuse;
use crate::DecisionError;

/// Returns `digest` as 64 hexadecimal digits in small letters, as `sha256sum` prints a digest.
pub(super) fn written(digest: &[u8; 32]) -> String {
    digest
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

/// Returns the 32 bytes that `text` writes as 64 hexadecimal digits in
/// small letters; none where it writes them otherwise, with another length,
/// a capital letter or any other character.
pub(super) fn read(text: &str) -> Option<[u8; 32]> {
    let digits = text.as_bytes();
    if digits.len() != 64 {
        return None;
    }
    let value = |digit: u8| match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    };
    let mut digest = [0; 32];
    let (pairs, _) = digits.as_chunks::<2>();
    for (byte, &[high, low]) in digest.iter_mut().zip(pairs) {
        *byte = (value(high)? << 4) | value(low)?;
    }
    Some(digest)
}

/// Returns each path that the object `digests` of `fields` maps, with the
/// 32 bytes of the SHA-256 that it maps the path to, where the record gives
/// it.
pub(super) fn digests(fields: &Map<String, Value>) -> Result<Option<Digests>, DecisionError> {
    let expected =
        "an object that maps paths, each to a SHA-256 as 64 hexadecimal digits in small letters";
    let given = match fields.get("digests") {
        None => return Ok(None),
        Some(Value::Object(given)) => given,
        Some(_) => return Err(refuse("digests", expected)),
    };
    given
        .iter()
        .map(|(path, given)| {
            let digest = given.as_str().and_then(read);
            digest
                .map(|digest| (path.clone(), digest))
                .ok_or(refuse("digests", expected))
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// Each path of `changed` at which a working tree's answer read bytes, with the 32 bytes of their SHA-256.
pub(super) type Digests = BTreeMap<String, [u8; 32]>;
