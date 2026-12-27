// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a cut takes, held to the text written again: on codebases drawn from seeds, each change counts without what `taken` takes the tests that it counts on the same codebase written without the statements and strings that the cut names, linked afresh; and the imports taken are the pairs of those statements.

use std::collections::BTreeSet;

use graph::{Certainty, Cut, Graph, Head, Point, Set, Snapshot};
use impact::{Changes, imports_taken, taken};
use model::laws::{Case, Outcome, Random, check};
use ports::MemoryProjects;

use crate::check::tests::{FOLDER, engine, history};
use crate::engine::{Asked, Engine};

/// The packages of the source, each of which holds its `__init__.py` by chance.
const PACKAGES: [&str; 4] = ["app", "app/a", "app/a/c", "app/b"];

/// The source modules, always there.
const MODULES: [&str; 5] = [
    "app/m.py",
    "app/a/n.py",
    "app/a/o.py",
    "app/a/c/q.py",
    "app/b/p.py",
];

/// The test modules, always there.
const TESTS: [&str; 3] = [
    "tests/test_one.py",
    "tests/test_two.py",
    "tests/sub/test_three.py",
];

/// The other files of the tests, each there by chance: the helpers' package `kit` with both its files or neither.
const BESIDE: [&[&str]; 6] = [
    &["tests/__init__.py"],
    &["tests/sub/__init__.py"],
    &["tests/conftest.py"],
    &["tests/sub/conftest.py"],
    &["tests/helpers.py"],
    &["tests/kit/__init__.py", "tests/kit/fakes.py"],
];

/// The folders that a set of a cut may name, beside the codebase's files.
const FOLDERS: [&str; 8] = [
    ".",
    "app",
    "app/a",
    "app/a/c",
    "app/b",
    "tests",
    "tests/sub",
    "tests/kit",
];

/// A codebase written again, each file with its text, and the pairs of files that the import statements left out joined.
type Rewritten = (Vec<(String, String)>, BTreeSet<(String, String)>);

/// How a part of a drawn file loads the file that it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// An import statement.
    Statement,
    /// A string that a call imports.
    Call,
    /// An import of a module that the package of the file lacks, which
    /// loads the package alone and names no file.
    Lacking,
}

/// One part of a drawn file's text: its text, and the file of the codebase that it names, with how it loads it, where it names one.
struct Part {
    /// The text.
    text: String,
    /// The file that it names, and how it loads it.
    names: Option<(String, By)>,
}

/// Returns the module's name of the file at `path`: `app.a` for `app/a/__init__.py`, `app.a.n` for `app/a/n.py`.
fn module(path: &str) -> String {
    let name = path.strip_suffix(".py").unwrap_or(path);
    name.strip_suffix("/__init__")
        .unwrap_or(name)
        .replace('/', ".")
}

/// Returns the name by which the file at `path` of the codebase of `paths` imports the file `target`: its module's name from the top; or, where the folder `tests` holds no `__init__.py`, from that folder, for a file that stands in it as its basedir (2.77 to 2.79 of `docs/spec/graph.md`); and none for the file itself, a test module or a conftest, or a file of the tests that the file reads by no name drawn here.
fn name(paths: &[String], path: &str, target: &str) -> Option<String> {
    let package = paths.iter().any(|held| held == "tests/__init__.py");
    let test = TESTS.contains(&target) || target.ends_with("conftest.py");
    match target.strip_prefix("tests/") {
        _ if path == target || test => None,
        Some(_) if package => Some(module(target)),
        Some(within) => {
            let stands = path.starts_with("tests/") && !path.starts_with("tests/sub/");
            stands.then(|| module(within))
        }
        None => Some(module(target)),
    }
}

/// Returns the parts of the file at `path` of the codebase of `paths`, drawn by `random`: up to three, each of which loads a file of the codebase by an import statement at import, inside a function, for types alone or by `from … import`, or by a string that a call imports, or imports a module that a package lacks, which loads the package alone, with the headers that they need.
fn parts(random: &mut Random, path: &str, paths: &[String]) -> Vec<Part> {
    let targets: Vec<(&String, String)> = paths
        .iter()
        .filter_map(|target| name(paths, path, target).map(|name| (target, name)))
        .collect();
    let mut parts = Vec::new();
    let mut headers = BTreeSet::new();
    for at in 0..random.below(4) {
        let Some((target, name)) = random.pick(&targets) else {
            continue;
        };
        if target.ends_with("__init__.py") && random.one_in(6) {
            parts.push(Part {
                text: format!("import {name}.gone\n"),
                names: Some(((*target).clone(), By::Lacking)),
            });
            continue;
        }
        let (text, by) = match random.below(5) {
            0 => (format!("import {name}\n"), By::Statement),
            1 => (
                format!("def later_{at}():\n    import {name}\n"),
                By::Statement,
            ),
            2 => {
                headers.insert("from typing import TYPE_CHECKING\n");
                (
                    format!("if TYPE_CHECKING:\n    import {name}\n"),
                    By::Statement,
                )
            }
            3 => match name
                .rsplit_once('.')
                .filter(|_| !target.ends_with("__init__.py"))
            {
                Some((package, last)) => (format!("from {package} import {last}\n"), By::Statement),
                None => (format!("import {name}\n"), By::Statement),
            },
            _ => {
                headers.insert("import importlib\n");
                (format!("importlib.import_module(\"{name}\")\n"), By::Call)
            }
        };
        parts.push(Part {
            text,
            names: Some(((*target).clone(), by)),
        });
    }
    let headers = headers.into_iter().map(|text| Part {
        text: text.to_owned(),
        names: None,
    });
    headers.chain(parts).collect()
}

/// Returns the part of the package's file at `path` of the codebase of `paths`, drawn by `random`, that makes the name of a module in its folder, so that `from … import` of that module may take the name and not load it (2.24 of `docs/spec/graph.md`); none by chance.
fn makes(random: &mut Random, path: &str, paths: &[String]) -> Option<Part> {
    let folder = path.strip_suffix("__init__.py")?;
    let names: Vec<&str> = paths
        .iter()
        .filter_map(|other| other.strip_prefix(folder)?.strip_suffix(".py"))
        .filter(|name| !name.contains('/') && *name != "__init__")
        .collect();
    let name = random.pick(&names).filter(|_| random.one_in(2))?;
    Some(Part {
        text: format!("{name} = None\n"),
        names: None,
    })
}

/// Returns the codebase drawn by `random`, each file with its parts: the source and the tests, every package's `__init__.py` and every other file of the tests there by chance, and a package's file that makes the name of a module in its folder by chance.
fn drawn(random: &mut Random) -> Vec<(String, Vec<Part>)> {
    let always = MODULES.iter().chain(TESTS.iter());
    let mut paths: Vec<String> = always.map(|path| (*path).to_owned()).collect();
    for package in PACKAGES {
        if !random.one_in(4) {
            paths.push(format!("{package}/__init__.py"));
        }
    }
    for files in BESIDE {
        if random.one_in(2) {
            paths.extend(files.iter().map(|path| (*path).to_owned()));
        }
    }
    paths.sort_unstable();
    let mut drawn = |path: &String| {
        let mut parts = parts(random, path, &paths);
        parts.extend(makes(random, path, &paths));
        (path.clone(), parts)
    };
    paths.iter().map(&mut drawn).collect()
}

/// Returns whether the set that `name` names holds the file at `path`, as a selector's path does: the file at it, each file under its folder, or every file for `.`.
fn holds(name: &str, path: &str) -> bool {
    name == "." || path == name || path.starts_with(&format!("{name}/"))
}

/// Returns whether the cut `(from, to)` takes what a part of the file at `path` that names the file `named` loads: where the first set holds the file and the second the file named, save where each stands in both.
fn cuts((from, to): (&str, &str), path: &str, named: &str) -> bool {
    holds(from, path) && holds(to, named) && !(holds(to, path) && holds(from, named))
}

/// Returns `codebase` written again without each part of a file of the first set of `asked` that loads a file of the second by its name, save between two files that each stand in both; and the pairs of files that the import statements so left out joined.
fn rewritten(codebase: &[(String, Vec<Part>)], asked: (&str, &str)) -> Rewritten {
    let mut left_out = BTreeSet::new();
    let mut files = Vec::new();
    for (path, parts) in codebase {
        let mut text = String::new();
        for part in parts {
            match &part.names {
                Some((named, By::Statement)) if cuts(asked, path, named) => {
                    left_out.insert((path.clone(), named.clone()));
                }
                Some((named, By::Call)) if cuts(asked, path, named) => {}
                _ => text.push_str(&part.text),
            }
        }
        files.push((path.clone(), text));
    }
    (files, left_out)
}

/// Returns whether the fall of the cut `asked` on `codebase` is promised exactly: where no file of its first set that loses an import statement imports a module that a package of the same top folder lacks, which may load a package that the statement loads too, so that the cut may take it though the text still loads it (section 7 of `docs/spec/profile.md`).
fn exact(codebase: &[(String, Vec<Part>)], asked: (&str, &str)) -> bool {
    let top = |path: &str| path.split('/').next().unwrap_or_default().to_owned();
    codebase.iter().all(|(path, parts)| {
        let named = parts.iter().filter_map(|part| part.names.as_ref());
        let lost: Vec<String> = named
            .clone()
            .filter(|(named, by)| *by == By::Statement && cuts(asked, path, named))
            .map(|(named, _)| top(named))
            .collect();
        let mut lacking = named.filter(|(_, by)| *by == By::Lacking);
        lacking.all(|(package, _)| !lost.contains(&top(package)))
    })
}

/// Returns `codebase` written whole, each file with its text.
fn whole(codebase: &[(String, Vec<Part>)]) -> Vec<(String, String)> {
    let text = |parts: &[Part]| parts.iter().map(|part| part.text.as_str()).collect();
    codebase
        .iter()
        .map(|(path, parts)| (path.clone(), text(parts)))
        .collect()
}

/// Returns the snapshot of the graph of `files`, each a path and its text, as the engine links it.
fn linked(files: &[(String, String)]) -> Snapshot {
    let written: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let engine = engine(&written, history(&written, &written), MemoryProjects::new());
    let (_, bytes) = engine.snapshot(&Asked::at(FOLDER)).unwrap();
    Snapshot::open(bytes).unwrap()
}

/// Returns the set of `graph`'s files that `name` names, as [`holds`] says.
fn named(graph: &Graph<'_, Head>, name: &str) -> Set<Head> {
    let files = graph
        .files()
        .filter(|file| holds(name, graph.path(*file).unwrap()));
    Set::of_files(files.collect::<Vec<_>>(), [])
}

/// Returns, for each file of `paths`, a change of that file alone, how many tests it can affect on `graph` up to `point` without `cut`.
fn affected(graph: &Graph<'_, Head>, paths: &[String], point: Point, cut: &Cut<Head>) -> Vec<u64> {
    let mut read = Changes::new(graph);
    for path in paths {
        let _ = read.read(std::slice::from_ref(path));
    }
    read.affected((Certainty::Certain, point), cut)
}

/// Returns whether, on a codebase drawn by `random`, what a cut drawn by it takes gives each change the counts of the codebase written again, at both points, it takes no import only where no count moves, and the imports that it takes are the pairs left out; what was asked and found otherwise.
fn told_as_rewritten(random: &mut Random) -> Result<Case, String> {
    let codebase = drawn(random);
    let paths: Vec<String> = codebase.iter().map(|(path, _)| path.clone()).collect();
    let mut names: Vec<String> = FOLDERS.iter().map(|name| (*name).to_owned()).collect();
    names.extend(paths.iter().cloned());
    let loads: Vec<&String> = codebase
        .iter()
        .filter(|(_, parts)| parts.iter().any(|part| part.names.is_some()))
        .map(|(path, _)| path)
        .collect();
    let from = match random.pick(&loads).filter(|_| random.one_in(2)) {
        Some(path) => (*path).clone(),
        None => random.pick(&names).unwrap().clone(),
    };
    let loaded: Vec<&String> = codebase
        .iter()
        .filter(|(path, _)| holds(&from, path))
        .flat_map(|(_, parts)| {
            parts
                .iter()
                .filter_map(|part| Some(&part.names.as_ref()?.0))
        })
        .collect();
    let to = match random.pick(&loaded).filter(|_| random.one_in(2)) {
        Some(file) => (*file).clone(),
        None => random.pick(&names).unwrap().clone(),
    };
    let asked = (from.as_str(), to.as_str());
    let whole = whole(&codebase);
    let (written, left_out) = rewritten(&codebase, asked);
    let (before, after) = (linked(&whole), linked(&written));
    let (before, after): (Graph<'_, Head>, Graph<'_, Head>) =
        (Graph::of(&before), Graph::of(&after));
    let (from, to) = (named(&before, asked.0), named(&before, asked.1));

    let exact = exact(&codebase, asked);
    let mut moved = false;
    for point in [Point::Loaded, Point::AtImport] {
        let cut = taken(&before, &from, &to, point);
        let told = affected(&before, &paths, point, &cut);
        let counted = affected(&after, &paths, point, &Cut::of([]));
        moved |= told != affected(&before, &paths, point, &Cut::of([]));
        let within = told
            .iter()
            .zip(&counted)
            .all(|(told, counted)| told <= counted);
        if !within || exact && told != counted {
            return Err(format!(
                "{point:?} of --cut {} --to {}: {told:?}, written again {counted:?}, on {whole:?}",
                asked.0, asked.1
            ));
        }
    }
    let imports = imports_taken(&before, &from, &to);
    if imports == 0 && moved {
        return Err(format!(
            "no import taken, yet a count moved: --cut {} --to {} on {whole:?}",
            asked.0, asked.1
        ));
    }
    if usize::try_from(imports).unwrap() != left_out.len() {
        return Err(format!(
            "{imports} imports taken, {left_out:?} left out, on {whole:?}"
        ));
    }
    Ok(Case {
        met: true,
        could_fail: moved,
    })
}

/// Each change counts, without what a cut takes, the tests that it counts on the codebase written again without the statements and strings that the cut names; the imports taken are the pairs of those statements, and none only where no count moves.
///
/// Scenario: over the seeds 0 to 999, a codebase is drawn of a package `app` of five modules under four packages, each holding its `__init__.py` by chance, and `tests`, of three test modules, with its `__init__.py`, its conftests, its helpers and its package `kit` each there by chance, and each package's file making the name of a module in its folder by chance; each file loads up to three files, by an import statement at import, inside a function, for types alone or by `from … import`, or by a string that `importlib` imports, or imports a module that a package lacks; a file of `tests` by its name from that folder where it holds no `__init__.py`, as its basedir gives it. A cut is drawn from one of the folders and files, half of the time a file that loads one, to another, half of the time a file that a file of the first loads. The codebase and the codebase written again without each statement and string of a file of the first set that names a file of the second, save between two files that each stand in both, are linked; each file is a change.
///
/// Expected behavior:
/// - up to `loaded` and up to `at-import`, each change counts without the cut no more than it counts on the codebase written again, and as many where no file of the first set that loses a statement imports a module that a package of the same top folder lacks;
/// - the cut takes no import only where every change counts as many tests with it as without it, at both points, and as many imports as the pairs of files that the statements left out joined;
/// - the outcome holds, so that one cut in ten or more moves a count.
#[test]
fn each_change_counts_without_the_cut_what_the_codebase_written_again_counts() {
    let outcome = check(0..1000, told_as_rewritten);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}
