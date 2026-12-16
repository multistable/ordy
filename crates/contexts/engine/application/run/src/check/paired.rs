// SPDX-License-Identifier: MIT OR Apache-2.0
//! The imports of the base that an exception's imports of the head pair with across the change's moves, and those of the head that the base holds so, each at its certainty there or a surer one (7.11 and 16.2 of `docs/spec/rules.md`).

use graph::{Alignment, Base, Certainty, FileId, Graph, Head, Node, Packages, Role};
use rules::{Imports, Rule};

use super::aside::view;

/// Returns the surest certainty of the edges from `from` to the file
/// `to` that `view` follows, where it follows one.
fn surest<R: Role>(
    view: &graph::View<'_, R>,
    (from, to): (FileId<R>, FileId<R>),
) -> Option<Certainty> {
    let edges = view.edges_from(from).filter(|edge| edge.to == to);
    edges.map(|edge| edge.certainty).min()
}

/// Returns the surest certainty of the missing imports by which `from`
/// writes `name` on `graph`, where it writes one.
fn surest_written<R: Role>(
    graph: &Graph<'_, R>,
    (from, name): (FileId<R>, &str),
) -> Option<Certainty> {
    let written = graph.writing_from(from);
    let written = written.filter(|import| graph.written(*import) == Some(name));
    written.map(|import| import.certainty).min()
}

/// Returns the imports of the base, `aligned`'s, that `masked`, imports of
/// the head, pair with by `aligned` and `packages` (7.11 of
/// `docs/spec/rules.md`), and those of `masked` that the base holds so, on
/// the view of `rule`, each at its certainty on the head or a surer one: a
/// certain import of the head is held where the base holds it certain.
pub(super) fn paired(
    (aligned, packages): (&Alignment<'_, '_>, &Packages),
    rule: &Rule,
    masked: &Imports<Head>,
) -> (Imports<Base>, Imports<Head>) {
    let base = aligned.base();
    let head = aligned.head();
    let (view, on_head) = (view(&base, rule), view(&head, rule));
    let (mut imports, mut kept) = (Imports::default(), Imports::default());
    for (from, to) in &masked.edges {
        let Some(at) = aligned.base_file(*from) else {
            continue;
        };
        let paired: Vec<Node<Base>> = match to {
            Node::File(file) => aligned
                .base_file(*file)
                .map(Node::File)
                .into_iter()
                .collect(),
            Node::External(package) => packages.bases(*package).map(Node::External).collect(),
        };
        let wanted = match to {
            Node::File(file) => surest(&on_head, (*from, *file)),
            Node::External(_) => Some(Certainty::Certain),
        };
        let on_base = paired.iter().any(|paired| match paired {
            Node::File(file) => {
                let there = surest(&view, (at, *file));
                there.is_some() && there <= wanted
            }
            Node::External(package) => view
                .externals_from(at)
                .any(|external| external.package == *package),
        });
        if on_base {
            kept.edges.insert((*from, *to));
        }
        imports
            .edges
            .extend(paired.into_iter().map(|paired| (at, paired)));
    }
    for (from, name) in &masked.missing {
        let Some(at) = aligned.base_file(*from) else {
            continue;
        };
        let there = surest_written(&base, (at, name));
        if there.is_some() && there <= surest_written(&head, (*from, name)) {
            kept.missing.insert((*from, name.clone()));
        }
        imports.missing.insert((at, name.clone()));
    }
    (imports, kept)
}
