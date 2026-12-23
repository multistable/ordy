// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each import of a file gives, given to a builder: its edges, its external packages, and its missing imports, which are given once every file is read (2.21 to 2.27 and 2.53 to 2.62 of `docs/spec/graph.md`).

use facts::Raised;

use super::super::fold::{Edges, Folded, Pending, put_edges};
use super::super::statement::asked;
use super::declaring::Declaring;
use super::{Linking, missing};
use crate::build::{Builder, Takes};
use crate::edge::Loads;

impl Linking<'_, '_> {
    /// Gives `builder` what each import of each file gives: its edges,
    /// each once for its file and in groups of one manner and one line,
    /// and the external packages and the missing imports of each statement,
    /// each missing import ignored where `ignored` ignores a path at which
    /// its file would stand and an extension module where `declaring`
    /// declares one there.
    pub(super) fn edges(
        &mut self,
        builder: &mut Builder,
        (ignored, declaring): (&dyn Fn(&str) -> bool, &Declaring<'_>),
    ) {
        let mut pending = Vec::new();
        let mut at_import = Vec::new();
        for file in 0..self.statements.len() {
            self.imports(builder, file, (&mut pending, &mut at_import));
        }
        let installs = self.codebase.files.iter().map(|file| file.facts.installs);
        let paths = |file: usize| self.path(file);
        missing::put(
            builder,
            pending,
            (installs.collect(), &at_import),
            &paths,
            (ignored, declaring),
        );
    }

    /// Gives `builder` what each import of the file at `file` gives: its
    /// edges, each once and in groups of one manner and one line, and the
    /// external packages of each statement; its missing imports are put
    /// in `pending`, and its edges at import in `at_import`, each its file
    /// and its target, to be given once every file is read.
    pub(in crate::link) fn imports(
        &mut self,
        builder: &mut impl Takes,
        file: usize,
        (pending, at_import): (&mut Vec<Pending>, &mut Vec<(usize, usize)>),
    ) {
        let Some(from) = self.path(file) else {
            return;
        };
        let mut edges = Edges::new();
        let own = self.statements.get(file).cloned().unwrap_or_default();
        for statement in &own {
            let named = self.named.get(file).and_then(Option::as_ref);
            let gives = match asked(&statement.import.imported, named) {
                Ok(asked) => self.read_through(file, &asked),
                Err(written) => Folded {
                    missing: vec![written],
                    raised: Raised::ImportError,
                    ..Folded::default()
                },
            };
            gives.put(builder, (&mut edges, pending), (from, file), statement);
        }
        let loaded = edges
            .keys()
            .filter(|(_, loads, _)| *loads == Loads::AtImport);
        at_import.extend(loaded.map(|(target, ..)| (file, *target)));
        put_edges(builder, from, edges, &|target| self.path(target));
    }
}
