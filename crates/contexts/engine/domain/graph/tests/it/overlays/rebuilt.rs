// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graphs that the tests of overlays freeze: a drawn graph with the lines of its statements, a frozen graph given back to a builder less what an overlay takes, and the graph that an overlay assumes given again to a builder and frozen.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::{
    BuildError, Builder, Certainty, Fails, Given, Gives, Graph, Head, Kind, Loads, Snapshot,
};

use super::assumed::{Assumed, STATEMENT, drawn_line};
use crate::drawn::{Content, entry, hop_word};

/// Returns `content` given to a builder in its order, each edge, edge into
/// an external package and missing import with a line drawn from `rng` or
/// none, and frozen; the freeze's refusal where it makes no graph.
pub(crate) fn lined(content: &Content, rng: &mut Rng) -> Result<Snapshot, BuildError> {
    let mut builder = Builder::default();
    for (path, test) in &content.files {
        builder.file(path, if *test { Kind::Test } else { Kind::Source });
    }
    for edge in &content.edges {
        let certainty = if edge.certain {
            Certainty::Certain
        } else {
            Certainty::Possible
        };
        let line = drawn_line(rng);
        builder.edge(
            &edge.from,
            &edge.to,
            certainty,
            hop_word(edge.loads),
            edge.label,
            line,
        );
    }
    for (name, files) in &content.units {
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        builder.unit(name, &files);
    }
    for (path, module) in &content.modules {
        builder.module(path, module);
    }
    for (name, path) in &content.given {
        match path {
            Some(path) => builder.gives(name, path),
            None => builder.package(name),
        }
    }
    for (path, root, drawn) in &content.externals {
        builder.external_by(path, root, entry(*drawn), drawn_line(rng));
    }
    for (path, name, loads) in &content.missing {
        builder.missing(
            path,
            name,
            hop_word(*loads),
            drawn_line(rng),
            Fails::default(),
        );
    }
    builder.freeze()
}

/// Returns the content of `graph` given to a builder as the graph reads it,
/// each edge, edge into an external package and missing import with its
/// line, less what `assumed` takes of it: each file removed, with its
/// edges, every edge into it, its place in its unit and every name's
/// giving of it; each edge between the two files of a pair of `cuts`; each
/// edge into an external package of a file whose edges into them are
/// given; each missing import of a file whose missing imports are given;
/// the module name of each file whose module name is given; and what each
/// name whose giving is given gives. None where the graph gives
/// an id that it does not read back.
pub(crate) fn rebuilt(
    graph: &Graph<'_, Head>,
    assumed: &Assumed,
    cuts: &BTreeSet<(String, String)>,
) -> Option<Builder> {
    let gone = |path: &str| assumed.removed.contains(path);
    let mut builder = Builder::default();
    for file in graph.files() {
        let path = graph.path(file)?;
        if gone(path) {
            continue;
        }
        builder.file(path, graph.kind(file)?);
        for edge in graph.edges_from(file) {
            let pair = (path.to_owned(), graph.path(edge.to)?.to_owned());
            if cuts.contains(&pair) || gone(&pair.1) {
                continue;
            }
            let label = graph.label(edge.mechanism)?;
            builder.edge(
                path,
                &pair.1,
                edge.certainty,
                edge.loads,
                label,
                graph.line(edge),
            );
        }
        let module = graph
            .module(file)
            .filter(|_| !assumed.modules.contains_key(path));
        if let Some(module) = module {
            builder.module(path, module);
        }
        let entering = graph
            .externals_from(file)
            .filter(|_| !assumed.entering.contains_key(path));
        for external in entering {
            let name = graph.external_name(external.package)?;
            let entry = (external.loads, external.means);
            builder.external_by(path, name, entry, graph.external_line(external));
        }
        let kept = graph
            .missing_from(file)
            .filter(|_| !assumed.missing.contains_key(path));
        for missing in kept {
            let line = graph.missing_line(missing);
            builder.missing(path, missing.name, missing.loads, line, Fails::default());
        }
    }
    for unit in graph.units() {
        let files: Vec<&str> = graph
            .unit_files(unit)
            .map(|file| graph.path(file))
            .collect::<Option<_>>()?;
        let kept: Vec<&str> = files.into_iter().filter(|path| !gone(path)).collect();
        builder.unit(graph.unit_name(unit)?, &kept);
    }
    for (name, given) in graph.given() {
        if assumed.names.contains_key(name) {
            continue;
        }
        match given {
            Given::Package => builder.package(name),
            Given::File(_) | Given::Several(_) | Given::Nothing => {
                for file in graph.files_of(given) {
                    let path = graph.path(file)?;
                    if !gone(path) {
                        builder.gives(name, path);
                    }
                }
            }
        }
    }
    Some(builder)
}

/// Returns the kind that the reference model reads from `path`.
pub(crate) fn kind_of(path: &str) -> Kind {
    match model::written::kind(path) {
        model::Kind::Source => Kind::Source,
        model::Kind::Test => Kind::Test,
    }
}

/// Returns the graph that `assumed` assumes over `graph`, given again to a
/// builder, less what [`rebuilt`] takes, every edge of a file whose edges
/// are given whole and the edges cut, with the edges, edges into external
/// packages, missing imports and module names given, what each name given gives, each
/// import added and each file added where the graph holds none at its
/// path, of the kind that the model reads from its path; and frozen, or
/// the freeze's refusal. None where the graph gives an id that it does not
/// read back.
pub(crate) fn recomputed(
    graph: &Graph<'_, Head>,
    assumed: &Assumed,
) -> Option<Result<Snapshot, BuildError>> {
    let mut cuts = assumed.cuts.clone();
    for from in assumed.edges.keys() {
        let held = graph
            .file(from)
            .into_iter()
            .flat_map(|file| graph.edges_from(file));
        let ends = held.filter_map(|edge| Some((from.clone(), graph.path(edge.to)?.to_owned())));
        cuts.extend(ends);
    }
    let mut builder = rebuilt(graph, assumed, &cuts)?;
    for (from, edges) in &assumed.edges {
        for (to, certainty, loads, label, line) in edges {
            builder.edge(from, to, *certainty, *loads, label, *line);
        }
    }
    for (from, edges) in &assumed.entering {
        for (name, loads, means, line) in edges {
            builder.external_by(from, name, (*loads, *means), *line);
        }
    }
    for (from, to) in &assumed.adds {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
    }
    for (path, module) in &assumed.modules {
        if let Some(module) = module {
            builder.module(path, module);
        }
    }
    for (from, missing) in &assumed.missing {
        for (name, loads, line, fails) in missing {
            builder.missing(from, name, *loads, *line, *fails);
        }
    }
    for (name, gives) in &assumed.names {
        match gives {
            Gives::Files(paths) => paths.iter().for_each(|path| builder.gives(name, path)),
            Gives::Package => builder.package(name),
            Gives::Nothing => {}
        }
    }
    for path in assumed.added(graph) {
        builder.file(&path, kind_of(&path));
    }
    Some(builder.freeze())
}
