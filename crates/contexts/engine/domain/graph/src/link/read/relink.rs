// SPDX-License-Identifier: MIT OR Apache-2.0
//! Some files of a codebase linked alone: what linking gives each of them, read from the facts of the files that their lookups read and of no other, or the files whose facts that takes, where they were not given.
//!
//! A [`Relinking`] is made once of a codebase's paths: its lookup, its
//! basedirs and pytest's folders, which the paths alone give. Each round
//! then links a few files from the facts that the caller gives, and the
//! caller gives the facts of each file wanted before the next: the files
//! read are those that linking asks, so that a round costs the files that
//! it reads and links, and one look at each path. Each answer is
//! linking's own, by the same code: [`link`](super::link) is the same
//! reading of every file with every file's facts given.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::sync::LazyLock;

use facts::{ContentId, Extractor, Facts, Header, ParseStatus};

use super::super::changed::Within;
use super::super::codebase::{Codebase, LazyMode, Twice, Written, twice};
use super::super::fold::Pending;
use super::super::lookup::{Lookup, extends};
use super::super::names::Named;
use super::super::order::Orders;
use super::super::pytest::{Basedirs, Folders};
use super::super::walk::Lookups;
use super::super::{pytest, strings};
use super::{Declaring, Files, Linking, missing};
use crate::build::{Builder, kept_once};
use crate::edge::{Certainty, Entry, Loads, Manner, Means, rows_of};
use crate::graph::Fails;
use crate::kind::Kind;
use crate::line;
use crate::overlay::Gives;
use crate::roots::Found;

/// One edge of a file linked: its target's path, its certainty, its hop
/// word, its label and its line.
pub type Row = (String, Certainty, Loads, String, Option<NonZeroU32>);

/// One edge of a file linked into an external package: the package's
/// name, its hop word, its means and its line.
pub type Entering = (String, Loads, Means, Option<NonZeroU32>);

/// One missing import of a file linked: its name, its hop word, its line
/// and how it fails.
pub type Missed = (String, Loads, Option<NonZeroU32>, Fails);

/// What linking gives one file: its module name, its edges, its edges
/// into external packages, its missing imports and its calls whose names
/// it does not work out, each kept once, as a freeze keeps one given twice (2.3, 2.32 and 2.35 of
/// `docs/spec/graph.md`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rows {
    /// The file's module name, where it has one.
    pub module: Option<String>,
    /// Its edges.
    pub edges: BTreeSet<Row>,
    /// Its edges into external packages.
    pub externals: BTreeSet<Entering>,
    /// Its missing imports.
    pub missing: BTreeSet<Missed>,
    /// Each call of it that loads a module whose name it does not work out
    /// (2.86 of `docs/spec/graph.md`), by its line and what is called.
    pub unresolved: BTreeSet<(NonZeroU32, String)>,
}

/// What a round of relinking gives.
#[derive(Debug)]
pub enum Relinked {
    /// What linking gives each file linked, by its path, as
    /// [`link`](super::link) gives it.
    Linked(BTreeMap<String, Rows>),
    /// The paths of the files whose facts are wanted and were not given,
    /// in their order: nothing of what linking gives is given, since none
    /// of it may be linking's.
    Wants(BTreeSet<String>),
}

/// Some files of a codebase, linked alone round by round: what its paths
/// alone give, made once.
pub struct Relinking<'paths> {
    /// Each file's path and kind, in the codebase's order.
    files: Vec<(&'paths str, Kind)>,
    /// What is found of the codebase's roots.
    found: &'paths Found,
    /// The lazy mode that the project declares.
    lazy: LazyMode,
    /// The lookup of the codebase's names.
    index: Lookup<'paths>,
    /// What is known of the order of its roots, nothing yet assumed.
    orders: Orders,
    /// The basedirs that each file's statements are read through.
    basedirs: Basedirs<'paths>,
    /// The folders that pytest reads the codebase's paths in.
    folders: Folders<'paths>,
}

/// The facts of a file that says nothing: those of each file whose facts
/// are not given, which linking never reads.
static NOTHING: LazyLock<Facts> = LazyLock::new(nothing);

/// Returns whether a file whose facts are `facts` binds `__path__` at its
/// top level by an assignment, outside the body of a function, of a class
/// and of an `if TYPE_CHECKING:`, so that an `__init__.py` that does
/// extends its path (2.37 of `docs/spec/graph.md`): what a caller says of
/// each file to [`Relinking::of`].
#[must_use]
pub fn extends_its_path(facts: &Facts) -> bool {
    extends(facts)
}

/// Returns the facts of a file that says nothing.
fn nothing() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

impl<'paths> Relinking<'paths> {
    /// Returns the relinking of the codebase whose files are `files`, each
    /// its path and its kind, under the roots that `found` gives and the
    /// lazy mode `lazy`, the `__init__.py` files at the paths that
    /// `extending` holds extending their path (2.37 of
    /// `docs/spec/graph.md`).
    ///
    /// # Errors
    ///
    /// As [`link`](super::link) says, of a path given twice with two kinds.
    pub fn of(
        files: Vec<(&'paths str, Kind)>,
        found: &'paths Found,
        lazy: LazyMode,
        extending: &dyn Fn(&str) -> bool,
    ) -> Result<Self, Twice> {
        let written = files.iter().map(|(path, kind)| Written {
            path,
            kind: *kind,
            facts: &NOTHING,
        });
        let codebase = Codebase {
            files: written.collect(),
            found,
            lazy,
        };
        let (index, orders) = Lookup::extended(&codebase, &|file| extending(file.path));
        twice(&codebase, |path| index.first(path))?;
        let basedirs = Basedirs::of(&codebase, &index);
        let held: BTreeSet<&'paths str> = files.iter().map(|(path, _)| *path).collect();
        let folders = Folders::of(&held);
        Ok(Self {
            files,
            found,
            lazy,
            index,
            orders,
            basedirs,
            folders,
        })
    }

    /// Returns the table of names of the codebase, as a freeze of it keeps
    /// it: what each dotted name that `within` holds gives, a package with
    /// no file or the files at these paths, read by the lookups of each
    /// class of the files that ask, each file's module name and the orders
    /// that count for it found from its path: no file's facts are read,
    /// and each entry is the one that [`link`](super::link) gives.
    #[must_use]
    pub fn table(&self, within: Within<'_>) -> BTreeMap<String, Gives> {
        let written = self.files.iter().map(|(path, kind)| Written {
            path,
            kind: *kind,
            facts: &NOTHING,
        });
        let codebase = Codebase {
            files: written.collect(),
            found: self.found,
            lazy: self.lazy,
        };
        let mut lookups = Lookups::new(&self.index, self.orders.clone());
        // Each file's module name and orders are read from its path, which the lookups of the names need of every file.
        let named = vec![true; self.files.len()];
        let files = Files::of(&codebase, &mut lookups, named);
        let mut linking = Linking::of(&codebase, lookups, &self.basedirs, &files);
        let mut builder = Builder::default();
        linking.names(&mut builder, &|_| true, within);
        builder.given_names()
    }

    /// Returns what linking gives each file at `linked`, read from the
    /// facts that `facts` gives of a path, or the files whose facts are
    /// wanted: the files linked whose facts are not given, before any is
    /// linked; or the files whose facts linking asked for and were not
    /// given, those whose edges at import a missing import's being
    /// installed reads among them (2.62 of `docs/spec/graph.md`); `ignored`
    /// says which paths the repository's own rules ignore (2.68) and
    /// `declaring` which may declare an extension module (2.90). Where every
    /// file whose facts linking asks for is given, each file linked has
    /// what [`link_spread`](super::link_spread) gives it under the two.
    pub fn relink<'facts>(
        &self,
        linked: &BTreeSet<&str>,
        facts: &dyn Fn(&str) -> Option<&'facts Facts>,
        (ignored, declaring): (&dyn Fn(&str) -> bool, &Declaring<'_>),
    ) -> Relinked {
        let none = BTreeSet::new();
        self.relink_beside((linked, (&none, &none)), facts, (ignored, declaring))
    }

    /// Returns what [`Relinking::relink`] gives, but that each file of
    /// `beside` among those at `linked` is given only its edges into the
    /// files at `added`: the edges that it gains, to be given beside its
    /// own, as [`Moves::beside`](crate::link::Moves::beside) takes them.
    pub fn relink_beside<'facts>(
        &self,
        (linked, (beside, added)): (&BTreeSet<&str>, (&BTreeSet<&str>, &BTreeSet<&str>)),
        facts: &dyn Fn(&str) -> Option<&'facts Facts>,
        (ignored, declaring): (&dyn Fn(&str) -> bool, &Declaring<'_>),
    ) -> Relinked {
        let given: Vec<Option<&Facts>> = self.files.iter().map(|(path, _)| facts(path)).collect();
        let unread = self.files.iter().zip(&given);
        let unread = unread.filter(|((path, _), facts)| linked.contains(path) && facts.is_none());
        let unread: BTreeSet<String> = unread.map(|((path, _), _)| (*path).to_owned()).collect();
        if !unread.is_empty() {
            return Relinked::Wants(unread);
        }
        let written = self
            .files
            .iter()
            .zip(&given)
            .map(|((path, kind), facts)| Written {
                path,
                kind: *kind,
                facts: facts.unwrap_or(&NOTHING),
            });
        let codebase = Codebase {
            files: written.collect(),
            found: self.found,
            lazy: self.lazy,
        };
        let read = given.iter().map(Option::is_some).collect();
        let mut lookups = Lookups::new(&self.index, self.orders.clone());
        let files = Files::of(&codebase, &mut lookups, read);
        let mut linking = Linking::of(&codebase, lookups, &self.basedirs, &files);
        let first = |(place, (path, _)): &(usize, &(&str, Kind))| {
            self.index.first(path) == Some(*place) && linked.contains(path)
        };
        let places = self.files.iter().enumerate().filter(first);
        let places: Vec<usize> = places.map(|(place, _)| place).collect();
        let mut builder = Builder::default();
        let (mut pending, mut at_import) = (Vec::new(), Vec::new());
        for place in &places {
            linking.imports(&mut builder, *place, (&mut pending, &mut at_import));
        }
        let is_linked = |place: usize| places.binary_search(&place).is_ok();
        let place_of = |path: &&str| self.index.first(path);
        let opened: BTreeSet<usize> = beside.iter().filter_map(place_of).collect();
        let gained: BTreeSet<usize> = added.iter().filter_map(place_of).collect();
        let beneath = |file: usize, to: usize| !opened.contains(&file) || gained.contains(&to);
        strings::give(&mut linking, &mut builder, (&is_linked, &beneath));
        let from = places.iter().filter_map(|place| linking.path(*place));
        pytest::give(&self.folders, &from.collect(), &mut builder);
        let unread = on_the_way(&mut linking, &pending, &given, &is_linked, &mut at_import);
        let wanted = linking
            .wanted()
            .into_iter()
            .filter_map(|place| linking.path(place))
            .map(str::to_owned)
            .chain(unread);
        let wanted: BTreeSet<String> = wanted.collect();
        if !wanted.is_empty() {
            return Relinked::Wants(wanted);
        }
        let installs = given
            .iter()
            .map(|facts| facts.is_some_and(|facts| facts.installs));
        let paths = |place: usize| linking.path(place);
        missing::put(
            &mut builder,
            pending,
            (installs.collect(), &at_import),
            &paths,
            (ignored, declaring),
        );
        let kept = |from: &str, to: &str| !beside.contains(from) || added.contains(to);
        Relinked::Linked(rows_of_linked(&linking, &places, &builder, &kept))
    }
}

/// Returns what `builder` was given of each file at `places` that
/// `linking` linked, by its path: its module name, its edges that `keeps`
/// holds, by their two paths, and its edges into external packages, its
/// missing imports and its calls whose names it does not work out, each
/// kept as a freeze keeps it.
fn rows_of_linked(
    linking: &Linking<'_, '_>,
    places: &[usize],
    builder: &Builder,
    keeps: &dyn Fn(&str, &str) -> bool,
) -> BTreeMap<String, Rows> {
    let mut rows: BTreeMap<String, Rows> = BTreeMap::new();
    for place in places {
        let (Some(path), Some(named)) = (linking.path(*place), linking.named.get(*place)) else {
            continue;
        };
        let module = named.as_ref().map(Named::module);
        let file = Rows {
            module,
            ..Rows::default()
        };
        rows.insert(path.to_owned(), file);
    }
    let mut rows = missed(builder, kept(builder, rows, keeps));
    for call in builder.unresolved_calls() {
        if let Some(rows) = rows.get_mut(&call.file) {
            rows.unresolved.insert((call.line, call.called));
        }
    }
    rows
}

/// Returns `rows`, each file's module name, with the edges that `keeps`
/// holds and the edges into external packages that `builder` was given of
/// each, each kept once, as a freeze keeps it: of an edge given more than
/// once, the certain giving and then the least line, a line before none.
fn kept(
    builder: &Builder,
    mut rows: BTreeMap<String, Rows>,
    keeps: &dyn Fn(&str, &str) -> bool,
) -> BTreeMap<String, Rows> {
    let mut edges: BTreeMap<&str, Vec<Given<'_>>> = BTreeMap::new();
    for (from, to, certainty, loads, label, line) in builder.given_edges_where(keeps) {
        let edge = (to, certainty, loads, label, line);
        edges.entry(from).or_default().push(edge);
    }
    for (from, given) in edges {
        if let Some(rows) = rows.get_mut(from) {
            rows.edges = kept_edges(&given);
        }
    }
    let mut entering: BTreeMap<&str, Vec<(&str, Entry, u32)>> = BTreeMap::new();
    for (from, name, entry, line) in builder.given_entering() {
        let edge = (name, entry, line::word(line));
        entering.entry(from).or_default().push(edge);
    }
    for (from, mut given) in entering {
        given.sort_unstable_by_key(|(name, entry, line)| (*name, *entry, line::rank(*line)));
        given.dedup_by_key(|(name, entry, _)| (*name, *entry));
        if let Some(rows) = rows.get_mut(from) {
            let held = given
                .into_iter()
                .map(|(name, (loads, means), at)| (name.to_owned(), loads, means, line::of(at)));
            rows.externals = held.collect();
        }
    }
    rows
}

/// Reads the edges at import of each file on the way of a missing import
/// of `pending`, and of each file that those reach, into `at_import`, for
/// whether each is installed (2.62 of `docs/spec/graph.md`): those of a
/// file that `linked` holds are there already, and those of every other
/// file are read through `linking`, whose facts `given` gives by place.
/// Returns the paths of the files on those ways whose facts are not given.
fn on_the_way(
    linking: &mut Linking<'_, '_>,
    pending: &[Pending],
    given: &[Option<&Facts>],
    linked: &dyn Fn(usize) -> bool,
    at_import: &mut Vec<(usize, usize)>,
) -> BTreeSet<String> {
    let ways = pending
        .iter()
        .flat_map(|missing| missing.on_the_way.iter().copied());
    let mut waiting: Vec<usize> = ways.collect();
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let (mut aside, mut unread) = (Builder::default(), BTreeSet::new());
    // The edges at import of the files linked, by the file that they go from, read once.
    let mut reaching: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (from, target) in at_import.iter().filter(|(from, _)| linked(*from)) {
        reaching.entry(*from).or_default().push(*target);
    }
    while let Some(place) = waiting.pop() {
        if !seen.insert(place) {
            continue;
        }
        if given.get(place).copied().flatten().is_none() {
            unread.extend(linking.path(place).map(str::to_owned));
            continue;
        }
        if linked(place) {
            waiting.extend(reaching.get(&place).into_iter().flatten().copied());
            continue;
        }
        let before = at_import.len();
        linking.imports(&mut aside, place, (&mut Vec::new(), at_import));
        let reached = at_import.get(before..).unwrap_or_default().iter();
        waiting.extend(reached.map(|(_, target)| *target));
    }
    unread
}

/// Returns `rows`, with the missing imports that `builder` was given of
/// each file, each kept once by the freeze's own rule (2.35 of
/// `docs/spec/graph.md`).
fn missed(builder: &Builder, mut rows: BTreeMap<String, Rows>) -> BTreeMap<String, Rows> {
    let mut missing: BTreeMap<&str, Vec<(&str, u8, u32, u8)>> = BTreeMap::new();
    for (from, name, loads, at, fails) in builder.given_missing() {
        let giving = (name, loads.byte(), line::word(at), fails.byte());
        missing.entry(from).or_default().push(giving);
    }
    for (from, mut given) in missing {
        kept_once(&mut given);
        if let Some(rows) = rows.get_mut(from) {
            let held = given.into_iter().filter_map(|(name, loads, at, fails)| {
                Some((
                    name.to_owned(),
                    Loads::of(loads)?,
                    line::of(at),
                    Fails::of(fails)?,
                ))
            });
            rows.missing = held.collect();
        }
    }
    rows
}

/// One edge of a file as it was given: its target's path, its certainty,
/// its hop word, its label and its line.
type Given<'builder> = (
    &'builder str,
    Certainty,
    Loads,
    &'builder str,
    Option<NonZeroU32>,
);

/// Returns `given`, one file's edges as they were given, each kept once
/// by the rule that a freeze keeps them by, through the freeze's own code.
fn kept_edges(given: &[Given<'_>]) -> BTreeSet<Row> {
    let targets: BTreeSet<&str> = given.iter().map(|edge| edge.0).collect();
    let targets: Vec<&str> = targets.into_iter().collect();
    let labels: BTreeSet<&str> = given.iter().map(|edge| edge.3).collect();
    let labels: Vec<&str> = labels.into_iter().collect();
    let placed = given
        .iter()
        .filter_map(|(to, certainty, loads, label, at)| {
            let to = u32::try_from(targets.binary_search(to).ok()?).ok()?;
            let mechanism = u16::try_from(labels.binary_search(label).ok()?).ok()?;
            let manner = Manner {
                certainty: *certainty,
                loads: *loads,
                mechanism,
            };
            Some((to, manner.word(), line::word(*at)))
        });
    let mut placed: Vec<_> = placed.collect();
    let mut kept = BTreeSet::new();
    let mut into = Vec::new();
    let _ = rows_of(&mut placed, &mut into, |word, at, to| {
        let manner = Manner::of(word)?;
        let label = labels.get(usize::from(manner.mechanism))?;
        for target in to {
            let target = targets.get(usize::try_from(*target).ok()?)?;
            let (certainty, loads) = (manner.certainty, manner.loads);
            kept.insert((
                (*target).to_owned(),
                certainty,
                loads,
                (*label).to_owned(),
                line::of(at),
            ));
        }
        Some(())
    });
    kept
}
