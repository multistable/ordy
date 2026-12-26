// SPDX-License-Identifier: MIT OR Apache-2.0
//! The freezing that the building engine answers: the declarations of a folder's working tree, read as a check reads them, frozen on the graph of its head into one flat file, which the caller writes (`docs/spec/migrate.md`).

use std::path::Path;

use declarations::Declarations;
use graph::{Graph, Head};
use ports::{Caches, Parser, Projects, Tree, TreePath, WorkingTrees};

use super::asked::Asked;
use super::building::{Building, through};
use super::contracts::{UnreadFile, from_top};
use super::judging::{configured, matched};
use crate::check::Unjudged;
use crate::flat::{Frozen, Unfrozen};
use crate::migrated::{How, Text};
use crate::resolve::{Side, refused, unbuilt};

/// Returns whether `declarations` declare a rule or a unit: at the top, or
/// in a local file.
fn declares(declarations: &Declarations) -> bool {
    !declarations.rules.is_empty()
        || !declarations.units.is_empty()
        || declarations.locals.iter().any(|local| {
            !local.given.is_empty() || !local.reads.is_empty() || !local.publishes.is_empty()
        })
}

/// Returns whether a file of `tree` stands at `file`, a path from its top.
fn stands(tree: &impl Tree, file: &str) -> bool {
    TreePath::new(file.as_bytes()).is_ok_and(|path| tree.bytes(&path).is_ok())
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the declarations of the folder that `asked` names, its
    /// working tree, read as a check reads them, frozen on the graph of its
    /// head, as a check builds it, into the flat file at `out`, a path from
    /// the top as `--config` reads one. No graph is built where nothing is
    /// declared, or where a file stands at `out`.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::judge`](super::Engine::judge) that what stands
    /// gives, as [`Unfrozen::Unread`]; [`Unfrozen::NoConfiguration`], where
    /// no configuration declares a rule or a unit;
    /// [`Unfrozen::OutputExists`], where a file of the tree stands at `out`;
    /// [`Unfrozen::UnreadFile`], where a file of the root packages that the
    /// flat file names was not read whole; and
    /// [`Unfrozen::NothingToFreeze`], where the declarations hold no rule
    /// that a contract says.
    pub(super) fn frozen(&self, asked: &Asked, out: &str) -> Result<Frozen, Unfrozen> {
        let folder = asked.folder();
        let unread = |unanswered| Unjudged::from(unbuilt(Side::Head)(unanswered));
        let tree = self
            .outside()
            .trees
            .working_tree(Path::new(folder))
            .map_err(|error| Unjudged::from(refused(folder, Side::Head)(error)))?;
        let entries = self.entries_of(folder, &tree).map_err(unread)?;
        let listed = through(folder, &entries).map_err(unread)?;
        let projects = &self.outside().projects;
        let (_, files, policy, _) = configured((&tree, &listed), projects, folder)?;
        let declarations = files.declarations;
        if !declares(&declarations) {
            return Err(Unfrozen::NoConfiguration {
                folder: folder.to_owned(),
            });
        }
        let file = from_top(out);
        if stands(&tree, &file) {
            return Err(Unfrozen::OutputExists { file });
        }
        let roots = self.roots_of((&tree, &listed), folder, asked.roots())?;
        let (snapshot, said, _) = self
            .built_through(folder, &tree, (&entries, &listed), &roots)
            .map_err(unread)?;
        let head = Graph::<Head>::of(&snapshot);
        if let Some(policy) = &policy {
            matched(policy, &head)?;
        }
        let frozen = compat::freeze(&head, &declarations);
        let rests = |path: &str| frozen.read.contains(path);
        if let Some(UnreadFile { file, why }) = self.unread_file((&tree, &said), rests) {
            return Err(Unfrozen::UnreadFile { file, why });
        }
        if frozen.contracts.is_empty() {
            return Err(Unfrozen::NothingToFreeze {
                folder: folder.to_owned(),
                listed: frozen.listed,
            });
        }
        Ok(Frozen {
            file: file.clone(),
            contracts: frozen.contracts.len(),
            listed: frozen.listed,
            texts: vec![Text {
                file,
                how: How::Created,
                text: frozen.text,
            }],
        })
    }
}

#[cfg(test)]
mod tests;
