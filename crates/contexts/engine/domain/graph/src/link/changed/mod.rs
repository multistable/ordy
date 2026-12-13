// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files whose rows a change of a codebase's paths may move, read from the paths of both sides, the names that each file's lookups asked on the first, and the paths that the change adds, removes or edits; never from a file's bytes.
//!
//! A file moves where linking gives it other edges, other edges into
//! external packages or another module name on the second side than on
//! the first. Every such file that the change does not touch is among
//! the candidates, for one of these reasons, each a case of
//! `docs/spec/graph.md`:
//!
//! - a name moved: a path added or removed gives or hides a name (2.19);
//!   a folder comes to hold its first file of any kind or loses its last,
//!   a namespace portion gained or lost (2.20); every name beneath a basedir that one
//!   side alone has (2.77 to 2.82). The files that asked the name or a
//!   longer one are taken, and the files whose own name is it or under it;
//!   and the files that asked another name of a file that it gives on
//!   either side, since whether an edge into that file is certain, and
//!   which of its lines is kept, reads whether several files bear the name
//!   (2.3, 2.32, 2.59);
//! - an `__init__.py` added, removed or edited: what it makes, whether it
//!   extends its path (2.37) and the names under its package. Its
//!   package's name moved: the files that asked it or a name under it are
//!   taken, and the files whose own name is it or under it;
//! - an open start or a call listing modules whose package gains or loses
//!   a file beneath it (2.71 and 2.84): the files that asked it are taken.
//!   One that moves for no other reason moves only by its edges into the
//!   files beneath, and `moves` gives it apart, to be given its edges into
//!   the files added beside its own;
//! - a conftest or an `__init__.py` added or removed: pytest's edges and the
//!   parent package's (2.52 and 2.66), and the basedirs (2.77). The files
//!   beneath its folder are taken;
//! - a basedir on one side alone: the files standing beneath it are taken;
//! - a path that a child pytest is given, kept among the names asked from
//!   the top after a `/` (2.88): a file added or removed at it, or beneath
//!   it, takes the file that runs the program;
//! - a missing import on whose way stands a file that reaches at import a
//!   file whose rows move (2.62): whether it is installed may move, so the
//!   file that keeps it is taken, from the first side's graph, once the
//!   files that move for the reasons above are known (`installing`).
//!
//! A file taken that does not move costs its relinking and never an
//! answer; one that moves and is not taken would make an answer wrong,
//! which `tests/it/link/changed.rs` holds against on drawn changes and
//! on a case written by hand.
//!
//! `taken.rs` holds the rule, and the names whose entries in the table of
//! names may move (`names_moved`), none where a project gains its first
//! file standing first or loses its last, the table then read whole, `installing.rs` its last clause, `asks.rs`
//! the names asked, kept as bytes in their order and read in place,
//! `within.rs` which names a table reads, and `head.rs` the overlay that
//! writes the head from the base once the files taken are relinked on it.

mod asks;
mod head;
mod installing;
mod taken;
mod within;

pub use asks::Asks;
pub use head::head_overlay;
pub use installing::{Moves, may_move, moves};
pub use taken::{NameLayer, PathChange, basedirs, names_moved};
pub use within::Within;
