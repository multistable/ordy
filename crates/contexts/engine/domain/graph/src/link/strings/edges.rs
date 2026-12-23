// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of each file's strings, calls that name modules, programs and declarations, given to a builder, with the names that its declarations list that name nothing and the calls whose names it does not work out (2.69 to 2.76, 2.82 and 2.83 to 2.88 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::rc::Rc;

use super::asked::{Ask, Asks, By, Open, asks, dotted};
use super::pytest::{asked, ran};
use crate::build::{AskedBy, Takes};
use crate::edge::{Certainty, Loads, Means};
use crate::line::{rank, word};
use crate::link::codebase::TOP;
use crate::link::fold::{Edges, keep, put_edges};
use crate::link::lookup::Taken;
use crate::link::names::{Named, writable};
use crate::link::read::Linking;
use crate::link::statement::Asked;
use crate::link::walk::Outcomes;

/// The label of an edge to a file that a string of its file may name:
/// a literal, a folded string's known value or the start of its open
/// value (2.70, 2.71).
pub const STRING: &str = "string";

/// The label of an edge to a file that a declaration of its file says
/// that a call loads (2.73).
pub const DECLARED: &str = "declared";

/// The label of an edge to a file under a package whose modules a call of
/// its file lists (2.84).
pub const DISCOVERY: &str = "discovery";

/// The label of an edge to a file that a program its file runs loads: a
/// module that its code imports or that it runs by `-m`, or a path that a
/// child pytest is given (2.87, 2.88).
pub const PROGRAM: &str = "child program";

/// Returns the label of the edges that a name asked for `by` gives.
const fn label_of(by: By) -> &'static str {
    match by {
        By::String | By::Open | By::Exact => STRING,
        By::Declared => DECLARED,
        By::Discovery => DISCOVERY,
        By::Program | By::ProgramExact => PROGRAM,
    }
}

/// The files under each package that the start of an open folded string
/// names, by the folders of the package, each list read once.
type Under = BTreeMap<Vec<u32>, Rc<[usize]>>;

/// Whether an edge of an open start, or of a call listing modules, from
/// the file at one place to the file at another is given.
pub(crate) type Beneath<'b> = dyn Fn(usize, usize) -> bool + 'b;

/// Gives `builder` the edges of each file's strings and declarations, into
/// files and into the external packages that its declarations and the calls
/// that load a module by its name name (2.74, 2.85), what its declarations
/// write that gives no edge (2.69 to 2.76), and each call
/// whose names it does not work out and that no declaration settles (2.86);
/// the edges go to each
/// file that a name gives, as the name of an import is looked up, through
/// the basedir that the file stands in and others too (2.82), at the
/// end and on the way, save the file itself and the files that it loads
/// before itself; and to every file under a package that the
/// start of an open folded string names. An edge of a string is possible,
/// and one of a declaration as sure as its import would be. A path given
/// twice is read once. Only the files that `linked` says, by their places,
/// are read, and of the edges of an open start only those that `beneath`
/// keeps, by the places of their two files.
pub(crate) fn give(
    linking: &mut Linking<'_, '_>,
    builder: &mut impl Takes,
    (linked, beneath): (&dyn Fn(usize) -> bool, &Beneath<'_>),
) {
    let codebase = linking.codebase;
    let mut under = Under::new();
    for (file, written) in codebase.files.iter().enumerate() {
        if !linked(file) || linking.lookups.index().first(written.path) != Some(file) {
            continue;
        }
        let named = linking.named.get(file).cloned().flatten();
        let Asks {
            names,
            declared,
            other,
            mut open,
            exact,
            pytest,
        } = asks(written.facts, named.as_ref());
        for (verb, line) in &other {
            builder.declared_other(written.path, *line, verb);
        }
        for (paths, loads, call) in &pytest {
            for at in asked(linking, paths) {
                linking.asks.push((file, at, AskedBy::Open));
            }
            let (files, every) = ran(linking, file, paths);
            let to: Vec<&str> = files.iter().filter_map(|to| linking.path(*to)).collect();
            builder.edges(
                written.path,
                &to,
                Certainty::Possible,
                *loads,
                PROGRAM,
                Some(*call.lines.start()),
            );
            if !every {
                open.push(call.clone());
            }
        }
        let mut read = Read {
            file,
            path: written.path,
            named: named.as_ref(),
            own: None,
            under: &mut under,
            borne: BTreeMap::new(),
            short: Vec::new(),
            beneath,
        };
        let mut edges = Edges::new();
        for ask in &once(names) {
            read.one(linking, builder, ask, &mut edges);
        }
        let Read { borne, short, .. } = read;
        let unborne = |(names, open): (Vec<String>, Open)| {
            let whole = names.iter().all(|name| borne.get(name) == Some(&true));
            (!whole).then_some(open)
        };
        open.extend(exact.into_iter().filter_map(unborne));
        for call in open
            .iter()
            .filter(|call| !call.is_settled(&declared, &short))
        {
            builder.unresolved_call(written.path, *call.lines.start(), &call.called);
        }
        put_edges(builder, written.path, edges, &|target| linking.path(target));
    }
}

/// What a name asked for exactly gives.
#[derive(Default)]
struct Exactly {
    /// The files on the way, up to a part that nothing bears, and at its
    /// end.
    files: BTreeSet<usize>,
    /// The external packages that the parts before the first that no import
    /// statement can write name.
    packages: Vec<String>,
    /// Whether a file or a folder bears each of its parts on every way.
    borne: bool,
}

/// Returns what `name`, which the file at `file` asks for exactly, gives
/// (2.85, 2.87): the parts before
/// the first that no import statement can write are looked up as an
/// import's are, and each part from it on as the import system looks it
/// up, by the name of its file or folder alone, in the folders of the
/// package before it, or in the roots for the first part.
fn exactly(linking: &mut Linking<'_, '_>, file: usize, name: &str) -> Exactly {
    let parts: Vec<&str> = name.split('.').collect();
    let written = parts.iter().take_while(|part| writable(part)).count();
    let mut given = Exactly::default();
    let mut paths = Vec::new();
    if written == 0 {
        paths.push(linking.lookups.index().at_the_roots());
    } else {
        let asked = Asked {
            name: parts.get(..written).unwrap_or_default().join("."),
            from: None,
        };
        let folded = linking.read_through(file, &asked);
        // Python imports each package on the way before it looks up the
        // next part, so those found are loaded where a later part is not.
        given.files = folded.edges.iter().map(|(target, ..)| *target).collect();
        given.packages = folded.external;
        if !folded.missing.is_empty() {
            return given;
        }
        let deciding = linking.deciding(file, &asked);
        let mut readings = vec![linking.outcomes(file, &asked, deciding)];
        if deciding.is_some() {
            readings.push(linking.outcomes(file, &asked, None));
        }
        for (_, way) in readings.iter().flat_map(Outcomes::ways) {
            if way.lacks.is_some() {
                return given;
            }
            paths.push(way.path.clone());
        }
    }
    let index = linking.lookups.index();
    for part in parts.get(written..).unwrap_or_default() {
        let mut next = Vec::new();
        for path in &paths {
            let held = match index.named_in(path, part) {
                Taken::Nothing => return given,
                Taken::One(stands, below) => vec![(stands, below)],
                Taken::Choices(choices) => choices
                    .into_iter()
                    .map(|(_, stands, below)| (stands, below))
                    .collect(),
            };
            for (stands, below) in held {
                given.files.extend(stands.file());
                next.push(below);
            }
        }
        paths = next;
    }
    given.borne = true;
    given
}

/// Returns `asks` with each ask but a declaration's once for its name, its
/// way, its means and its hop word, at its least line, and each declaration as it is:
/// what each of the others gives is possible, and of one certainty an edge
/// keeps its least line (2.32), so that a name that a file writes many
/// times, as its calls do at each place, is read once.
fn once(asks: Vec<Ask>) -> Vec<Ask> {
    let mut least: BTreeMap<(String, By, Option<Means>, Loads), Option<NonZeroU32>> =
        BTreeMap::new();
    let mut kept = Vec::new();
    for ask in asks {
        if ask.by == By::Declared {
            kept.push(ask);
            continue;
        }
        let line = least
            .entry((ask.name, ask.by, ask.means, ask.loads))
            .or_insert(ask.line);
        if rank(word(ask.line)) < rank(word(*line)) {
            *line = ask.line;
        }
    }
    let once = least.into_iter();
    kept.extend(once.map(|((name, by, means, loads), line)| Ask {
        name,
        by,
        means,
        loads,
        line,
    }));
    kept
}

/// Returns the files that the file at `file`, whose path is `path` and
/// whose module name is `named`, loads before itself, to which none of
/// its strings and declarations gives an edge (2.72): itself and the
/// packages on the way to its module name, and, where it stands in a
/// basedir, to the name by which that basedir gives it, as pytest
/// imports it (2.82).
fn own(
    linking: &mut Linking<'_, '_>,
    file: usize,
    path: &str,
    named: Option<&Named<'_>>,
) -> BTreeSet<usize> {
    let mut readings: Vec<(String, Option<u32>)> = Vec::new();
    readings.extend(named.map(|named| (named.module(), None)));
    if let Some((basedir, folder)) = linking.basedirs.stands_in(file) {
        let folder = if folder.is_empty() { TOP } else { folder };
        let under = Named::under(path, &[folder.to_owned()]);
        readings.extend(under.iter().map(|named| (named.module(), Some(basedir))));
    }
    let mut own = BTreeSet::from([file]);
    for (name, basedir) in readings {
        let asked = Asked { name, from: None };
        let outcomes = linking.outcomes(file, &asked, basedir);
        let gives = linking.gives(&outcomes, &asked).edges;
        own.extend(gives.into_iter().map(|(target, ..)| target));
    }
    own
}

/// One file while its names are read: its place, its path and its module
/// name, the files that its own module name loads once they are read, and
/// the files under each package read so far.
struct Read<'file, 'given, 'under> {
    /// The file's place in the codebase's list.
    file: usize,
    /// The file's path.
    path: &'file str,
    /// The file's module name.
    named: Option<&'file Named<'given>>,
    /// The file itself and the packages on the way to its own module name,
    /// read at the first file that one of its names gives: a file whose
    /// names give none never reads them, as a portion of a namespace
    /// package that asks only for a module of the standard library does,
    /// whose own name may be looked up through every root that holds a
    /// portion.
    own: Option<BTreeSet<usize>>,
    /// The files under each package read so far.
    under: &'under mut Under,
    /// Whether a file bears each name asked for exactly, read so far.
    borne: BTreeMap<String, bool>,
    /// The line of each declaration read so far that lists a text that is
    /// no dotted name, or a name that falls short or that only a basedir
    /// that the file is not read through holds, which settles no call
    /// (2.86).
    short: Vec<NonZeroU32>,
    /// Whether an edge of an open start, or of a call listing modules,
    /// from the file at a place to the file at another is given.
    beneath: &'under Beneath<'under>,
}

impl Read<'_, '_, '_> {
    /// Returns whether the file is the file at `target` or loads it before
    /// itself (2.72), reading what it loads so at the first such question.
    fn is_own(&mut self, linking: &mut Linking<'_, '_>, target: usize) -> bool {
        let (file, path, named) = (self.file, self.path, self.named);
        let own = self
            .own
            .get_or_insert_with(|| own(linking, file, path, named));
        own.contains(&target)
    }

    /// Gives `builder` an edge into each of `packages`, the external
    /// packages that the name of `ask` names, where the ask is one by which
    /// a file names any (2.74, 2.85).
    fn outside(&self, builder: &mut impl Takes, ask: &Ask, packages: &[String]) {
        let Some(means) = ask.means else {
            return;
        };
        for package in packages {
            builder.external(self.path, package, (ask.loads, means), ask.line);
        }
    }

    /// Keeps among `edges` the edges of `ask`, whose name is read part by
    /// part, each part the file or the folder that bears it exactly, and
    /// whether each part is borne; and gives `builder` those into the
    /// external packages that it names.
    fn exact(
        &mut self,
        linking: &mut Linking<'_, '_>,
        builder: &mut impl Takes,
        ask: &Ask,
        edges: &mut Edges,
    ) {
        // The name is asked whole, so that a file added at it moves its asker (`changed/`).
        linking
            .asks
            .push((self.file, ask.name.clone(), AskedBy::Roots));
        let given = exactly(linking, self.file, &ask.name);
        self.borne.insert(ask.name.clone(), given.borne);
        self.outside(builder, ask, &given.packages);
        for target in given.files {
            if !self.is_own(linking, target) {
                let edge = (target, ask.loads, label_of(ask.by));
                keep(edges, edge, (Certainty::Possible, ask.line));
            }
        }
    }

    /// Keeps among `edges` the edges of `ask`, and gives `builder` those into
    /// the external packages that it names, the edges to the files under a
    /// package that it names, where it is the start of an open folded
    /// string, and the name where a declaration lists it and it names
    /// nothing.
    fn one(
        &mut self,
        linking: &mut Linking<'_, '_>,
        builder: &mut impl Takes,
        ask: &Ask,
        edges: &mut Edges,
    ) {
        if matches!(ask.by, By::Exact | By::ProgramExact) {
            self.exact(linking, builder, ask, edges);
            return;
        }
        let path = self.path;
        let label = label_of(ask.by);
        if !dotted(&ask.name) {
            if ask.by == By::Declared {
                self.short.extend(ask.line);
                builder.declared_missing(path, ask.line, &ask.name);
            }
            return;
        }
        let asked = Asked {
            name: ask.name.clone(),
            from: None,
        };
        let folded = linking.read_through(self.file, &asked);
        self.outside(builder, ask, &folded.external);
        if ask.by == By::Declared {
            let is_unread =
                !folded.is_whole() && linking.basedirs.holds_unread(self.file, &ask.name);
            if folded.falls_short() || is_unread {
                self.short.extend(ask.line);
            }
            if !folded.missing.is_empty() {
                builder.declared_missing(path, ask.line, &ask.name);
            }
        }
        for (target, _, certainty) in folded.edges {
            if !self.is_own(linking, target) {
                let certainty = match ask.by {
                    By::String
                    | By::Open
                    | By::Discovery
                    | By::Exact
                    | By::Program
                    | By::ProgramExact => Certainty::Possible,
                    By::Declared => certainty,
                };
                keep(edges, (target, ask.loads, label), (certainty, ask.line));
            }
        }
        if !matches!(ask.by, By::Open | By::Discovery) {
            return;
        }
        let by = if ask.by == By::Open {
            AskedBy::Open
        } else {
            AskedBy::Discovery
        };
        linking.asks.push((self.file, ask.name.clone(), by));
        let deciding = linking.deciding(self.file, &asked);
        let mut readings = vec![linking.outcomes(self.file, &asked, deciding)];
        if deciding.is_some() {
            readings.push(linking.outcomes(self.file, &asked, None));
        }
        let index = linking.lookups.index();
        let mut beneath: BTreeSet<usize> = BTreeSet::new();
        let ways = readings.iter().flat_map(Outcomes::ways);
        for (_, way) in ways.filter(|(_, way)| way.lacks.is_none()) {
            let folders: Vec<u32> = way.path.places().map(|place| place.folder).collect();
            let files = self
                .under
                .entry(folders)
                .or_insert_with(|| index.under(&way.path).into());
            for file in Rc::clone(files).iter() {
                if (self.beneath)(self.file, *file) && !self.is_own(linking, *file) {
                    beneath.insert(*file);
                }
            }
        }
        let to: Vec<&str> = beneath
            .iter()
            .filter_map(|file| linking.path(*file))
            .collect();
        builder.edges(path, &to, Certainty::Possible, ask.loads, label, ask.line);
    }
}
