// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a builder was given of its files' edges, of their edges into external packages and of their missing imports, read back as it was given, for what links some files alone and keeps no graph of them.

use std::num::NonZeroU32;

use super::builder::Builder;
use crate::edge::{Certainty, Loads};
use crate::graph::Fails;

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
/// from, the package's name, its hop word and its line.
pub(crate) type GivenEntering<'builder> = (&'builder str, &'builder str, Loads, Option<NonZeroU32>);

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
    /// Returns each edge given, one for each file that a group of edges
    /// goes to, in the order given, each as many times as it was given.
    pub(crate) fn given_edges(&self) -> Vec<GivenEdge<'_>> {
        let mut given = Vec::new();
        for drawn in &self.edges {
            let from = self.paths.text(drawn.from);
            let label = self.labels.text(drawn.label);
            for to in self.sets.paths(drawn.to) {
                let to = self.paths.text(*to);
                given.push((from, to, drawn.certainty, drawn.loads, label, drawn.line));
            }
        }
        given
    }

    /// Returns each edge into an external package given, in the order
    /// given, each as many times as it was given.
    pub(crate) fn given_entering(&self) -> Vec<GivenEntering<'_>> {
        let mut given = Vec::with_capacity(self.entering.len());
        for edge in &self.entering {
            given.push((
                self.paths.text(edge.path),
                &*edge.name,
                edge.loads,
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
}
