// SPDX-License-Identifier: MIT OR Apache-2.0
//! Recorded cases: a graph of modules and their imports, a contract's options, and what import-linter 2.15 answered of it; read from their text, built and checked.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Builder, Certainty, Graph, Head, InTurn, Kind, Loads, Snapshot};
use ordy_compat::{Given, Verdict, check_modules, options};

/// One recorded case.
#[derive(Default)]
pub(crate) struct Case {
    /// Its name: the upstream test, or the corpus file, it was recorded from.
    pub(crate) name: String,
    /// The contract's type.
    pub(crate) kind: String,
    /// The root packages.
    pub(crate) roots: Vec<String>,
    /// The session's other options, each by its key.
    pub(crate) session: Vec<(String, String)>,
    /// The contract's options, each one text or a list.
    pub(crate) options: Vec<(String, Option<String>, Vec<String>)>,
    /// The name of its graph, none where import-linter refused the
    /// contract before it read one.
    pub(crate) graph: Option<String>,
    /// What import-linter answered: `kept`, `broken` or `invalid`.
    pub(crate) verdict: String,
    /// The pairs that break it, importer and imported.
    pub(crate) pairs: BTreeSet<(String, String)>,
    /// The imports nominated to break cycles: package, importer, imported
    /// and how many, as import-linter's set gave them.
    pub(crate) cycles: Vec<(String, String, String, usize)>,
    /// How many imports its ignored imports left out.
    pub(crate) ignored: Option<usize>,
    /// The children of its containers that no layer declares, where it is
    /// exhaustive, as import-linter's set gave them.
    pub(crate) undeclared: BTreeSet<String>,
}

/// A graph's modules, its external packages and its imports.
#[derive(Default)]
pub(crate) struct Listed {
    /// The modules of the codebase.
    pub(crate) modules: Vec<String>,
    /// The external packages, and the modules below them, each of which
    /// stands for the package at its top.
    pub(crate) externals: Vec<String>,
    /// The imports, importer and imported.
    pub(crate) imports: Vec<(String, String)>,
}

/// Recorded cases and the graphs that they are checked on, by name.
pub(crate) struct Recorded {
    /// The graphs.
    pub(crate) graphs: BTreeMap<String, Listed>,
    /// The cases, in order.
    pub(crate) cases: Vec<Case>,
}

/// Returns the cases of `text`.
#[expect(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a case file that does not read as the recorder writes it fails the test, as an assertion does: only the tests read it"
)]
pub(crate) fn read(text: &str) -> Recorded {
    let mut graphs = BTreeMap::new();
    let mut cases = Vec::new();
    let mut graph: Option<(String, Listed)> = None;
    let mut case: Option<Case> = None;
    for line in text.lines() {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let two = || {
            let (a, b) = rest.split_once(' ').unwrap();
            (a.to_owned(), b.to_owned())
        };
        if let Some((_, modules)) = &mut graph {
            match word {
                "module" => modules.modules.push(rest.to_owned()),
                "external" => modules.externals.push(rest.to_owned()),
                "import" => modules.imports.push(two()),
                "end" => {
                    let (name, modules) = graph.take().unwrap();
                    graphs.insert(name, modules);
                }
                _ => panic!("unknown line in a graph: {line}"),
            }
            continue;
        }
        if word == "graph" {
            graph = Some((rest.to_owned(), Listed::default()));
            continue;
        }
        if word == "case" {
            case = Some(Case {
                name: rest.to_owned(),
                ..Case::default()
            });
            continue;
        }
        let held = case.as_mut().unwrap();
        match word {
            "type" => rest.clone_into(&mut held.kind),
            "on" => held.graph = Some(rest.to_owned()),
            "root" => held.roots.push(rest.to_owned()),
            "session" => held.session.push(two()),
            "option" => {
                let (key, value) = rest.split_once(' ').unwrap_or((rest, ""));
                held.options
                    .push((key.to_owned(), Some(value.to_owned()), Vec::new()));
            }
            "list" => held.options.push((rest.to_owned(), None, Vec::new())),
            "item" => held.options.last_mut().unwrap().2.push(rest.to_owned()),
            "verdict" => rest.clone_into(&mut held.verdict),
            "pair" => {
                held.pairs.insert(two());
            }
            "cycle" => {
                let parts: Vec<&str> = rest.split(' ').collect();
                held.cycles.push((
                    parts[0].to_owned(),
                    parts[1].to_owned(),
                    parts[2].to_owned(),
                    parts[3].parse().unwrap(),
                ));
            }
            "ignored" => held.ignored = Some(rest.parse().unwrap()),
            "undeclared" => {
                held.undeclared.insert(rest.to_owned());
            }
            "end" => cases.push(case.take().unwrap()),
            _ => panic!("unknown line in a case: {line}"),
        }
    }
    Recorded { graphs, cases }
}

/// Returns the path of the module `name` among `modules`: a package's
/// `__init__.py` where another module is below it, else its own file. A
/// package that holds a module and that is no module itself is a folder
/// with no file.
fn path(name: &str, modules: &[String]) -> String {
    let below = format!("{name}.");
    let folder = name.replace('.', "/");
    if modules.iter().any(|held| held.starts_with(&below)) {
        format!("{folder}/__init__.py")
    } else {
        format!("{folder}.py")
    }
}

/// Returns the graph of `modules`, frozen: a file for each module of the
/// codebase, with its name, a package with no file for each name above a
/// module that is no module, and an edge, an import statement, for each
/// import.
#[expect(
    clippy::unwrap_used,
    reason = "a graph that a case draws and that does not build fails the test, as an assertion does: only the tests draw one"
)]
pub(crate) fn built(modules: &Listed) -> Snapshot {
    let mut builder = Builder::default();
    let mut above: BTreeSet<String> = BTreeSet::new();
    for name in &modules.modules {
        let mut parent = name.as_str();
        while let Some((up, _)) = parent.rsplit_once('.') {
            if !modules.modules.iter().any(|held| held == up) {
                above.insert(up.to_owned());
            }
            parent = up;
        }
    }
    for name in &above {
        builder.package(name);
    }
    for name in &modules.modules {
        let at = path(name, &modules.modules);
        builder.file(&at, Kind::Source);
        builder.module(&at, name);
    }
    for (from, to) in &modules.imports {
        let from = path(from, &modules.modules);
        if modules.externals.contains(to) {
            let top = to.split('.').next().unwrap_or(to);
            builder.external(&from, top, Loads::AtImport, None);
        } else {
            let to = path(to, &modules.modules);
            builder.edge(
                &from,
                &to,
                Certainty::Certain,
                Loads::AtImport,
                "import statement",
                None,
            );
        }
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the contract file of `case`, on the graph of `modules`, in the
/// INI form: its session and its one contract, each list a value carried
/// over indented lines. Where the graph lacks a root package, as a test of
/// import-linter may build it, the roots are the packages at the top of
/// the graph's modules, which grimp's graph holds.
pub(crate) fn ini(case: &Case, modules: &Listed) -> String {
    let tops: BTreeSet<&str> = modules
        .modules
        .iter()
        .filter_map(|name| name.split('.').next())
        .collect();
    let lacks = case.roots.iter().any(|root| !tops.contains(root.as_str()));
    let roots: Vec<&str> = if lacks && !tops.is_empty() {
        tops.into_iter().collect()
    } else {
        case.roots.iter().map(String::as_str).collect()
    };
    let mut lines = vec!["[importlinter]".to_owned(), "root_packages =".to_owned()];
    lines.extend(roots.iter().map(|root| format!("    {root}")));
    lines.extend(
        case.session
            .iter()
            .map(|(key, value)| format!("{key} = {value}")),
    );
    lines.push(String::new());
    lines.push("[importlinter:contract:case]".to_owned());
    lines.push("name = case".to_owned());
    lines.push(format!("type = {}", case.kind));
    for (key, one, many) in &case.options {
        if let Some(value) = one {
            lines.push(format!("{key} = {value}"));
        } else {
            lines.push(format!("{key} ="));
            lines.extend(many.iter().map(|item| format!("    {item}")));
        }
    }
    lines.join("\n") + "\n"
}

/// Returns how `case` differs from what the compatible reading answers of
/// it, none where it does not: its verdict, and for a contract that is not
/// refused its pairs, its nominated imports, its ignored imports and its
/// undeclared children.
#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a case file that does not read as the recorder writes it fails the test, as an assertion does: only the tests read it"
)]
pub(crate) fn differs(case: &Case, graphs: &BTreeMap<String, Listed>) -> Option<String> {
    let empty = Listed {
        modules: case.roots.clone(),
        ..Listed::default()
    };
    let modules = case.graph.as_ref().map_or(&empty, |name| &graphs[name]);
    let snapshot = built(modules);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let read = options(&Given::Ini(ini(case, modules))).unwrap().unwrap();
    let report = match check_modules(&graph, &read, &InTurn) {
        Ok(report) => report,
        Err(why) => {
            return (case.verdict != "invalid").then(|| format!("{}: refused: {why}", case.name));
        }
    };
    let checked = &report.contracts[0];
    let verdict = match &checked.verdict {
        Verdict::Kept => "kept",
        Verdict::Broken => "broken",
        Verdict::NotJudged(_) => "invalid",
    };
    let pairs: BTreeSet<(String, String)> = checked
        .pairs
        .iter()
        .map(|pair| (pair.importer.clone(), pair.imported.clone()))
        .collect();
    let cycles: Vec<(String, String, String, usize)> = checked
        .cycles
        .iter()
        .map(|cycle| {
            (
                cycle.package.clone(),
                cycle.importer.clone(),
                cycle.imported.clone(),
                cycle.imports.len(),
            )
        })
        .collect();
    let ignored = case
        .ignored
        .is_none_or(|ignored| ignored == checked.ignored);
    let undeclared: BTreeSet<String> = checked.undeclared.iter().cloned().collect();
    let mut reported = case.cycles.clone();
    reported.sort();
    let same = verdict == case.verdict
        && (verdict == "invalid"
            || (pairs == case.pairs
                && cycles == reported
                && ignored
                && undeclared == case.undeclared));
    (!same).then(|| {
        format!(
            "{}: import-linter {} {:?} {:?} {:?} {:?}, compat {verdict} {pairs:?} {cycles:?} {} {undeclared:?} {:?}",
            case.name,
            case.verdict,
            case.pairs,
            case.cycles,
            case.ignored,
            case.undeclared,
            checked.ignored,
            checked.verdict
        )
    })
}
