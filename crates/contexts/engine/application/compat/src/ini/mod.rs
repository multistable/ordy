// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract file in the INI form, read as Python's `configparser.ConfigParser()` reads it, with its defaults: `=` and `:` between a key and its value, `#` and `;` before a comment, keys made lower case, a value carried on by indented lines, a section or a key given twice refused, and `%` read as `BasicInterpolation` reads it (2.1 to 2.6 of `docs/spec/compat.md`); and a file written in that form, which the reading reads back as written.

mod interpolate;
mod read;
#[cfg(test)]
mod tests;
mod write;

pub(crate) use read::{Ini, Kept, Unread, strip};
pub(crate) use write::{Section, Text, written};
