// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract's ignored imports read as a cut: each import expression matched against the graph's imports, module to module, and the edges of each match left out of the contract's rules, an import into an external package among them (3.7 of `docs/spec/compat.md`; 1.35 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use graph::{Cut, FileId, Followed, Node, Role, View};

use crate::contract::Ignored;
use crate::fields::Alerting;
use crate::modules::Modules;

/// A contract's ignored imports, read.
pub(crate) struct Read<R: Role> {
    /// The edges that its rules do not follow.
    pub(crate) cut: Cut<R>,
    /// How many imports, module to module, it leaves out.
    pub(crate) count: usize,
    /// A warning for each ignored import that matches none, where the
    /// contract asks to be warned.
    pub(crate) warnings: Vec<String>,
}

/// Returns the cut that `ignored` makes on the modules `modules`, among the
/// edges that `view` follows into a file and those that `followed` follows
/// into an external package.
///
/// # Errors
///
/// Returns why the contract is not judged, where an ignored import
/// matches no import and the contract says `error`: each that matches
/// none, in import-linter's words.
pub(crate) fn read<R: Role>(
    modules: &Modules<'_, '_, R>,
    (view, followed): (&View<'_, R>, &Followed),
    ignored: &Ignored,
) -> Result<Read<R>, String> {
    let graph = modules.graph();
    let mut unmatched: Vec<String> = Vec::new();
    let mut edges: BTreeSet<(FileId<R>, Node<R>)> = BTreeSet::new();
    let mut imports: BTreeSet<(String, String)> = BTreeSet::new();
    let mut warnings = Vec::new();
    for import in &ignored.imports {
        let importers: Vec<String> = modules.expand(&import.importer);
        // What the imported expression names is read once, and each import
        // of each importer is looked up in it.
        let imported = modules.matched(&import.imported);
        let mut found = false;
        for importer in importers {
            let Some(from) = modules.file(&importer) else {
                continue;
            };
            for edge in graph.edges_from(from).filter(|edge| view.follows(edge)) {
                let Some(to) = modules.name(edge.to) else {
                    continue;
                };
                if imported.names_file(modules, edge.to) {
                    found = true;
                    edges.insert((from, Node::File(edge.to)));
                    imports.insert((importer.clone(), to.to_owned()));
                }
            }
            let outward = graph
                .externals_from(from)
                .filter(|edge| followed.point().includes(edge.loads));
            for edge in outward {
                let Some(package) = graph.external_name(edge.package) else {
                    continue;
                };
                if imported.names_package(package) {
                    found = true;
                    edges.insert((from, Node::External(edge.package)));
                    imports.insert((importer.clone(), package.to_owned()));
                }
            }
        }
        if found {
            continue;
        }
        let message = format!(
            "No matches for ignored import {} -> {}.",
            import.importer.0, import.imported.0
        );
        if !unmatched.contains(&message) {
            unmatched.push(message);
        }
    }
    match ignored.alerting {
        Alerting::Error if !unmatched.is_empty() => return Err(unmatched.join("\n")),
        Alerting::Warn => warnings = unmatched,
        Alerting::Error | Alerting::Silent => {}
    }
    Ok(Read {
        cut: Cut::of(edges),
        count: imports.len(),
        warnings,
    })
}
