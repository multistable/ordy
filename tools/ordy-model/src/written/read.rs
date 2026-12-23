// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written read into its edges, the edges into its external packages, and each file's missing imports, each with the line that it keeps, each missing import with how it fails, and the names that several files bear: each import read on every order of the roots that counts, and the outcomes folded (2.21 to 2.27, 2.29 to 2.35, 2.53 and 2.56 to 2.68 of `docs/spec/graph.md`).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use crate::graph::{Certainty, Edge, External, File, IMPORT_STATEMENT, Loads, Means};

use super::borne::{Borne, borne};
use super::certainty::certainty;
use super::codebase::{Codebase, Import, Imported, Raised};
use super::lookup::{Given, Lookup, Reading, Walker};

mod missing;

pub use missing::{Fails, Missing, Writing};

/// The label of an edge to a package that Python loads on the way to the
/// module that a statement names (2.13, 2.22).
pub const PARENT_PACKAGE: &str = "parent package";

/// Which statement of its file writes an import, as a reading tells the
/// statements of one file apart (2.18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Statement {
    /// The statement that the caller numbered so: the imports of one file
    /// that share a number are one statement's.
    Numbered(NonZeroU32),
    /// A statement of its own, which the caller did not number: the
    /// import's place among those of its file that have no number, in the
    /// order of the imports themselves, counted from 0.
    Alone(usize),
}

/// A statement of a file that names an external package: one for each
/// statement and each package that it names, kept so that the
/// statements that name a package can be counted (2.26).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entering {
    /// The file whose statement names the package.
    pub file: File,
    /// The package's name, as [`External`] keeps it.
    pub package: String,
    /// The statement's number in its file, where the caller gives one
    /// (2.18).
    pub statement: Statement,
}

/// A codebase as read: what a codebase as written is read into (2.21 to
/// 2.27), and the line that each thing read keeps (2.29 to 2.35).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AsRead {
    /// The edges between files, each once, in their order: each certain,
    /// save the one that 2.24 gives as possible and those to a file that
    /// some order that counts does not load (2.57).
    pub edges: Vec<Edge>,
    /// The edges into external packages.
    pub external: BTreeSet<External>,
    /// The statements that name an external package, each with the
    /// package.
    pub entering: BTreeSet<Entering>,
    /// Each file's missing imports.
    pub missing: BTreeSet<Missing>,
    /// The statements that write a missing import, each with its name.
    pub writing: BTreeSet<Writing>,
    /// The line that each edge between files keeps, by the edge as it is
    /// kept: the line of the first statement that gives it so (2.32).
    /// Every edge of the reading has an entry (2.33).
    pub lines: BTreeMap<Edge, NonZeroU32>,
    /// The line that each edge into an external package keeps: the least
    /// line of the statements that give it (2.32).
    pub external_lines: BTreeMap<External, NonZeroU32>,
    /// The line that each missing import keeps: the least line of the
    /// statements that write it and are not caught, or, where each is
    /// caught, of them all (2.35).
    pub missing_lines: BTreeMap<Missing, NonZeroU32>,
    /// How each missing import fails (2.60, 2.61). Every missing import
    /// of the reading has an entry.
    pub missing_fails: BTreeMap<Missing, Fails>,
    /// Each dotted name that several files bear, with those files and
    /// with which way it is (2.53).
    pub borne: BTreeMap<String, Borne>,
    /// Each missing import whose file would stand at an ignored path, with
    /// the least such path (2.68).
    pub ignored_at: BTreeMap<Missing, String>,
}

/// How an edge between files is kept while a codebase is read: how sure,
/// and the line of the first statement that gives it so (2.3, 2.32).
type Kept = (Certainty, NonZeroU32);

/// Returns how an edge that is `kept` so, and `given` once more, is kept
/// (2.3, 2.32): as certain where either gives it as certain, with the
/// earliest line of the statements that give it as it is kept. So the line
/// of a statement that gives the edge as possible is never the line of an
/// edge kept as certain.
fn first(kept: Kept, given: Kept) -> Kept {
    match kept.0.cmp(&given.0) {
        Ordering::Less => kept,
        Ordering::Greater => given,
        Ordering::Equal => (kept.0, kept.1.min(given.1)),
    }
}

/// Keeps `line` as the line of `kept` in `lines`, unless an earlier one is
/// kept there.
fn keep_line<K: Ord>(lines: &mut BTreeMap<K, NonZeroU32>, kept: K, line: NonZeroU32) {
    lines
        .entry(kept)
        .and_modify(|held| *held = (*held).min(line))
        .or_insert(line);
}

/// How a statement fails at one missing import over its outcomes: looked up
/// in a module on one of them, the class raised, the files loaded on the
/// ways, and the ignored paths at which the file of its missing part would
/// stand, in their order.
type Failing = (bool, Raised, BTreeSet<File>, BTreeSet<String>);

/// What a statement that fails writes on one order (2.26, 2.27).
enum Writes {
    /// A missing import, by its name, whether the part that gives nothing
    /// is looked up in a module (2.61), the class that the failure raises
    /// (2.60), the files loaded on the way (2.62), and the paths at which
    /// the file of that part would stand (2.68).
    Missing(String, bool, Raised, Vec<File>, Vec<String>),
    /// An edge into an external package, by the package's name.
    External(String),
}

/// What one outcome of an import gives (2.54): the files that it loads,
/// each with the label of its edge and with how sure the outcome's
/// orders are of it (2.24), and what the statement writes there, where
/// it fails.
struct Gave<'r> {
    /// The files loaded.
    loaded: Vec<(&'r File, &'static str, Certainty)>,
    /// What the statement writes.
    writes: Option<Writes>,
}

/// Returns what `imported` gives on the outcome `reading` (2.21, 2.22,
/// 2.26, 2.27): an edge by an import statement to the file that it
/// names, and an edge by a parent package to each file on the way; a
/// statement that fails closed names no file and writes a missing
/// import, and one that fails open, or whose first part gives nothing,
/// names an external package.
fn gave<'r>(walker: &Walker<'_>, imported: &Imported, reading: &'r Reading) -> Gave<'r> {
    let looked = &reading.looked;
    let mut loaded = Vec::new();
    let writes = match (&looked.gives, &looked.outside) {
        (Given::File(target), _) => {
            let sure = certainty(walker, imported, reading, target);
            loaded.push((target, IMPORT_STATEMENT, sure));
            None
        }
        (Given::Package, _) => None,
        (Given::Nothing, Some(package)) => Some(Writes::External(package.clone())),
        (Given::Nothing, None) if looked.first => {
            let parts = reading.name.split('.').count();
            let lacks_the_name =
                reading.ends_with_the_imported && looked.lacking.is_some_and(|at| at + 1 == parts);
            let raised = if lacks_the_name {
                Raised::ImportError
            } else {
                Raised::ModuleNotFoundError
            };
            Some(Writes::Missing(
                reading.name.clone(),
                looked.in_a_module,
                raised,
                looked.on_the_way.clone(),
                reading.would_be.clone(),
            ))
        }
        (Given::Nothing, None) => {
            let root = reading.name.split('.').next().unwrap_or_default();
            Some(Writes::External(root.to_owned()))
        }
    };
    let on_the_way = looked.on_the_way.iter();
    loaded.extend(on_the_way.map(|target| (target, PARENT_PACKAGE, Certainty::Certain)));
    Gave { loaded, writes }
}

impl AsRead {
    /// Keeps the missing import `name` that `import`, written in `file` as
    /// `statement`, writes (2.27): once for its file, its name and its hop
    /// word, with the least line of the statements that write it and are
    /// not caught, or, where each is caught, of them all (2.35), as caught
    /// where each of them is (2.60), as looked up in a module where one of
    /// them is (2.61), each statement failing as `fails` says, and the
    /// statement beside it. Whether it is installed is kept once every
    /// import is read (2.62).
    fn write(
        &mut self,
        (file, import, statement): (&File, &Import, Statement),
        name: String,
        fails: Fails,
    ) {
        self.writing.insert(Writing {
            file: file.clone(),
            name: name.clone(),
            statement,
        });
        let missing = Missing {
            file: file.clone(),
            name,
            loads: import.loads,
        };
        match self.missing_fails.get(&missing).map(|held| held.caught) {
            Some(true) if !fails.caught => {
                self.missing_lines.insert(missing.clone(), import.line);
            }
            Some(false) if fails.caught => {}
            _ => keep_line(&mut self.missing_lines, missing.clone(), import.line),
        }
        self.missing_fails
            .entry(missing.clone())
            .and_modify(|held| {
                held.caught &= fails.caught;
                held.in_a_module |= fails.in_a_module;
                held.raised = held.raised.max(fails.raised);
                held.installed |= fails.installed;
                held.certainty = held.certainty.max(fails.certainty);
            })
            .or_insert(fails);
        self.missing.insert(missing);
    }

    /// Keeps what `import`, written in `file` as `statement`, writes where
    /// it fails on every outcome `gave` (2.58): each external package that
    /// one outcome names, or, where none names any, its missing imports,
    /// each with the files loaded on its way kept in `on_the_way` (2.62).
    fn fail(
        &mut self,
        (file, import, statement): (&File, &Import, Statement),
        gave: &[Gave<'_>],
        on_the_way: &mut BTreeMap<Missing, BTreeSet<File>>,
        ignored: &dyn Fn(&str) -> bool,
    ) {
        let mut external = BTreeSet::new();
        let mut missing: BTreeMap<String, Failing> = BTreeMap::new();
        for writes in gave.iter().filter_map(|one| one.writes.as_ref()) {
            match writes {
                Writes::External(package) => {
                    external.insert(package.clone());
                }
                Writes::Missing(name, in_a_module, raised, loaded, would_be) => {
                    let held = missing.entry(name.clone()).or_default();
                    held.0 |= *in_a_module;
                    held.1 = held.1.max(*raised);
                    held.2.extend(loaded.iter().cloned());
                    held.3
                        .extend(would_be.iter().filter(|at| ignored(at)).cloned());
                }
            }
        }
        for package in &external {
            self.enter(file, import, statement, package.clone());
        }
        for (name, (in_a_module, raised, loaded, at)) in
            missing.into_iter().filter(|_| external.is_empty())
        {
            let fails = Fails {
                caught: import.caught.covers(raised),
                in_a_module,
                raised,
                installed: false,
                certainty: if at.is_empty() {
                    Certainty::Certain
                } else {
                    Certainty::Possible
                },
            };
            let written = Missing {
                file: file.clone(),
                name: name.clone(),
                loads: import.loads,
            };
            if let Some(least) = at.first() {
                self.ignored_at
                    .entry(written.clone())
                    .and_modify(|held| *held = held.clone().min(least.clone()))
                    .or_insert_with(|| least.clone());
            }
            on_the_way.entry(written).or_default().extend(loaded);
            self.write((file, import, statement), name, fails);
        }
    }

    /// Keeps the edge from `file` into the external package `package`,
    /// which `import`, written as `statement`, names (2.26): once for its
    /// hop word, with the least line of the statements that give it (2.31,
    /// 2.32), and the statement beside it.
    fn enter(&mut self, file: &File, import: &Import, statement: Statement, package: String) {
        self.entering.insert(Entering {
            file: file.clone(),
            package: package.clone(),
            statement,
        });
        let external = External {
            file: file.clone(),
            package,
            loads: import.loads,
            means: Means::Statement,
        };
        keep_line(&mut self.external_lines, external.clone(), import.line);
        self.external.insert(external);
    }

    /// Returns the external packages of the reading, each a node, by its
    /// name (2.26).
    #[must_use]
    pub fn packages(&self) -> BTreeSet<String> {
        self.external
            .iter()
            .map(|edge| edge.package.clone())
            .collect()
    }
}

/// The edges between files in their order, and the line that each keeps.
type Listed = (Vec<Edge>, BTreeMap<Edge, NonZeroU32>);

/// Returns the edges that `read` keeps, each with its certainty, as a list
/// in their order, and beside them the line that each keeps.
fn listed(edges: BTreeMap<(&File, File, Loads, &str), Kept>) -> Listed {
    let mut lines = BTreeMap::new();
    let mut edges: Vec<Edge> = edges
        .into_iter()
        .map(|((from, to, loads, mechanism), (certainty, line))| {
            let edge = Edge::known(from, &to, certainty, loads, mechanism);
            keep_line(&mut lines, edge.clone(), line);
            edge
        })
        .collect();
    edges.sort();
    (edges, lines)
}

/// Returns which statement of its file writes each import of `codebase`,
/// in the order of its imports (2.18): the one that the caller numbered,
/// or a statement of its own, told by the import's place among those of
/// its file that have no number, in the order of the imports themselves.
/// So two imports that no caller numbered are two statements, in whatever
/// order they are given.
fn statements(codebase: &Codebase) -> Vec<Statement> {
    let mut told: Vec<Statement> = codebase
        .imports
        .iter()
        .map(|(_, import)| {
            import
                .statement
                .map_or(Statement::Alone(0), Statement::Numbered)
        })
        .collect();
    let mut alone: Vec<(&File, &Import, usize)> = codebase
        .imports
        .iter()
        .enumerate()
        .filter(|(_, (_, import))| import.statement.is_none())
        .map(|(at, (file, import))| (file, import, at))
        .collect();
    alone.sort();
    let mut last: Option<(&File, usize)> = None;
    for (file, _, at) in alone {
        let place = match last {
            Some((held, place)) if held == file => place + 1,
            _ => 0,
        };
        last = Some((file, place));
        if let Some(statement) = told.get_mut(at) {
            *statement = Statement::Alone(place);
        }
    }
    told
}

/// Returns `codebase` read into its edges (2.21 to 2.25), the edges into
/// its external packages (2.26) and each file's missing imports (2.27),
/// each with the line that it keeps (2.29 to 2.35), and the names that
/// several files bear (2.53).
/// Each import is read on every order of the roots that is allowed for
/// its name (2.36) and counts for its file (2.56), and gives each edge
/// that one of those orders gives: by an import statement to the file
/// that it names there, and by a parent package to each file on the way;
/// no edge goes from a file to itself (2.25). An edge is certain where
/// every such order loads its file, and is sure of it (2.24), and
/// possible otherwise (2.57); and an edge read once as certain and once
/// as possible is certain (2.3). A statement that fails on every such
/// order names each external package that one of them names, or, where
/// none names any, writes its missing import; one that fails on some of
/// them alone writes neither (2.58).
/// Each edge keeps the line of the first statement that gives it as it is
/// kept (2.32), and every import has a line, so every edge read keeps one
/// (2.33).
#[must_use]
pub fn read(codebase: &Codebase) -> AsRead {
    read_ignoring(codebase, &|_| false)
}

/// Returns `codebase` as read, as [`read`] gives it, where `ignored` says
/// whether the repository's own ignore rules ignore a path: each missing
/// import whose missing part's file would stand at such a path, on an
/// order that counts for a statement that writes it, fails as ignored
/// there, with the least such path kept (2.68).
#[must_use]
pub fn read_ignoring(codebase: &Codebase, ignored: &dyn Fn(&str) -> bool) -> AsRead {
    let mut edges: BTreeMap<(&File, File, Loads, &str), Kept> = BTreeMap::new();
    let mut read = AsRead::default();
    let mut lookups: BTreeMap<&File, Lookup<'_>> = BTreeMap::new();
    let mut on_the_way: BTreeMap<Missing, BTreeSet<File>> = BTreeMap::new();
    let statements = statements(codebase);
    for ((file, import), statement) in codebase.imports.iter().zip(statements) {
        let lookup = lookups
            .entry(file)
            .or_insert_with(|| Lookup::of(file, codebase));
        let on_each = match lookup.read(&import.imported) {
            Ok(on_each) => on_each,
            Err(written) => {
                let fails = Fails {
                    caught: import.caught.covers(Raised::ImportError),
                    in_a_module: false,
                    raised: Raised::ImportError,
                    installed: false,
                    certainty: Certainty::Certain,
                };
                read.write((file, import, statement), written, fails);
                continue;
            }
        };
        let walker = lookup.walker(&on_each.allowed);
        let outcomes = on_each.readings.iter();
        let gave: Vec<Gave<'_>> = outcomes
            .map(|reading| gave(&walker, &import.imported, reading))
            .collect();
        let sure = |target: &File| {
            let loads = |(to, _, sure): &(&File, &str, Certainty)| {
                *to == target && *sure == Certainty::Certain
            };
            gave.iter().all(|one| one.loaded.iter().any(loads))
        };
        for (target, mechanism, _) in gave.iter().flat_map(|one| &one.loaded) {
            if *target == file {
                continue;
            }
            let certainty = if sure(target) {
                Certainty::Certain
            } else {
                Certainty::Possible
            };
            let given = (certainty, import.line);
            edges
                .entry((file, (*target).clone(), import.loads, *mechanism))
                .and_modify(|kept| *kept = first(*kept, given))
                .or_insert(given);
        }
        if gave.iter().all(|one| one.writes.is_some()) {
            read.fail((file, import, statement), &gave, &mut on_the_way, ignored);
        }
    }
    let at_import: Vec<(&File, &File)> = edges
        .keys()
        .filter(|(_, _, loads, _)| *loads == Loads::AtImport)
        .map(|(from, to, _, _)| (*from, to))
        .collect();
    let tainted = codebase.tainted(&at_import);
    for (missing, loaded) in on_the_way {
        if let Some(fails) = read.missing_fails.get_mut(&missing) {
            fails.installed |= loaded.iter().any(|file| tainted.contains(file));
        }
    }
    (read.edges, read.lines) = listed(edges);
    read.borne = borne(codebase);
    read
}
