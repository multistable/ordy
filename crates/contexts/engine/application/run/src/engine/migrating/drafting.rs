// SPDX-License-Identifier: MIT OR Apache-2.0
//! The draft that the building engine answers: the units of a folder's working tree that declares nothing, drafted on the graph that a check builds of it, held as a check would judge them, and the configuration that declares them, which the caller writes (`docs/spec/init.md`).

use std::collections::BTreeSet;
use std::path::Path;

use graph::{Graph, Head};
use ports::{Caches, Lists, Parser, Projects, WorkingTrees};

use super::{OWN, followed, settled, stood};
use crate::check::Unjudged;
use crate::drafted::Draft;
use crate::engine::asked::Asked;
use crate::engine::building::{self, Building, through};
use crate::migrated::Unmigrated;
use crate::resolve::{Side, refused, unbuilt};

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the draft of the folder that `asked` names, its working
    /// tree: the units that [`rules::draft`] decides on the graph that a
    /// check builds of it, with the configuration at its top that declares
    /// them, made, or following what stood there and declared nothing, an
    /// entry a line in each list of two or more, for who edits it. No
    /// graph is built where something is declared, and no configuration
    /// made for a draft of no unit.
    ///
    /// # Errors
    ///
    /// Those of [`stood`]; those of the graph's build and of [`settled`], and the
    /// graph's own refusal where a check would not keep every rule of the
    /// draft, a fault of the program; and those of [`followed`].
    pub(in crate::engine) fn drafted(&self, asked: &Asked) -> Result<Draft, Unmigrated> {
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
        let stood = stood((&tree, &listed), projects, folder, &BTreeSet::new())?;
        let roots = self.roots_of((&tree, &listed), folder, asked.roots())?;
        let (snapshot, _, _) = self
            .built_through(folder, &tree, (&entries, &listed), &roots)
            .map_err(unread)?;
        let graph = Graph::<Head>::of(&snapshot);
        settled(projects, &stood, (folder, &graph))?;
        let units = rules::draft(&graph);
        let document = declarations::drafted(&units);
        declarations::held(&graph, &document)
            .map_err(|why| unread(building::unbuilt(folder, &why)))?;
        let files = [(OWN, &document)];
        let files = if units.is_empty() {
            &[][..]
        } else {
            &files[..]
        };
        let files = (files, Lists::EntryALine);
        let texts = followed((&tree, &entries), projects, folder, stood, files)?;
        Ok(Draft {
            file: texts.first().map(|text| text.file.clone()),
            units,
            texts,
        })
    }
}

#[cfg(test)]
mod tests;
