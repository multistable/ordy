// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the engine asks of the outside: a tree of files at a revision, a cache, a project's own facts, recordings, a parser and a worker.
//!
//! The engine never opens a file and never reads a repository itself: it
//! asks a trait of this crate, and an adapter of the engine's
//! `infrastructure` answers. Each trait is a folder: `port.rs` holds the
//! trait, `memory.rs` its in-memory form, which stands for the outside world
//! in tests, and the other files what the trait says in. The crate holds the
//! trait of a tree today ([`Tree`], with [`WorkingTrees`], which gives the
//! working tree at a folder, and [`Revisions`], which gives the tree at a
//! revision that a caller names), and [`read_through`], the reading of a
//! tree through its links, from its entries alone; and the trait of a
//! cache ([`Cache`], with [`Caches`], which gives the cache of a tree's
//! [`Place`]), what an earlier run kept of a tree's facts, found by a
//! file's [`Stamp`] or by its bytes' content id, and the graph of its
//! last run, kept under a [`GraphKey`], and the recording of a run that it
//! kept, under the key that the run gives. It holds the trait of what reads a
//! recording of a run from a file that a caller names ([`Recordings`]),
//! into the impact's own recording, asked by path; the worker arrives as
//! a folder beside them. It holds the trait of a parser too
//! ([`Parser`]), which reads one file's bytes into its facts, with the
//! encoding that a file declares ([`declared_encoding`]), and the
//! trait of what reads a project's file ([`Projects`]) into what it states
//! of its roots, a [`Reading`], each root a [`StatedRoot`], given what
//! stands beside the file, each a [`Beside`].
//!
//! # Examples
//!
//! ```
//! use ordy_ports::{Carried, Changes, MemoryTree, Moved, Revision, Stands, Tree, TreePath};
//!
//! let old = TreePath::new("pkg/old.py")?;
//! let new = TreePath::new("pkg/new.py")?;
//! let base = MemoryTree::new(Revision::Fixed("r1".to_owned())).with_file(old.clone(), "x = 1\n")?;
//! let head = MemoryTree::new(Revision::Fixed("r2".to_owned())).with_file(new.clone(), "x = 1\n")?;
//!
//! assert_eq!(head.bytes(&new)?, b"x = 1\n");
//! assert_eq!(head.entries()?.first().map(|entry| &entry.stands), Some(&Stands::File));
//! assert_eq!(
//!     head.changed_since(&base)?,
//!     Changes {
//!         moved: vec![Moved { from: old, to: new, carried: Carried::Whole }],
//!         ..Changes::default()
//!     }
//! );
//! # Ok::<(), ordy_ports::TreeError>(())
//! ```

mod cache;
mod parser;
mod project;
mod recording;
mod tree;

pub use cache::{
    Cache, Caches, Extent, GraphKey, Kept, MemoryCache, MemoryCaches, REVISIONS_KEPT, Stored,
};
pub use parser::{MemoryParser, Parser, declared_encoding};
pub use project::{
    Beside, Lists, MemoryProjects, NoDocument, Projects, Reading, StatedRoot, Tool, Value,
    key_written,
};
pub use recording::{Deprecated, MemoryRecordings, RecordingFile, Recordings, RecordingsError};

pub use tree::{
    Carried, Changes, DefaultBase, Entry, Ignoring, LeftOut, MemoryFolders, MemoryRevisions,
    MemoryTree, Moved, NotATree, NotThrough, OFFERED, ORIGIN, Place, ReadThrough, Revision,
    Revisions, SETTLED, Stamp, Standing, Stands, Token, Tree, TreeError, TreePath, Walked,
    WorkingTrees, is_binary, lf_ends, nanoseconds, read_through,
};
