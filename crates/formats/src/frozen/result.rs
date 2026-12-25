// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `rules freeze`, and its value as a line carries it.

use serde_json::{Value, json};

use crate::Shown;
use crate::output::cut;
use crate::record::shown_value;

/// The version of the format of `rules freeze`'s result.
pub const FROZEN_VERSION: u32 = 0;

/// What `rules freeze` returns: the file that it wrote, and what it wrote otherwise than declared, or not at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frozen {
    /// What wrote it: the program's name and its version.
    pub producer: String,
    /// The flat file written, by its path from the top.
    pub file: String,
    /// How many contracts the file holds.
    pub contracts: usize,
    /// What has no flat form and is not written, in the order of the declarations.
    pub left_out: Shown<ListedRule>,
    /// What is written so that the file refuses more than the declarations do, in the order of the declarations.
    pub widened: Shown<ListedRule>,
    /// What is written so that the file refuses less than the declarations do, in the order of the declarations.
    pub narrowed: Shown<ListedRule>,
}

/// What of the declarations a freezing left out, widened or narrowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedRule {
    /// The id of the rule, as a check names it; of a `[[units]]` or a local file that is no rule, what its file names it by.
    pub id: String,
    /// The file that declares it, by its path from the top.
    pub file: String,
    /// The line of that file at which it is declared, from 1.
    pub line: u32,
    /// Why, in full sentences.
    pub why: String,
}

impl Frozen {
    /// Returns the result as a line carries it.
    #[must_use]
    pub fn value(&self) -> Value {
        json!({
            "format_version": FROZEN_VERSION,
            "producer": self.producer,
            "file": self.file,
            "contracts": self.contracts,
            "left_out": shown_value(&self.left_out, "left_out", ListedRule::value),
            "widened": shown_value(&self.widened, "widened", ListedRule::value),
            "narrowed": shown_value(&self.narrowed, "narrowed", ListedRule::value),
        })
    }
}

impl ListedRule {
    /// Returns what is listed as a line carries it.
    pub(crate) fn value(&self) -> Value {
        json!({
            "id": self.id,
            "file": self.file,
            "line": self.line,
            "why": self.why,
        })
    }

    /// Returns what is listed with each of its texts cut to its first `most` characters.
    pub(crate) fn cut(&self, most: usize) -> Self {
        Self {
            id: cut(&self.id, most),
            file: cut(&self.file, most),
            line: self.line,
            why: cut(&self.why, most),
        }
    }
}
