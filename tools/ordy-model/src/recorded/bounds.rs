// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded answers on which a reading under given roots and Python differ by a statement of `docs/spec/graph.md`: one list, each entry with the statement that says why and with exactly what the reading gives more and less than Python's answer does.

use crate::graph::Certainty;

use super::expected::Gives;

/// The statement that says why a reading and Python differ on an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum States {
    /// 2.24: whether the file of `a.b` makes the name `c` is read from its
    /// text, and the edge to `a.b.c` is then possible, whether Python
    /// loads that module or never does.
    Makes,
    /// 2.37, and section 5's line on what an `__init__.py` assigns to
    /// `__path__`: what is assigned is not read, nor whether a run takes
    /// the block that holds the assignment.
    Assigned,
    /// 2.19, and section 5's line on a statement that names a package's
    /// file by the word `__init__`, which Python loads a second time.
    InitWord,
}

/// One thing that a file's statement gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    /// An edge of this certainty to the file at this path; a possible one
    /// is an edge that is possible alone.
    Edge(Certainty, &'static str),
    /// The external package of this dotted name.
    External(&'static str),
    /// The missing import of this name.
    Missing(&'static str),
}

/// One difference between a reading and what Python's answer gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Differs {
    /// The reading gives it, and Python's answer does not.
    More(Given),
    /// Python's answer gives it, and the reading does not.
    Less(Given),
}

/// One bound: a file asked of a tree, whose answer differs on every order
/// of the tree's roots, the statement that says why, and the whole
/// difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    /// The tree's name.
    pub tree: &'static str,
    /// The file asked.
    pub file: &'static str,
    /// The statement.
    pub states: States,
    /// Each thing that the reading gives more or less than Python's
    /// answer does, and it gives nothing else otherwise.
    pub differs: &'static [Differs],
}

/// A certain edge to the file at `path`.
const fn certain(path: &'static str) -> Given {
    Given::Edge(Certainty::Certain, path)
}

/// An edge to the file at `path` that is possible alone.
const fn possible(path: &'static str) -> Given {
    Given::Edge(Certainty::Possible, path)
}

/// Every bound that a recorded answer meets. What [`super::expected`]
/// gives of the recorded answer, with the entry's difference applied, is
/// what a reading gives. The tests that hold a reading to the recorded
/// answers fail for a reading that differs otherwise, for an entry that
/// names an answer on which the reading does not differ so, and for a
/// recorded answer that GIVES another thing: an answer is held by what
/// [`super::expected`] makes of it, the files that Python holds as a set
/// and the kind of its error with the name that the error carries, and
/// not by its bytes, so that a file written twice, two files in another
/// order, and one error for another that a reading takes alike, change
/// nothing here. The recorder's check form alone holds an answer's bytes.
pub const BOUNDS: &[Bound] = &[
    // `import p.__init__`: Python loads the package's file once more, under
    // that name, and raises nothing; the reading writes a missing import.
    of(
        "forms",
        "d/u16.py",
        States::InitWord,
        &[Differs::More(Given::Missing("p.__init__"))],
    ),
    // `from p import c`, of a package whose file binds `c` by an
    // assignment: Python never loads the module `p.c`, and the reading
    // gives a possible edge to it.
    of(
        "what-an-init-makes",
        "d/u1.py",
        States::Makes,
        &[Differs::More(possible("a/p/c.py"))],
    ),
    // Of one whose file holds a star import that binds no `c`: Python
    // loads the module, and the reading's edge to it is possible.
    of(
        "what-an-init-makes",
        "d/u3.py",
        States::Makes,
        &[
            Differs::Less(certain("a/s/c.py")),
            Differs::More(possible("a/s/c.py")),
        ],
    ),
    // Of one whose file binds `__getattr__`, which answers for no name:
    // Python loads the module, and the reading's edge to it is possible.
    of(
        "what-an-init-makes",
        "d/u5.py",
        States::Makes,
        &[
            Differs::Less(certain("a/g/c.py")),
            Differs::More(possible("a/g/c.py")),
        ],
    ),
    // Of one whose file binds `c` by a definition: never loaded.
    of(
        "what-an-init-makes",
        "d/u7.py",
        States::Makes,
        &[Differs::More(possible("a/w/c.py"))],
    ),
    // Of one whose file binds `c` by an import of another module: never
    // loaded.
    of(
        "what-an-init-makes",
        "d/u8.py",
        States::Makes,
        &[Differs::More(possible("a/v/c.py"))],
    ),
    // An assignment in an `except` clause that the run does not take:
    // Python holds a regular package, and finds no module in another
    // folder of the package's name. The reading takes that folder for a
    // portion, gives a certain edge to its module, and names no external
    // package for a part that the package lacks.
    of(
        "path-assigned",
        "d/u05.py",
        States::Assigned,
        &[
            Differs::More(certain("b/in_except/only.py")),
            Differs::Less(Given::External("in_except.only")),
        ],
    ),
    // An assignment of the path as it stands, which adds no folder: the
    // same of its module.
    of(
        "path-assigned",
        "d/u10.py",
        States::Assigned,
        &[
            Differs::More(certain("b/itself/only.py")),
            Differs::Less(Given::External("itself.only")),
        ],
    ),
];

/// Returns the bound that names `file` of `tree`.
const fn of(
    tree: &'static str,
    file: &'static str,
    states: States,
    differs: &'static [Differs],
) -> Bound {
    Bound {
        tree,
        file,
        states,
        differs,
    }
}

impl Bound {
    /// Returns what a reading gives where it differs from `python`, what
    /// Python's answer gives, exactly as this bound states: each thing
    /// more put in, and each thing less taken out. None where the bound
    /// states no difference, a thing more that Python's answer gives
    /// already, or a thing less that it does not give: such a bound says
    /// nothing true of that answer.
    #[must_use]
    pub fn applied(&self, python: &Gives) -> Option<Gives> {
        let mut reading = python.clone();
        for differs in self.differs {
            let (given, more) = match differs {
                Differs::More(given) => (given, true),
                Differs::Less(given) => (given, false),
            };
            let (among, name) = match given {
                Given::Edge(Certainty::Certain, path) => (&mut reading.certain, path),
                Given::Edge(Certainty::Possible, path) => (&mut reading.possible, path),
                Given::External(name) => (&mut reading.external, name),
                Given::Missing(name) => (&mut reading.missing, name),
            };
            let moved = if more {
                among.insert((*name).to_owned())
            } else {
                among.remove(*name)
            };
            if !moved {
                return None;
            }
        }
        (!self.differs.is_empty()).then_some(reading)
    }
}

/// Returns the bound that names the file `file` of the tree `tree`, with
/// its place in [`BOUNDS`].
#[must_use]
pub fn bound(tree: &str, file: &str) -> Option<(usize, &'static Bound)> {
    let named = |(_, bound): &(usize, &Bound)| bound.tree == tree && bound.file == file;
    BOUNDS.iter().enumerate().find(named)
}
