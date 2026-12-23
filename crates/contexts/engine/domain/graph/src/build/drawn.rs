// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a builder was given of its files' edges, of their edges into external packages and of their missing imports, read back as it was given, for what links some files alone and keeps no graph of them.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use super::builder::Builder;
use crate::edge::{Certainty, Entry, Loads};
use crate::graph::Fails;
use crate::overlay::Gives;

/// One edge as it was given: the path it goes from and the path it goes
/// to, its certainty, its hop word, its label and its line.
pub(crate) type GivenEdge<'builder> = (
    &'builder str,
    &'builder str,
    Certainty,
    Loads,
    &'builder str,
    Option<NonZeroU32>,
);

/// One edge into an external package as it was given: the path it goes
/// from, the package's name, its hop word with its means, and its line.
pub(crate) type GivenEntering<'builder> = (&'builder str, &'builder str, Entry, Option<NonZeroU32>);

/// One missing import as it was given: the path of its file, its name,
/// its hop word, its line and how it fails.
pub(crate) type GivenMissing<'builder> = (
    &'builder str,
    &'builder str,
    Loads,
    Option<NonZeroU32>,
    Fails,
);

impl Builder {
    /// Returns each edge given whose two paths `keeps` holds, one for each file that a group of edges
    /// goes to, in the order given, each as many times as it was given.
    pub(crate) fn given_edges_where(
        &self,
        keeps: &dyn Fn(&str, &str) -> bool,
    ) -> Vec<GivenEdge<'_>> {
        let mut given = Vec::new();
        for drawn in &self.edges {
            let from = self.paths.text(drawn.from);
            let label = self.labels.text(drawn.label);
            for to in self.sets.paths(drawn.to) {
                let to = self.paths.text(*to);
                if keeps(from, to) {
                    given.push((from, to, drawn.certainty, drawn.loads, label, drawn.line));
                }
            }
        }
        given
    }

    /// Returns each edge into an external package given, in the order
    /// given, each as many times as it was given.
    pub(crate) fn given_entering(&self) -> Vec<GivenEntering<'_>> {
        let mut given = Vec::with_capacity(self.entering.len());
        for (edge, means) in &self.entering {
            given.push((
                self.paths.text(edge.path),
                &*edge.name,
                (edge.loads, *means),
                edge.line,
            ));
        }
        given
    }

    /// Returns each missing import given, in the order given: the path of
    /// its file, its name, its hop word, its line and how it fails.
    pub(crate) fn given_missing(&self) -> Vec<GivenMissing<'_>> {
        let given = self.missing.iter().map(|(missing, fails)| {
            let path = self.paths.text(missing.path);
            (path, &*missing.name, missing.loads, missing.line, *fails)
        });
        given.collect()
    }

    /// Returns what each dotted name was said to give, as a freeze keeps
    /// it: the files that it gives, each file's module name giving it, or
    /// a package with no file where it gives no file.
    pub(crate) fn given_names(&self) -> BTreeMap<String, Gives> {
        let mut files: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        let mut packages: BTreeSet<&str> = BTreeSet::new();
        for (name, path) in &self.given {
            match path {
                Some(path) => {
                    let path = self.paths.text(*path).to_owned();
                    files.entry(name).or_default().insert(path);
                }
                None => {
                    packages.insert(name);
                }
            }
        }
        for (path, name) in &self.modules {
            let path = self.paths.text(*path).to_owned();
            files.entry(name).or_default().insert(path);
        }
        let mut table: BTreeMap<String, Gives> = packages
            .into_iter()
            .map(|name| (name.to_owned(), Gives::Package))
            .collect();
        for (name, files) in files {
            table.insert(name.to_owned(), Gives::Files(files));
        }
        table
    }
}
