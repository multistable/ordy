// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a drawn graph's files write of what the codebase does not hold, drawn from streams of their own so that every other draw stays as it was: the missing imports (1.16 of `docs/spec/selector.md`), and by what a file names each external package (2.70 and 2.74 of `docs/spec/graph.md`).

use std::hash::{DefaultHasher, Hash, Hasher};

use crate::graph::{Certainty, Declared, External, Means};

use super::{Graph, Missing, Mix, Random, facts};

/// The names that [`missing`] draws a missing import of: two under the
/// codebase's package `pkg`, one under the other, and one with a dot in
/// front.
const MISSING: [&str; 3] = ["pkg.gone", "pkg.gone.sub", ".rel"];

/// Returns a stream of draws of its own, seeded by what `drawn` is: so that
/// what is drawn from it leaves the stream of every other draw as it was,
/// and each law's cases stay those they were before missing names and
/// before a forbid's grants, a forbid that holds none seeding it as it did
/// before they were, a missing import that declares no extension
/// module as it did before that could be drawn, and an edge into a package
/// as it did before its means were drawn.
pub(super) fn stream_of(drawn: &impl std::fmt::Debug) -> Random {
    let mut hasher = DefaultHasher::new();
    format!("{drawn:?}")
        .replace(", granted: []", "")
        .replace(", declared: Nothing", "")
        .replace(", means: Statement", "")
        .replace(", means: Declaration", "")
        .replace(", means: Call", "")
        .hash(&mut hasher);
    Random::new(hasher.finish())
}

/// Returns `graph` with, from each of its files once in four, a missing
/// import of a name of [`MISSING`], each as likely, with a hop word drawn
/// as [`edge`] draws one, caught once in four, looked up in a module once
/// in four, installed once in four and possible, at an ignored path, once
/// in four;
/// and each file given a module name
/// but once in five; and then each missing import declared an extension
/// module once in four, after every other draw, so that each case draws
/// what it drew before that could be; all drawn from a stream of its own
/// (see [`stream_of`]).
#[must_use]
pub(super) fn missing(graph: Graph) -> Graph {
    let random = &mut stream_of(&graph);
    let mut imports = Vec::new();
    for file in graph.files() {
        if random.one_in(4) {
            imports.push(Missing {
                file: file.clone(),
                name: (*random.pick(&MISSING).unwrap_or(&".rel")).to_owned(),
                loads: facts(random).0,
                caught: random.one_in(4),
                in_a_module: random.one_in(4),
                installed: random.one_in(4),
                certainty: if random.one_in(4) {
                    Certainty::Possible
                } else {
                    Certainty::Certain
                },
                declared: Declared::Nothing,
            });
        }
    }
    let named = graph
        .files()
        .iter()
        .filter(|_| !random.one_in(5))
        .cloned()
        .collect();
    for import in &mut imports {
        if random.one_in(4) {
            import.declared = Declared::ExtensionModule;
        }
    }
    graph.writing(imports, named)
}

/// Returns `graph` with each of its edges into external packages by an
/// import statement once in two, by a declaration once in four, and once
/// in four by a call, a possible edge, for [`Mix::Mixed`], and by a
/// declaration for [`Mix::AllCertain`]; drawn from a stream of its own (see
/// [`stream_of`]).
#[must_use]
pub(super) fn meant(graph: Graph, mix: Mix) -> Graph {
    let random = &mut stream_of(&graph.externals());
    let externals = graph
        .externals()
        .iter()
        .map(|edge| {
            let means = match (random.below(4), mix) {
                (0, Mix::Mixed) => Means::Call,
                (0, Mix::AllCertain) | (1, _) => Means::Declaration,
                _ => Means::Statement,
            };
            External {
                means,
                ..edge.clone()
            }
        })
        .collect();
    graph.leading_out(externals)
}

/// Returns `graph` with the certainty of each of its missing imports, and
/// of each of its edges into external packages, turned once in four, drawn
/// from a stream of its own (see [`stream_of`]): what a change makes that
/// adds or drops the rule that ignores the file of a missing part (2.68 of
/// `docs/spec/graph.md`), or that writes a call of a package's name in
/// place of its import, or its import in place of the call (2.70).
#[must_use]
pub(super) fn turned(graph: Graph) -> Graph {
    let random = &mut stream_of(&graph);
    let missing = graph
        .missing()
        .iter()
        .map(|import| {
            let certainty = match (random.one_in(4), import.certainty) {
                (true, Certainty::Certain) => Certainty::Possible,
                (true, Certainty::Possible) => Certainty::Certain,
                (false, certainty) => certainty,
            };
            Missing {
                certainty,
                ..import.clone()
            }
        })
        .collect();
    let externals = graph
        .externals()
        .iter()
        .map(|edge| {
            let means = match (random.one_in(4), edge.means) {
                (true, Means::Statement | Means::Declaration) => Means::Call,
                (true, Means::Call) => Means::Statement,
                (false, means) => means,
            };
            External {
                means,
                ..edge.clone()
            }
        })
        .collect();
    let named = graph.named_files().clone();
    graph.leading_out(externals).writing(missing, named)
}
