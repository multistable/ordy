// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which tests a change owes: a selection, why each test is in it, and the policy that may only widen it.
//!
//! Of what that line names, the crate holds the tests that the change
//! touches, and those that reach a start, each with why, as
//! `docs/spec/impact.md` states them; a [`Recording`], what one recorded run
//! of the suite was seen to use, asked by path, whose uses
//! [`Change::recorded`] joins to the walk; the grounds as data, the
//! default inputs, the ceiling and how long a recording stays fresh; and a
//! repository's own [`Policy`] of selection as data, whose stage
//! [`Selection::staged`] folds in and which takes no test away.
//!
//! A [`Change`] is the graph of one base aligned with the head's, the files
//! that the change touches, and those that may load any file. Its starts
//! are the files that it touches and the files that it leaves alone whose
//! edges differ between the two graphs; [`Change::owed`] gives each test of
//! the head that it owes, an [`Owed`] with its [`Reason`], from one walk on
//! the base's graph, and [`Change::chain`] the whole [`Chain`] of one test.
//!
//! [`select`] joins what a head owes against each of its bases: a
//! [`Selection`], the tests owed, the [`Cause`]s that pull them, and the
//! touched files that no test reaches; [`Selection::widened`] the tests owed
//! only for files that may load any file, [`Widened`], with those files; and
//! [`pulled`], how many tests each such file pulls on every change.
//!
//! [`Changes`] reads a history's last changes back from its head, and says
//! of a [`Typical`] one how many tests it can affect, both counts by their
//! [`Quartiles`] and sum, [`Affected`], or why that is [`Unknown`]; and
//! the same once a file of one set loads no file of another by its name,
//! without the edges that [`taken`] takes, with [`imports_taken`].
//!
//! # Examples
//!
//! ```
//! use graph::{Alignment, Base, Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};
//! use ordy_impact::{Change, Chains, select};
//!
//! let mut builder = Builder::default();
//! builder.file("rates.py", Kind::Source);
//! builder.file("test_rates.py", Kind::Test);
//! builder.edge(
//!     "test_rates.py",
//!     "rates.py",
//!     Certainty::Certain,
//!     Loads::AtImport,
//!     "import statement",
//!     None,
//! );
//! let kept = Snapshot::open(builder.freeze()?.into_bytes())?;
//! let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&kept), Graph::of(&kept));
//!
//! let aligned = Alignment::of(base, head);
//! let change = Change::new(&aligned, ["rates.py"], []);
//! let selection = select(&head, &[change], Chains::Left);
//!
//! assert_eq!(selection.tests[0].path, "test_rates.py");
//! assert_eq!(selection.causes[0].start, "rates.py");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod change;
mod grounds;
mod owed;
mod policy;
mod pulled;
mod recording;
mod seen;
mod selection;
mod taken;
mod typical;
mod untested;
mod walk;
mod widened;

pub use change::{Change, suite};
pub use grounds::{CEILING, FRESH_FOR, Group, folder, fresh, group, module, passes};
pub use owed::{Chain, Owed, Reason, Start, Step};
pub use policy::{Declared, Owes, Paths, Policy, Staged, Stand, StandsFor};
pub use pulled::pulled;
pub use recording::{Actor, Parts, Ran, Recorded, Recording, Use, Used};
pub use seen::{Touch, Touches};
pub use selection::{Cause, Chains, Selection, select};
pub use taken::{imports_taken, taken};
pub use typical::{Affected, CHANGES, COMMITS, Changes, NEEDED, Quartiles, Typical, Unknown};
pub use widened::{Widened, Widening};
