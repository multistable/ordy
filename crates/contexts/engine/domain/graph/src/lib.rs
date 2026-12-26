// SPDX-License-Identifier: MIT OR Apache-2.0
//! How code loads: files, module names and the edges between them, how a name resolves, the names of Python's standard library, the frozen graph, its layout and its overlays, two graphs aligned, and the sets and chains asked of a graph.
//!
//! Of what that line names, the crate holds today the builder, the
//! snapshot, the frozen graph, the line that each edge keeps, what the
//! dotted names give, the external packages and the missing imports, the
//! view of a graph as it is followed, the components of a view and its
//! closure on some sets, linking,
//! the roots of a codebase, a file's kind and whether it is a test module,
//! the names of Python's standard
//! library, a selector's text and the set that it names on a graph, and
//! the walk: reach, dependents, imports and importers, and the chain
//! that proves an answer; an overlay, and two graphs aligned.
//!
//! [`roots`] gives what finding a codebase's roots gives, a [`Found`]:
//! the roots as given, or else each [`Project`]'s folder with how it is
//! [`Rooted`], at the roots that its file states, at those inferred
//! from its files, or passed over. The codebase's roots in their order,
//! each a [`Root`] with its [`Source`], each stated root [`Dropped`] and
//! each project passed over, a [`Passed`] with its [`Why`], are read
//! from it; or it gives why the codebase has none, an [`Unfound`]. It
//! reads no file: what a project [`States`] is given.
//!
//! [`link`] reads a [`Codebase`] as written, its files with their facts,
//! what is found of its roots and its [`LazyMode`], into a [`Builder`]:
//! each file's module name, every file that each dotted name gives, and
//! each import, its name looked up on every order of the roots that
//! counts for its file, by what each part is there, as its edges, an edge into an external package
//! or a missing import, each with the line on which its statement starts.
//!
//! A [`Builder`] takes a graph's content in any order: each file with its
//! path and its [`Kind`]; each edge from a file to a file with its manner,
//! which is its [`Certainty`], when its target [`Loads`] and the label of
//! its mechanism; each unit with its files; each file's module name, and
//! what each further dotted name gives, a file or a package with no file;
//! each edge into an external package; and each missing import. An edge,
//! an edge into an external package and a missing import are each given
//! with the line of the statement that gives them, or with none, and
//! each keeps the least line that it was given with as it is kept:
//! [`Graph::line`], [`Graph::external_line`] and [`Graph::missing_line`]
//! answer it, and an edge's line is no part of what tells two edges
//! apart. [`Builder::freeze`] gives a [`Snapshot`]: one run of bytes, the
//! same for the same content whatever order it was given in, or a
//! [`BuildError`] for what makes no graph.
//!
//! [`kind`] reads a file's kind from its path alone: a test file by its
//! name, or by a folder `tests` on its path.
//!
//! [`standard_library`] says whether an import root is of Python's
//! standard library, from the name alone.
//!
//! A [`Graph`] reads a snapshot's bytes in place and never changes them:
//! [`Graph::of`] reads a [`Snapshot`]: what a freeze gave, or any bytes
//! that [`Snapshot::open`] has held to everything that reading relies on,
//! those read from a file among them; bytes that are no snapshot are an
//! [`OpenError`]. A snapshot states the [`Version`] of its layout: a reader
//! reads its own major alone, and every minor of it.
//!
//! A [`View`] reads a graph as the certain graph or the possible one, and
//! follows its edges up to a [`Point`] and of the mechanisms that a
//! [`Followed`] names, between any two files, two source files, or two
//! files of a set, [`View::within`], and without the edges that a [`Cut`]
//! holds, [`View::without`]. Its [`Components`] are the largest
//! sets of files each of which reaches every other, in the order of their
//! paths; [`Condensed`] numbers them sinks first, so that every edge goes
//! to the same component or a smaller number. Its [`Closure`] on some sets
//! says which of them each file reaches, from one walk of the components,
//! sinks first, and [`Closure::reached`] the sets that one file reaches.
//!
//! The graph keeps what each dotted name gives, a [`Given`] that whoever
//! built the graph said, one file, [`Several`] or a package with no file,
//! and each file's module name, one of the names that give it;
//! [`Graph::resolve`] finds the longest prefix of a name that gives
//! something. Beside the content, a builder keeps each name that several
//! files bear, a [`Borne`] with its [`Way`]. An [`External`] is an edge into an external
//! package, a node that is no file, and a [`Missing`] a missing import;
//! no view follows either.
//!
//! A [`Selector`] is read from its text, and displays as its canonical
//! form; a text that writes none is a [`Refusal`] at a byte, for a
//! [`Reason`]. A [`Set`] is what a selector names: some files and external
//! packages of a graph, or some of its units. [`Selector::set`] asks a
//! selector of a graph, read at each sign as its [`Signs`] say, with the
//! member in hand, a [`Binding`], or none; where it names `self` with none
//! in hand, it names no set, [`Unbound`]. Its reach and dependents walk the
//! edges that a view follows and those into external packages, by the
//! routes that avoid a set's steps, never their ends.
//! [`Selector::set_within`] asks it of the graph of some files alone, a
//! universe. [`Selector::positions`] gives each [`Position`] of a selector
//! with the [`Sign`] of its place, and [`Selector::outline`] its [`Outline`]:
//! the atom that it is, or a union or an `except` with its operands.
//!
//! [`Graph::witness`] gives the [`Witness`] from one set to another: the
//! chain on the certain graph followed, and else on the possible one, from
//! its first [`Node`], each [`Hop`] the first of the edges that join its
//! two nodes, ending at a file or at an external package;
//! [`View::witness`] gives it on a view, and [`View::witnesses`] to each
//! node of a set, from one search; [`View::chains`] gives the chains on
//! the view's own graph alone.
//! [`Graph::reached`] gives what a question's reach or dependents holds,
//! by its [`Direction`]: [`Reached`], every file and external package of
//! the possible graph's answer, each with its [`Certainty`].
//!
//! A graph is of one [`Role`], [`Base`] or [`Head`], and so is each
//! [`FileId`], [`MechanismId`], [`UnitId`] and [`ExternalId`] that it
//! gives, so that an id of one role is never given to the graph of the
//! other.
//!
//! An [`Overlay`] is what a caller assumes of a graph: imports cut,
//! imports and files added, files removed, a file's edges, missing imports
//! and module name given, and what a name [`Gives`]. [`Graph::overlaid`]
//! writes the snapshot of the graph that it assumes, byte for byte what a freeze of that graph's
//! content writes, or gives an [`OverlayError`]. An [`Alignment`] pairs
//! the files of a base and a head by their paths, and across the moves
//! that [`Alignment::moved`] gives it, the one bridge between their ids;
//! [`Alignment::packages`] pairs their external packages by
//! their names, as [`Packages`], and [`Alignment::difference`] gives their
//! [`Difference`]: the edges that each holds and the other does not.
//!
//! # Examples
//!
//! ```
//! use ordy_graph::{Builder, Certainty, Given, Graph, Head, Kind, Loads, Snapshot};
//!
//! let mut builder = Builder::default();
//! builder.file("billing/ledger.py", Kind::Source);
//! builder.file("app.py", Kind::Source);
//! builder.module("billing/ledger.py", "billing.ledger");
//! builder.package("billing");
//! builder.edge(
//!     "app.py",
//!     "billing/ledger.py",
//!     Certainty::Certain,
//!     Loads::AtImport,
//!     "import statement",
//!     None,
//! );
//! let snapshot = builder.freeze()?;
//!
//! let kept = Snapshot::open(snapshot.into_bytes())?;
//! let graph: Graph<'_, Head> = Graph::of(&kept);
//! let app = graph.file("app.py").ok_or("the graph holds the file")?;
//! let loaded: Vec<_> = graph
//!     .edges_from(app)
//!     .filter_map(|edge| graph.path(edge.to))
//!     .collect();
//! let resolved = graph
//!     .resolve("billing.ledger.Entry")
//!     .ok_or("the name resolves")?;
//!
//! assert_eq!(loaded, ["billing/ledger.py"]);
//! assert_eq!((resolved.module(), resolved.dropped()), ("billing.ledger", 1));
//! assert_eq!(Some(resolved.given()), graph.file("billing/ledger.py").map(Given::File));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod algo;
mod aligned;
mod build;
mod edge;
mod graph;
mod id;
mod kind;
mod line;
mod link;
mod name;
mod overlay;
mod roots;
mod row;
mod select;
mod snapshot;
mod spread;
mod stdlib;
mod view;

pub use algo::{Direction, Hop, Node, Reached, Witness};
pub use aligned::{Alignment, Carried, Difference, Packages};
pub use build::{
    AskedBy, Borne, BuildError, Builder, Declarations, DeclaredLoad, Ignored, Statements,
    UnresolvedCall, Way,
};
pub use edge::{Certainty, Edge, Loads, Means};
/// The class that Python raises for an import's failure, which [`Fails`]
/// keeps (2.60 of `docs/spec/graph.md`).
pub use facts::Raised;
pub use graph::{
    Declared, Edges, External, Fails, Forest, Given, Graph, Missing, MissingAt, Resolved, Several,
    StubsLeft, Tangled,
};
pub use id::{Base, ExternalId, FileId, Head, MechanismId, Role, UnitId};
pub use kind::{Kind, kind, test_module};
pub use link::{
    Asks, BASEDIR, CONFTEST, Codebase, DECLARED, DISCOVERY, Declaring, Entering, IMPORT_STATEMENT,
    LINKER, LINKER_READS, LazyMode, MECHANISMS, Missed, Moves, NameLayer, PARENT_PACKAGE, PROGRAM,
    PathChange, Relinked, Relinking, Row, Rows, STRING, TOP, Twice, Within, Written, basedirs,
    extends_its_path, head_overlay, link, link_ignoring, link_spread, may_move, moves, nameable,
    names_moved, read_alike,
};
pub use overlay::{Gives, Overlay, OverlayError};
pub use roots::{
    Dropped, Found, Passed, Project, Root, Rooted, Source, StatedRoot, States, Unfound, Why, roots,
};
pub use select::{
    Atoms, Binding, Outline, Place, Position, Reason, Refusal, Selector, Set, Sign, Signs, Unbound,
};
pub use snapshot::{Fault, OpenError, Section, Snapshot, VERSION, Version};
pub use spread::{InTurn, Spread};
pub use stdlib::standard_library;
pub use view::{Closure, Components, Condensed, Cut, Followed, Joined, Point, View};
