// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fix of a refusal that the codebase's roots cure: the line of `roots` to write, whole, or how to write it (2.7 of `docs/spec/compat.md`).

use super::Refusal;
use crate::output::bound::ECHO;

/// Returns `roots` as an array of TOML holds them, less its brackets; none where there are none, where one holds a character that is no letter or digit of ASCII, `/`, `.`, `_` or `-`, or where the text passes [`ECHO`] characters, so that a fix quotes no other text of the tree and its line keeps its bound.
fn listed(roots: &[String]) -> Option<String> {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "/._-".contains(letter);
    let safe = roots.iter().all(|root| root.chars().all(plain));
    let listed = format!("\"{}\"", roots.join("\", \""));
    (safe && !roots.is_empty() && listed.len() <= ECHO).then_some(listed)
}

impl Refusal {
    /// Returns the refusal with the fix that names `roots`, the codebase's roots and one folder more, under which every root package of the contracts is found, as the whole line to write where the configuration states no `roots`; or, where they cannot be named, the fix that asks for them.
    #[must_use]
    pub fn naming_roots(mut self, roots: &[String]) -> Self {
        self.fix = match listed(roots) {
            Some(roots) => format!(
                "Write `roots = [{roots}]` at the head of the configuration at the repository's top, an `ordy.toml` where none stands, and ask again: every root package is found so."
            ),
            None => "Write in `roots`, at the head of the configuration at the repository's top, an `ordy.toml` where none stands, the roots that `ordy profile` lists under `roots.used`, then each folder that the root packages are imported from, and ask again: one folder may not be enough.".to_owned(),
        };
        self
    }

    /// Returns the refusal as [`Refusal::naming_roots`] does, where the configuration states `roots`: the fix has the line stand in place of that one, since a file of TOML holds no key twice; or it asks for more folders after those that stand there.
    #[must_use]
    pub fn replacing_roots(mut self, roots: &[String]) -> Self {
        self.fix = match listed(roots) {
            Some(roots) => format!(
                "Write `roots = [{roots}]` in place of the `roots` of the configuration at the repository's top, and ask again: every root package is found so."
            ),
            None => "Write in the `roots` of the configuration at the repository's top, after those that it holds, each folder that the root packages are imported from, and ask again: one folder may not be enough.".to_owned(),
        };
        self
    }
}
