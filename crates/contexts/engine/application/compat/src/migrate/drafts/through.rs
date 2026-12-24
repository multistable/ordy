// SPDX-License-Identifier: MIT OR Apache-2.0
//! The contracts that no native rule says since a basedir, a folder that pytest puts on Python's path, gave a statement the module that it names: the compatible reading reads the statement by the name that it wrote (3.5 of `docs/spec/compat.md`), and a rule sees the import of the file that the basedir gives, by no import statement (2.79 of `docs/spec/graph.md`), so it would be kept where its contract is broken; or since an external package that one forbids stands in a root package's folder, where a rule tells the two apart by no path.

use graph::{Direction, Followed, Node, Point, Role, Set};
use rules::Form;

use super::Rule;
use crate::migrate::judged::set;
use crate::migrate::places::Places;
use crate::modules::Modules;
use crate::translate::Translated;

/// A statement that names a module or an external package through a
/// basedir, on the graph of grimp's modules.
pub(super) struct Through<R: Role> {
    /// What it names and all that that reaches.
    reaches: Set<R>,
    /// Why no rule says a contract that forbids any of it.
    why: String,
}

/// Returns the statements of `places` that name a module of `modules`, or
/// an external package, through a basedir, one for each name, each with
/// what it reaches by the imports followed up to `point`.
pub(super) fn through<R: Role>(
    modules: &Modules<'_, '_, R>,
    places: &Places,
    point: Point,
) -> Vec<Through<R>> {
    let graph = modules.graph();
    let followed = Followed::up_to(point);
    let named = places.through_basedirs().iter().filter_map(|(name, by)| {
        let node = modules
            .file(name)
            .map(Node::File)
            .or_else(|| modules.external(name).map(Node::External))?;
        let asked = match node {
            Node::File(file) => Set::of_files([file], []),
            Node::External(package) => Set::of_files([], [package]),
        };
        let avoided = Set::of_files([], []);
        let reached = graph.reached(&asked, &followed, &avoided, Direction::Reach);
        let files = reached.files.into_iter().map(|(file, _)| file);
        let externals = reached.externals.into_iter().map(|(package, _)| package);
        let line = by.line.map_or_else(String::new, |line| format!(":{line}"));
        Some(Through {
            reaches: Set::of_files(files, externals).union(asked, graph),
            why: format!(
                "No rule says it: `{}{line}` imports `{name}` through a folder that pytest puts on Python's path, and a rule sees an import of `{}` there.",
                by.from, by.to
            ),
        })
    });
    named.collect()
}

/// Returns why no native rule says the contract that `rules` were drafted
/// from, where what one of them forbids by its path shares a file with the
/// folder of a root package: the rule would hold that file on both its
/// sides.
pub(super) fn shared(places: &Places, rules: &[Rule]) -> Option<String> {
    let path = rules.iter().find_map(|rule| places.meeting(&rule.joined))?;
    Some(format!(
        "No rule says it: it forbids an external package that is `{path}` on this tree, where a root package's own files stand too, and a rule tells the two apart by no path."
    ))
}

/// Returns why no native rule says the contract read as `translated`: one of
/// `through` names or reaches what a rule of it forbids. A contract that
/// judges a package's children for cycles is always said: an import that a
/// basedir gave names a root package or an external one, and no child.
pub(super) fn unsaid<R: Role>(
    modules: &Modules<'_, '_, R>,
    through: &[Through<R>],
    translated: &Translated<R>,
) -> Option<String> {
    let Translated::Rules { rules, .. } = translated else {
        return None;
    };
    if through.is_empty() {
        return None;
    }
    let graph = modules.graph();
    let forbidden = rules.iter().filter_map(|paired| match &paired.rule.form {
        Form::Forbid { to, .. } => set(graph, to),
        Form::Acyclic { .. } => None,
    });
    let judged: Vec<Set<R>> = forbidden.collect();
    let met = |by: &&Through<R>| {
        judged.iter().any(|judged| {
            let shared = judged.clone().intersection(by.reaches.clone(), graph);
            shared.files(graph).next().is_some() || shared.externals().next().is_some()
        })
    };
    through.iter().find(met).map(|by| by.why.clone())
}
