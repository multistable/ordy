// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one import gives over the orders that count, and how its file keeps it: on each way, the file that it names, the files loaded on the way and what it writes where it fails; and, over the ways, each edge as certain or possible and what the statement writes (2.21, 2.22, 2.26, 2.27, 2.57 and 2.58 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use super::lookup::{Path, Stands};
use super::order::Group;
use super::pytest::BASEDIR;
use super::read::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::statement::{Asked, Statement};
use super::walk::Way;
use crate::build::Takes;
use crate::edge::{Certainty, Loads, Means};
use crate::graph::{Declared, Fails};
use crate::name::{first_part, is_dotted, is_missing_name};
use facts::Raised;

/// What one import gives over the orders that count: each edge by the
/// file that it goes to, its label and its certainty; each external
/// package that it names; and each missing import that it writes.
#[derive(Debug, Default)]
pub(super) struct Folded {
    /// The edges, each by its target's place in the codebase's list.
    pub(super) edges: Vec<(usize, &'static str, Certainty)>,
    /// The external packages, each by its dotted name.
    pub(super) external: Vec<String>,
    /// The missing imports, each by its name.
    pub(super) missing: Vec<String>,
    /// Whether a basedir that the file is read through, its own or another,
    /// holds the first part of the name and no reading gives the whole of
    /// it, whether or not a missing import is written, which is named from
    /// the roots (2.79, 2.80).
    pub(super) short: bool,
    /// Whether some way looks the missing part up in a module (2.61).
    pub(super) in_a_module: bool,
    /// The class that the statement's failure raises: a plain
    /// `ImportError` where it raises one on some way (2.60).
    pub(super) raised: Raised,
    /// The files loaded on the way of each way on which the statement
    /// writes its missing import, each once (2.22, 2.62).
    pub(super) on_the_way: Vec<usize>,
    /// Where the file of its missing part would stand, on each way on which
    /// the statement writes its missing import, each once: the path of the
    /// part in each folder in which it is looked up (2.68, 2.90).
    pub(super) would_be: Vec<String>,
}

/// A missing import of one statement, given to the builder once every
/// file is read, so that whether a file on its way reaches one that
/// installs names is known (2.62): its file's place, its name, its hop
/// word, its line, how it fails as far as the statement says, and the
/// files loaded on its way.
pub(super) struct Pending {
    /// The place of the file whose statement writes it.
    pub(super) file: usize,
    /// Its name.
    pub(super) name: String,
    /// Its hop word.
    pub(super) loads: Loads,
    /// The line on which the statement starts.
    pub(super) line: Option<NonZeroU32>,
    /// How it fails, as far as the statement says.
    pub(super) fails: Fails,
    /// The files loaded on its way.
    pub(super) on_the_way: Vec<usize>,
    /// Where the file of its missing part would stand: the path of the part
    /// in each folder in which it is looked up.
    pub(super) would_be: Vec<String>,
}

/// What a statement that fails writes on one way (2.26, 2.27).
enum Writes {
    /// A missing import.
    Missing,
    /// An edge into an external package, by the package's name.
    External(String),
}

/// What one import gives on one way (2.54).
struct Gave {
    /// The file that the statement names there, where it names one.
    named: Option<usize>,
    /// Whether every order of the way surely loads the file named (2.24).
    sure: bool,
    /// What the statement writes, where it fails there.
    writes: Option<Writes>,
}

/// What the files of a codebase are asked while an import is folded.
pub(super) struct Asks<'asks> {
    /// Whether a file may make a name at its top level, where no module
    /// of that name is named (2.21).
    pub(super) may_make: &'asks dyn Fn(usize, &str) -> bool,
    /// Whether, on some order of a group, the first file makes the name
    /// at its top level without loading the second file (2.24, 2.52).
    pub(super) unsure: &'asks mut dyn FnMut(usize, &str, usize, Group) -> bool,
    /// Where the file of a missing part would stand in the places of a
    /// path: the path of the part in each folder in which it is looked up
    /// (2.68, 2.90).
    pub(super) would_be: &'asks dyn Fn(&Path, &str) -> Vec<String>,
}

/// Returns what the import of `asked` names and writes on `way`, a way
/// of the name that it is looked up by (2.21, 2.26, 2.27). A name that
/// gives a file names it; `from a.b import c` whose name gives nothing
/// at `c` alone names the file of `a.b`, save where the failure is open
/// and that file does not make the name, in the sense in which 2.24
/// says that a file makes one, which is then an external package's; a
/// statement that fails closed names no file and writes a missing import,
/// each file on the way loaded on the way; and one that fails open, or
/// whose first part gives nothing, names an external package.
fn on_a_way(
    way: &Way,
    asked: &Asked<'_>,
    may_make: &dyn Fn(usize, &str) -> bool,
) -> (Option<usize>, Option<Writes>) {
    let Some(taken) = way.lacks else {
        return (way.gives(), None);
    };
    let parts = asked.name.split('.').count();
    if let (Some(name), Some(binder)) = (asked.from, way.file())
        && taken + 1 == parts
        && (!way.open || may_make(binder, name))
    {
        return (Some(binder), None);
    }
    let first = taken > 0 || asked.name.split('.').next() == Some("");
    let writes = if !first {
        Writes::External(first_part(&asked.name).to_owned())
    } else if way.open && taken > 0 {
        let lacking: Vec<&str> = asked.name.split('.').take(taken + 1).collect();
        Writes::External(lacking.join("."))
    } else {
        Writes::Missing
    };
    (None, Some(writes))
}

/// Returns the file that the import of `asked` names on `way`, by an
/// import statement (2.21, 2.27); none where it names no file.
pub(super) fn named(
    way: &Way,
    asked: &Asked<'_>,
    may_make: &dyn Fn(usize, &str) -> bool,
) -> Option<usize> {
    on_a_way(way, asked, may_make).0
}

/// Returns what the import of `asked` gives on `way`, where `module` is
/// the file that the way gives for the name less its last part (2.52).
/// The edge of `from a.b import c` to the file of `a.b.c` is not sure
/// where, on some order of the way, the file of `a.b` makes `c` and
/// does not load `a.b.c` (2.24).
fn gave(way: &Way, module: Option<usize>, asked: &Asked<'_>, asks: &mut Asks<'_>) -> Gave {
    let (named, writes) = on_a_way(way, asked, asks.may_make);
    let unsure = match (asked.from, way.gives(), module) {
        (Some(name), Some(target), Some(binder)) => (asks.unsure)(binder, name, target, way.group),
        _ => false,
    };
    Gave {
        named,
        sure: !unsure,
        writes,
    }
}

/// Returns what the import of `asked` gives over `ways`, each way of the
/// name that it is looked up by on the orders that count (2.56 to 2.58):
/// an edge by an import statement to each file that a way names, and by
/// a parent package to each other file that a way loads; each certain
/// where every way surely loads its file, and possible otherwise. A
/// statement that fails on every way names each external package that
/// one of them names, or, where none names any, writes its missing
/// import; one that fails on some of them alone writes neither.
pub(super) fn folded<'ways>(
    ways: impl Iterator<Item = (Option<usize>, &'ways Way)>,
    asked: &Asked<'_>,
    asks: &mut Asks<'_>,
) -> Folded {
    let mut loaded: BTreeSet<(usize, &'static str)> = BTreeSet::new();
    let mut sure: Option<Vec<usize>> = None;
    let mut fails = true;
    let (mut external, mut missing) = (BTreeSet::new(), false);
    let mut in_a_module = false;
    let mut raised = Raised::ModuleNotFoundError;
    let mut on_the_way: BTreeSet<usize> = BTreeSet::new();
    let mut would_be: BTreeSet<String> = BTreeSet::new();
    for (module, way) in ways {
        let gave = gave(way, module, asked, asks);
        // The file named is the file of one prefix, and of the others a
        // package on the way: where a shorter prefix gives it too, it is
        // loaded on the way as well.
        let mut its_own = gave.named;
        let every = way.every.files();
        for file in every.iter().chain(way.some.iter()) {
            if its_own == Some(*file) {
                its_own = None;
            } else {
                loaded.insert((*file, PARENT_PACKAGE));
            }
        }
        loaded.extend(gave.named.map(|file| (file, IMPORT_STATEMENT)));
        let unsure = gave.named.filter(|_| !gave.sure);
        let twice = |file: usize| every.iter().filter(|met| **met == file).count() > 1;
        let surely = |file: &usize| way.loads(*file) && (Some(*file) != unsure || twice(*file));
        sure = Some(match sure {
            None => every.iter().copied().filter(surely).collect(),
            Some(so_far) => so_far.into_iter().filter(surely).collect(),
        });
        match gave.writes {
            None => fails = false,
            Some(Writes::Missing) => {
                missing = true;
                in_a_module |= matches!(way.part, Some(Stands::Module(_)));
                raised = raised.max(raises(way, asked));
                on_the_way.extend(every.iter().chain(way.some.iter()).copied());
                if let Some(taken) = way.lacks {
                    let part = asked.name.split('.').nth(taken).unwrap_or_default();
                    would_be.extend((asks.would_be)(&way.path, part));
                }
            }
            Some(Writes::External(package)) => {
                external.insert(package);
            }
        }
    }
    let sure = sure.unwrap_or_default();
    let certainty = |file: usize| {
        if sure.contains(&file) {
            Certainty::Certain
        } else {
            Certainty::Possible
        }
    };
    let edge = |(file, label): (usize, &'static str)| (file, label, certainty(file));
    let writes_missing = fails && missing && external.is_empty();
    Folded {
        edges: loaded.into_iter().map(edge).collect(),
        external: external.into_iter().filter(|_| fails).collect(),
        missing: std::iter::once(asked.name.clone())
            .filter(|_| writes_missing)
            .collect(),
        short: false,
        in_a_module: writes_missing && in_a_module,
        raised,
        on_the_way: on_the_way.into_iter().filter(|_| writes_missing).collect(),
        would_be: would_be.into_iter().filter(|_| writes_missing).collect(),
    }
}

/// Returns the class that Python raises where the import of `asked` fails
/// closed on `way` (2.60): a plain `ImportError` for a relative name that
/// goes beyond the top of its package, which the graph keeps with its dots
/// in front, and for `from a.b import c` where `a.b` is found and lacks
/// `c`; `ModuleNotFoundError` where a module that the statement asks for is
/// found nowhere.
fn raises(way: &Way, asked: &Asked<'_>) -> Raised {
    let parts = asked.name.split('.').count();
    let beyond = asked.name.starts_with('.');
    let lacks_the_name = asked.from.is_some() && way.lacks.is_some_and(|taken| taken + 1 == parts);
    if beyond || lacks_the_name {
        Raised::ImportError
    } else {
        Raised::ModuleNotFoundError
    }
}

/// The edges that go from one file, each once: by the file that it goes
/// to, its hop word and its label, with how it is kept, as certain where
/// a statement gives it as certain, and with the least line of the
/// statements that give it as it is kept (2.3, 2.32).
pub(super) type Edges = BTreeMap<(usize, Loads, &'static str), Kept>;

/// How an edge is kept while its file is read: how sure, and the line of
/// the first statement that gives it so.
pub(super) type Kept = (Certainty, Option<NonZeroU32>);

impl Folded {
    /// Makes this what a statement gives through the basedir that decides
    /// its first part, `roots` being what it gives on the roots alone
    /// (2.79): each edge by [`BASEDIR`], with its certainty, and no
    /// external package; the roots' edges beside them, each by its own
    /// mechanism and possible, since a whole run may have loaded the
    /// roots' module first; and, where this gives no file for the whole
    /// name and no other basedir does, whose readings that give one are
    /// `others`, the missing import that the roots write, as they write
    /// it, a missing import being named from the roots (2.27), and else
    /// none: roots that give a file for the whole name write none.
    pub(super) fn through_a_basedir(&mut self, roots: Self, others: &[Self]) {
        for edge in &mut self.edges {
            edge.1 = BASEDIR;
        }
        self.external.clear();
        let fails = !self.missing.is_empty() && others.is_empty();
        let reached: BTreeSet<usize> = self.edges.iter().map(|edge| edge.0).collect();
        let beside = roots
            .edges
            .into_iter()
            .filter(|edge| !reached.contains(&edge.0));
        let beside = beside.map(|(file, label, _)| (file, label, Certainty::Possible));
        self.edges.extend(beside);
        if fails {
            self.missing = roots.missing;
            self.in_a_module = roots.in_a_module;
            self.raised = roots.raised;
            self.on_the_way = roots.on_the_way;
            self.would_be = roots.would_be;
        } else {
            self.missing.clear();
        }
    }

    /// Whether this names a file for the whole name that its statement
    /// asks, with no external package and no missing import: where
    /// Python's import of it finds every part (2.80).
    pub(super) fn names_a_file(&self) -> bool {
        let named = self.edges.iter().any(|edge| edge.1 == IMPORT_STATEMENT);
        named && self.external.is_empty() && self.missing.is_empty()
    }

    /// Whether this gives the whole name, a module or a folder, with no
    /// external package and no missing import.
    pub(super) fn is_whole(&self) -> bool {
        self.external.is_empty() && self.missing.is_empty()
    }

    /// Whether the codebase holds the first part of the name and lacks a
    /// later one, on some reading: one that writes a missing import, one
    /// whose folder with no `__init__.py` something outside the codebase
    /// may add to, so that it names an external package by more than its
    /// first part, or one through a basedir, the file's own or another. A
    /// declaration that lists such a name settles no call (2.86).
    pub(super) fn falls_short(&self) -> bool {
        let of_a_folder = self.external.iter().any(|name| name.contains('.'));
        self.short || of_a_folder || !self.missing.is_empty()
    }

    /// Takes in each edge that `also`, a reading through a basedir that
    /// does not decide, gives, by [`BASEDIR`] and possible, to a file that
    /// this reading gives no edge to already (2.80); its external packages
    /// and missing imports are not taken.
    pub(super) fn possibly(&mut self, also: Self) {
        let reached: BTreeSet<usize> = self.edges.iter().map(|edge| edge.0).collect();
        let possible = also
            .edges
            .into_iter()
            .filter(|edge| !reached.contains(&edge.0));
        let possible = possible.map(|(file, ..)| (file, BASEDIR, Certainty::Possible));
        self.edges.extend(possible);
    }

    /// Gives `builder` what `statement`, written in the file `from`, was
    /// folded into beside its edges, each with the line on which the
    /// statement starts (2.30 and 2.31 of `docs/spec/graph.md`), and each
    /// statement that names an external package or writes a missing
    /// import, to be counted; and keeps its edges among `edges`, those of
    /// its file, save one to the file itself (2.25), for [`put_edges`] to give
    /// once the file's statements are all read. `from` is the file's path
    /// and its place. An external package or a missing import whose name
    /// has an empty part is not given, and the statement is not counted
    /// for it: the grammar refuses a statement that writes such a name, as
    /// `import a.b.` or `from .a..b import c`, and reads what it can of it,
    /// so that a file that is not admitted may hold one (2.27).
    pub(super) fn put(
        &self,
        builder: &mut impl Takes,
        (edges, pending): (&mut Edges, &mut Vec<Pending>),
        from: (&str, usize),
        statement: &Statement<'_>,
    ) {
        let (path, place) = from;
        let line = NonZeroU32::new(statement.at.0);
        for package in self.external.iter().filter(|name| is_dotted(name)) {
            builder.external(path, package, (statement.loads, Means::Statement), line);
            builder.statement_entering(path, package, statement.at);
        }
        let [not_found, plain] = statement.caught;
        let fails = Fails {
            caught: match self.raised {
                Raised::ModuleNotFoundError => not_found,
                Raised::ImportError => plain,
            },
            in_a_module: self.in_a_module,
            raised: self.raised,
            installed: false,
            declared: Declared::Nothing,
            certainty: Certainty::Certain,
        };
        for name in self.missing.iter().filter(|name| is_missing_name(name)) {
            pending.push(Pending {
                file: place,
                name: name.clone(),
                loads: statement.loads,
                line,
                fails,
                on_the_way: self.on_the_way.clone(),
                would_be: self.would_be.clone(),
            });
            builder.statement_missing(path, statement.at);
        }
        for (target, mechanism, certainty) in self.edges.iter().filter(|edge| edge.0 != place) {
            let key = (*target, statement.loads, *mechanism);
            keep(edges, key, (*certainty, line));
        }
    }
}

/// Keeps among `edges` the edge `key`, given as `given`: an edge given
/// twice is one edge, kept as certain where it is given as certain, with
/// the least line of the givings so kept (2.3, 2.32).
pub(super) fn keep(edges: &mut Edges, key: (usize, Loads, &'static str), given: Kept) {
    let kept = edges.entry(key).or_insert(given);
    // A certain giving stands before a possible one, and of one
    // certainty the least line, a line before none.
    let rank = |(certainty, line): Kept| (certainty, crate::line::rank(crate::line::word(line)));
    if rank(given) < rank(*kept) {
        *kept = given;
    }
}

/// Gives `builder` the edges of one file, `edges`, which go from the file at
/// `from`, in groups: those of one hop word, one label, one certainty and
/// one line are one group, into the files at their targets' paths, which
/// `path` gives by their places. So the builder is given each edge of a file
/// once, and each of the file's edge rows as one group.
pub(super) fn put_edges<'paths>(
    builder: &mut impl Takes,
    from: &str,
    edges: Edges,
    path: &dyn Fn(usize) -> Option<&'paths str>,
) {
    let mut grouped: Vec<(Loads, &'static str, Kept, usize)> = edges
        .into_iter()
        .map(|((target, loads, mechanism), kept)| (loads, mechanism, kept, target))
        .collect();
    grouped.sort_unstable();
    let mut to: Vec<&str> = Vec::new();
    for group in grouped.chunk_by(|one, next| (one.0, one.1, one.2) == (next.0, next.1, next.2)) {
        let Some((loads, mechanism, (certainty, line), _)) = group.first() else {
            continue;
        };
        to.clear();
        to.extend(group.iter().filter_map(|edge| path(edge.3)));
        builder.edges(from, &to, *certainty, *loads, mechanism, *line);
    }
}
