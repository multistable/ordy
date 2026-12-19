// SPDX-License-Identifier: MIT OR Apache-2.0
//! `WORD-003`: a hub's `## Language` states what its part owns in the one
//! form that is read.
//!
//! The lint reads the hubs alone, and no code: each hub's `## Language`, as
//! [`crate::stages::guides::words`] reads it. A form that cannot be read is
//! a finding, since a section that is not read could own any word: a list of
//! an `Owns` list's form under another paragraph among them. An item nested
//! under an owned word's item owns nothing, and is no finding.
//!
//! A word that two hubs own is no finding: each context keeps its own sense
//! of a word it shares, since a context bounds what its words mean, and
//! inside one context a word has one meaning, which a review holds, and the
//! context's language rule judges where the semantic tier has one.

use pulldown_cmark::Options;

use crate::finding::Finding;
use crate::stages::guides::Scope;
use crate::stages::guides::markdown::blocks;
use crate::stages::guides::tree::{Tree, hub_path};
use crate::stages::guides::words::{self, Unread};

/// The lint's id.
pub const LINT: &str = "WORD-003";

/// How a `## Language` states what it owns, as a fix says it.
const FORM: &str = "Write `Owns:` on a line of its own and, after it, a list whose items each open with the owned word in bold and a colon; or `Owns: no word.` where the part owns none";

/// Returns `WORD-003`'s findings, at each hub that `scope` judges.
#[must_use]
pub fn findings(tree: &Tree, scope: &Scope) -> Vec<Finding> {
    let mut found = Vec::new();
    for (folder, text) in tree.hubs.iter().filter(|(folder, _)| scope.covers(folder)) {
        let path = hub_path(folder);
        let Some(language) = words::read(&blocks::read(text, Options::empty())) else {
            continue;
        };
        found.extend(
            language
                .unread
                .iter()
                .map(|(line, unread)| unreadable(&path, *line, *unread)),
        );
    }
    found.sort();
    found
}

/// The finding of a form of `## Language` that the lint cannot read.
fn unreadable(path: &str, line: u32, unread: Unread) -> Finding {
    let what = match unread {
        Unread::NoStatement => {
            "`## Language` holds no `Owns` statement, so the lint cannot read which words the part owns"
        }
        Unread::Statement => {
            "This `Owns` statement is in no form that the lint reads, so the words it owns are unknown"
        }
        Unread::NoList => "No list follows this `Owns:`, so the words it owns are unknown",
        Unread::Item => {
            "This item of an `Owns` list does not open with a word in bold and a colon after it, so the word it owns is unknown"
        }
        Unread::List => {
            return Finding::new(
                LINT,
                path,
                line,
                "This list has the form of an `Owns` list, each item opening with bold text and a colon, and the paragraph before it is not `Owns:`, so whether the part owns its words is unknown",
                "Put the items under a line that is `Owns:` and nothing else, where the part owns the words; or write them in another form, where it does not",
            );
        }
    };
    Finding::new(LINT, path, line, what, FORM)
}

#[cfg(test)]
mod tests;
