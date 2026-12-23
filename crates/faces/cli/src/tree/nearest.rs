// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaves nearest to what was asked: those beneath it, where its words open their paths, and else by spelling.

use spelling::distance;

use crate::Tree;

/// How many of the nearest leaves a refusal offers, at most.
pub(crate) const NEAREST: usize = 3;

impl Tree {
    /// Returns the paths of the leaves nearest to `asked`, at most three: where `asked` is the first words of a path and not the whole, as `rules` is of `rules migrate`, the leaves whose paths open with it, in the order of the tree, and no other; else the nearest by spelling first, leaves equally near in the order of the tree.
    #[must_use]
    pub fn nearest(&self, asked: &str) -> Vec<&str> {
        let paths = || {
            let commands = self.commands().iter();
            commands.map(|command| command.leaf().path.as_str())
        };
        let beneath = |path: &&str| {
            path.strip_prefix(asked)
                .is_some_and(|rest| rest.starts_with(' '))
        };
        let under: Vec<&str> = paths().filter(beneath).take(NEAREST).collect();
        if !under.is_empty() {
            return under;
        }
        let mut measured: Vec<(usize, &str)> =
            paths().map(|path| (distance(asked, path), path)).collect();
        measured.sort_by_key(|(far, _)| *far);
        measured
            .into_iter()
            .take(NEAREST)
            .map(|(_, path)| path)
            .collect()
    }
}
