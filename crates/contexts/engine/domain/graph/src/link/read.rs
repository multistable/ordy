// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written, read into a builder: each file with its kind and its module name, what each dotted name gives, the names that several files bear, and each import, read on every order of the roots that counts for its file, as its edges, an edge into an external package or a missing import (2.21 to 2.27, 2.36 and 2.53 to 2.59 of `docs/spec/graph.md`); `read/imports.rs` gives it what each import of a file gives, `read/missing.rs` the missing imports once every file is read, and `read/relink.rs` some files linked alone.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use super::changed::Within;
use super::codebase::{Codebase, Twice, Written, twice};
use super::fold::{Asks, Folded, folded};
use super::lazy::LazyModules;
use super::lookup::{Lookup, Path, Stands};
use super::makes::Makes;
use super::names::{KEYWORDS, Named};
use super::order::{Group, NOTHING};
use super::pytest;
use super::statement::{Asked, Reader, Statement};
use super::strings;
use super::sure::{Asking, Known, Sure, may_make};
use super::table::{Asker, given as given_names};
use super::walk::{Lookups, Outcomes};
use crate::build::{AskedBy, Builder};
use crate::kind::TEST_NAMES;
use crate::stdlib::{NAMES, READ};

mod imports;
mod missing;
mod relink;

pub use relink::{Entering, Missed, Relinked, Relinking, Row, Rows, extends_its_path};

/// The number of what linking gives: raised with every change to what
/// [`link`], [`roots`](crate::roots), [`kind`](crate::kind) and a freeze
/// of what `link` builds give for the same input, the names that each file
/// asked among it, so that what a cache
/// keeps under it is never read for what another linking gives. The pin
/// of `tests/it/link/pinned.rs` fails where what they give over its inputs
/// moves and this number does not.
pub const LINKER: u32 = 14;

/// What linking reads that no codebase gives, each list whole and in its
/// order, so that the pin beside [`LINKER`] holds them: the names of the
/// standard library that [`standard_library`](crate::standard_library)
/// answers by, and the newest final version read of each minor version of
/// Python whose lists they join; the keywords of Python, which no import
/// writes as a part of a name; and the names that [`kind`](crate::kind)
/// reads a test file by.
pub const LINKER_READS: [&[&str]; 4] = [&NAMES, &READ, &KEYWORDS, &TEST_NAMES];

/// The label of an edge that an import statement gives to the file that
/// it names.
pub const IMPORT_STATEMENT: &str = "import statement";

/// The label of an edge to a package that Python loads on the way to the
/// module that a statement names.
pub const PARENT_PACKAGE: &str = "parent package";

/// The label of every mechanism by which this version reads an edge (2.7 of
/// `docs/spec/graph.md`), which a rule's key `mechanisms` may name.
pub const MECHANISMS: [&str; 8] = [
    IMPORT_STATEMENT,
    PARENT_PACKAGE,
    pytest::CONFTEST,
    strings::STRING,
    strings::DECLARED,
    pytest::BASEDIR,
    strings::DISCOVERY,
    strings::PROGRAM,
];

/// Returns the content of the graph of `codebase`, in a builder that is
/// ready to freeze: each file with its kind; each file's module name, and
/// every file that each dotted name that a statement can write gives a
/// file of the codebase; which names the `__init__.py` files of one
/// namespace package bear; and, for each import, read on every order of
/// the roots that is allowed for its name and counts for its file, an
/// edge by an import statement to each file that one of those orders
/// names, an edge by a parent package to each file that one loads on the
/// way, an edge into an external package, or a missing import, each with
/// the line on which its statement starts, as the file's facts place it;
/// and the edges of pytest's loading, each certain, at import and with no
/// line: from each file to each conftest whose folder holds it, and from
/// a test module or a conftest to the `__init__.py` of each folder whose
/// package pytest loads on the way to it.
/// Each edge has the hop word of where its statement stands, read under
/// the codebase's lazy mode, and is certain where every such order loads
/// its file, and is sure of it: the edge of `from a.b import c` to the
/// file of `a.b.c` is not sure on an order on which the file of `a.b`
/// may make the name `c` and never load that file. A statement that
/// fails on every such order names each external package that one of
/// them names, or, where none names any, writes its missing import; one
/// that fails on some of them alone writes neither. No edge goes from a
/// file to itself.
/// A path given twice, of one kind and with the same facts, is one file.
///
/// # Errors
///
/// Returns the first path, in the order of the paths, that is given twice
/// with two kinds or with facts that differ.
///
/// # Examples
///
/// ```
/// use std::num::NonZeroU32;
///
/// use facts::{ContentId, Extractor, Facts, Header, Import, Imported, ParseStatus, Place};
/// use ordy_graph::{Codebase, Found, Graph, Head, Kind, LazyMode, TOP, Written, link};
///
/// let says = |imports| Facts {
///     header: Header {
///         extractor: Extractor::new(1),
///         content: ContentId::of(b""),
///         parse: ParseStatus::Valid,
///         caps: Vec::new(),
///     },
///     enclosures: Vec::new(),
///     definitions: Vec::new(),
///     imports,
///     lazy_modules: Vec::new(),
///     all: Vec::new(),
///     strings: Vec::new(),
///     chains: Vec::new(),
///     fixtures: Vec::new(),
///     requests: Vec::new(),
///     pytest_plugins: Vec::new(),
///     pragmas: Vec::new(),
///     folded: Vec::new(),
///     catching: Vec::new(),
///     installs: false,
///     main_guards: Vec::new(),
///     calls: Vec::new(),
/// };
/// let import = Import {
///     imported: Imported::Module { module: "billing.ledger".to_owned(), alias: None },
///     place: Place { line: NonZeroU32::MIN, column: NonZeroU32::MIN },
///     within: None,
///     lazy: false,
///     used_while_loading: None,
/// };
/// let (app, ledger) = (says(vec![import]), says(Vec::new()));
/// let found = Found::Given(vec![TOP.to_owned()]);
/// let codebase = Codebase {
///     files: vec![
///         Written { path: "app.py", kind: Kind::Source, facts: &app },
///         Written { path: "billing/ledger.py", kind: Kind::Source, facts: &ledger },
///     ],
///     found: &found,
///     lazy: LazyMode::Normal,
/// };
///
/// let snapshot = link(&codebase)?.freeze()?;
/// let graph: Graph<'_, Head> = Graph::of(&snapshot);
///
/// let app = graph.file("app.py").ok_or("no such file")?;
/// let loaded: Vec<_> = graph.edges_from(app).filter_map(|edge| graph.path(edge.to)).collect();
/// assert_eq!(loaded, ["billing/ledger.py"]);
/// assert_eq!(graph.module(app), Some("app"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn link(codebase: &Codebase<'_>) -> Result<Builder, Twice> {
    link_ignoring(codebase, &|_| false)
}

/// Returns the content of the graph of `codebase`, as [`link`] gives it,
/// where `ignored` says whether the repository's own ignore rules ignore a
/// path of the tree: each missing import whose missing part's file would
/// stand at such a path, in a place where the part is looked up on an
/// order that counts, is kept as ignored there (2.68 of
/// `docs/spec/graph.md`), with the least such path given to the builder
/// beside the content. `ignored` is asked only of such paths, each once.
///
/// # Errors
///
/// As [`link`] says.
pub fn link_ignoring(
    codebase: &Codebase<'_>,
    ignored: &dyn Fn(&str) -> bool,
) -> Result<Builder, Twice> {
    let (index, orders) = Lookup::of(codebase);
    twice(codebase, |path| index.first(path))?;
    let mut builder = Builder::default();
    for file in &codebase.files {
        builder.file(file.path, file.kind);
    }
    let basedirs = pytest::Basedirs::of(codebase, &index);
    let read = vec![true; codebase.files.len()];
    let lookups = Lookups::new(&index, orders);
    let mut linking = Linking::of(codebase, lookups, &basedirs, read);
    linking.names(&mut builder, &|_| true, Within::Every);
    linking.bear(&mut builder);
    linking.edges(&mut builder, ignored);
    strings::give(&mut linking, &mut builder, (&|_| true, &|_, _| true));
    for (file, name, by) in &linking.asks {
        if let Some(path) = linking.path(*file) {
            builder.asked(path, name, *by);
        }
    }
    let paths: BTreeSet<&str> = codebase.files.iter().map(|file| file.path).collect();
    pytest::give(&pytest::Folders::of(&paths), &paths, &mut builder);
    Ok(builder)
}

/// A codebase while it is linked: its lookups, each file's module name
/// and the orders that count for it, its imports as they are written,
/// and what each file makes.
pub(super) struct Linking<'index, 'given> {
    /// The codebase.
    pub(super) codebase: &'index Codebase<'given>,
    /// The lookups of its names.
    pub(super) lookups: Lookups<'index, 'given>,
    /// Each file's module name, by the file's place; none for a path
    /// given before, which is read once.
    pub(super) named: Vec<Option<Named<'given>>>,
    /// For each file, the orders that count among those that have its
    /// own project first (2.56).
    own: Vec<Group>,
    /// For each file, the orders that count with the projects in any
    /// order, once a statement of it is read so (2.59).
    any: Vec<Option<Group>>,
    /// Each file's imports, as they are written; none for a path given
    /// before.
    statements: Vec<Vec<Statement<'given>>>,
    /// What each file makes at its top level whatever the order (2.24).
    makes: Vec<Makes<'given>>,
    /// The basedirs that each file's statements are read through (2.79).
    pub(super) basedirs: &'index pytest::Basedirs<'given>,
    /// Which file loads which, as asked so far (2.24).
    sure: Sure,
    /// Whether each file's facts are read, by the file's place: a file
    /// whose facts are not read has no module name, statement or name
    /// that it makes here.
    read: Vec<bool>,
    /// The files whose facts were not read and were asked for so far.
    wanted: Cell<BTreeSet<usize>>,
    /// Each dotted name that a file's lookups asked, by the file's place,
    /// with how.
    pub(super) asks: Vec<(usize, String, AskedBy)>,
}

impl<'index, 'given> Linking<'index, 'given> {
    /// Returns `codebase`, whose statements are read through `basedirs`,
    /// with, for each file whose facts `read` says are read, the orders
    /// that count for it found and its imports read as they are written:
    /// none for a path given before, which says what its first file says
    /// and is read once. A file whose facts are not read costs nothing
    /// more than its place.
    pub(super) fn of(
        codebase: &'index Codebase<'given>,
        mut lookups: Lookups<'index, 'given>,
        basedirs: &'index pytest::Basedirs<'given>,
        read: Vec<bool>,
    ) -> Self {
        let files = codebase.files.len();
        let mut named = Vec::with_capacity(files);
        let mut own = Vec::with_capacity(files);
        let mut statements: Vec<Vec<Statement<'given>>> = Vec::with_capacity(files);
        for (place, file) in codebase.files.iter().enumerate() {
            if !read.get(place).copied().unwrap_or(false) {
                named.push(None);
                own.push(NOTHING);
                statements.push(Vec::new());
                continue;
            }
            let name = Named::of(file.path, place, &mut lookups);
            let module = name.as_ref().map(Named::module);
            let first = lookups.index().stands_first(place);
            own.push(lookups.counted(first, place, module.as_deref()));
            let lazy = LazyModules::of(file.facts);
            let reader = Reader {
                facts: file.facts,
                named: name.as_ref(),
                lazy: &lazy,
                mode: codebase.lazy,
            };
            let read = |import| Statement::read(import, &reader);
            let once = lookups.index().first(file.path) == Some(place);
            let imports = file.facts.imports.iter().filter(|_| once);
            statements.push(imports.map(read).collect());
            named.push(name);
        }
        let made = codebase.files.iter().zip(&statements).zip(&read);
        let makes = made
            .map(|((file, own), read)| read.then(|| Makes::of(file.facts, own)).unwrap_or_default())
            .collect();
        Self {
            codebase,
            lookups,
            named,
            own,
            any: vec![None; files],
            statements,
            makes,
            basedirs,
            sure: Sure::default(),
            read,
            wanted: Cell::default(),
            asks: Vec::new(),
        }
    }

    /// Gives `builder` the module name of each file that `asking` says,
    /// by its place, and every dotted name that gives one of them
    /// something, with each file that it gives them; a name with no file
    /// gives a package with no file. Only the names that `within` holds
    /// are given, a module name among them.
    pub(super) fn names(
        &mut self,
        builder: &mut Builder,
        asking: &dyn Fn(usize) -> bool,
        within: Within<'_>,
    ) {
        let files = self.codebase.files.iter().zip(&self.named).enumerate();
        for (_, (file, named)) in files.filter(|(place, _)| asking(*place)) {
            if let Some(module) = named.as_ref().map(Named::module)
                && within.holds(&module)
            {
                builder.module(file.path, &module);
            }
        }
        let mut askers = self.askers();
        askers.retain(|asker| asking(asker.file));
        for (name, files) in given_names(&mut self.lookups, &askers, within) {
            if files.is_empty() {
                builder.package(&name);
            }
            for file in files.into_iter().filter_map(|file| self.path(file)) {
                builder.gives(&name, file);
            }
        }
    }

    /// Returns the places of the files whose facts were not read and were
    /// asked for, in their order.
    pub(super) fn wanted(&self) -> BTreeSet<usize> {
        let wanted = self.wanted.take();
        self.wanted.set(wanted.clone());
        wanted
    }

    /// Returns the path of the file at `file` in the codebase's list.
    pub(super) fn path(&self, file: usize) -> Option<&'given str> {
        self.codebase.files.get(file).map(|file| file.path)
    }

    /// Returns each file that asks names, once for each path: with the
    /// project that stands first for it, its module name and the orders
    /// that count for it.
    fn askers(&self) -> Vec<Asker> {
        let index = self.lookups.index();
        let once = |(place, file): &(usize, &Written<'_>)| index.first(file.path) == Some(*place);
        let files = self.codebase.files.iter().enumerate().filter(once);
        let asker = |(place, _)| Asker {
            first: index.stands_first(place),
            file: place,
            module: self
                .named
                .get(place)
                .and_then(|named| named.as_ref().map(Named::module)),
            own: self.own.get(place).copied().unwrap_or_default(),
        };
        files.map(asker).collect()
    }

    /// Returns the import of `asked` as the orders that count for the
    /// file at `file` take the name that it is looked up by (2.56): those
    /// that have the file's own project first; or, where on one of them
    /// the name passes through a namespace package of which several
    /// roots hold an `__init__.py`, those that have the projects in any
    /// order (2.59); on a path that holds the basedir numbered `basedir`
    /// before the roots, where one is given (2.79).
    pub(super) fn outcomes(
        &mut self,
        file: usize,
        asked: &Asked<'_>,
        basedir: Option<u32>,
    ) -> Outcomes {
        let by = basedir.map_or(AskedBy::Roots, |_| AskedBy::Basedir);
        self.asks.push((file, asked.name.clone(), by));
        let own = self.own.get(file).copied().unwrap_or_default();
        let (name, from) = (asked.name.as_str(), asked.from);
        let Some(first) = self.lookups.index().stands_first(file) else {
            return self.lookups.imported((None, own), basedir, name, from);
        };
        let lookups = &mut self.lookups;
        if let Some(read) = lookups.imported_own_first((first, own), basedir, name, from) {
            return read;
        }
        let any = self.any.get(file).copied().flatten().unwrap_or_else(|| {
            let named = self.named.get(file).and_then(Option::as_ref);
            let module = named.map(Named::module);
            self.lookups.counted(None, file, module.as_deref())
        });
        if let Some(kept) = self.any.get_mut(file) {
            *kept = Some(any);
        }
        self.lookups.imported((None, any), basedir, name, from)
    }

    /// Returns what the import of `asked`, a statement of the file at
    /// `file`, gives: read through the basedir that decides the name's
    /// first part, the file's own or that of a conftest above it, with the
    /// roots beside it, and else on the roots alone (2.79); with what a
    /// reading through each other basedir gives where it names a file for
    /// the whole name (2.80). A string and a declaration of the file are
    /// read so too (2.82).
    pub(super) fn read_through(&mut self, file: usize, asked: &Asked<'_>) -> Folded {
        let through = self.basedirs.through(file, &asked.name);
        through.read(|basedir| {
            let outcomes = self.outcomes(file, asked, basedir);
            self.gives(&outcomes, asked)
        })
    }

    /// Returns the basedir that decides the first part of `asked`, a name
    /// of the file at `file` (2.79), through which the open start of a
    /// string is read beside the roots (2.82); none where the roots alone
    /// read it.
    pub(super) fn deciding(&self, file: usize, asked: &Asked<'_>) -> Option<u32> {
        self.basedirs.through(file, &asked.name).deciding()
    }

    /// Returns what the import of `asked` gives over `outcomes`, its
    /// ways on the orders that count (2.57, 2.58).
    pub(super) fn gives(&mut self, outcomes: &Outcomes, asked: &Asked<'_>) -> Folded {
        let known = Known {
            statements: &self.statements,
            makes: &self.makes,
            read: &self.read,
            wanted: &self.wanted,
        };
        let may_make = |file: usize, name: &str| may_make(known, file, name);
        let index = self.lookups.index();
        let would_be = |path: &Path, part: &str| index.would_be(path, part);
        let sure = &mut self.sure;
        let mut asking = Asking {
            first: outcomes.first,
            lookups: &mut self.lookups,
            codebase: self.codebase,
            known,
        };
        let mut unsure = |binder: usize, name: &str, target: usize, group: Group| {
            sure.unsure(&mut asking, binder, name, target, group)
        };
        let mut asks = Asks {
            may_make: &may_make,
            unsure: &mut unsure,
            would_be: &would_be,
        };
        folded(outcomes.ways(), asked, &mut asks)
    }

    /// Returns the dotted `name` as the orders that count for the file
    /// at `file` take it.
    fn named(&mut self, file: usize, name: &str) -> Outcomes {
        let asked = Asked {
            name: name.to_owned(),
            from: None,
        };
        self.outcomes(file, &asked, None)
    }

    /// Says to `builder` which of the names that several files bear the
    /// `__init__.py` files of one namespace package bear (2.53): those
    /// that, on an order that counts for one of their files, give an
    /// `__init__.py` that extends its path, where two or more of the
    /// package's portions hold one.
    fn bear(&mut self, builder: &mut Builder) {
        let mut bearers: BTreeMap<String, BTreeMap<&str, usize>> = BTreeMap::new();
        let files = self.codebase.files.iter().enumerate();
        for ((place, file), named) in files.zip(&self.named) {
            if let Some(named) = named {
                let files = bearers.entry(named.module()).or_default();
                files.entry(file.path).or_insert(place);
            }
        }
        for (name, files) in bearers.iter().filter(|(_, files)| files.len() > 1) {
            let together = files.values().any(|place| {
                let outcomes = self.named(*place, name);
                outcomes.ways().any(|(_, way)| {
                    let extends = matches!(way.part, Some(Stands::Extends(_)));
                    let inits = self.lookups.index().with_an_init(&way.path);
                    way.lacks.is_none() && extends && inits > 1
                })
            });
            if together {
                builder.namespace(name);
            }
        }
    }
}
