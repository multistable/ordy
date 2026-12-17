// SPDX-License-Identifier: MIT OR Apache-2.0
//! A dotted name looked up as a tree of choices, with no order of the roots gone over: at each part the first holder among the places that are known to stand first, or else each holder among the rest, as a choice that assumes its root before the others', kept while an allowed order stands so (2.19, 2.20, 2.36 to 2.38 and 2.54 of `docs/spec/graph.md`).

use std::ops::Bound;

use crate::graph::{File, Files};

use super::super::codebase::Codebase;
use super::super::order::{Allowed, Assumed};
use super::super::roots::joined;

/// The name that an `__init__.py` binds where it extends its path (2.37).
const PATH: &str = "__path__";

/// What a file that holds a part is (2.19, 2.20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::written) enum Kind {
    /// A module, which is no package.
    Module,
    /// The `__init__.py` of a regular package: it does not extend its
    /// path.
    Regular,
    /// The `__init__.py` of a namespace package: it extends its path
    /// (2.37).
    Extends,
}

/// One part of a name as an order takes it: the file that holds it, with
/// what that file is; or none for a package with no file, folders with no
/// `__init__.py`.
pub(in crate::written) type Part = Option<(Kind, File)>;

/// Returns whether `part` is a namespace package (2.20): one whose
/// `__init__.py` extends its path, or a package with no file.
pub(in crate::written) fn namespace(part: &Part) -> bool {
    match part {
        None | Some((Kind::Extends, _)) => true,
        Some((Kind::Module | Kind::Regular, _)) => false,
    }
}

/// One place in which a part is looked up: a root, or a folder of a
/// package, with the root that it stands under, by its place among the
/// roots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::written) struct Place {
    /// The folder.
    folder: String,
    /// The root that it stands under.
    root: usize,
}

/// The places in which a part is looked up, as far as their order is
/// known: those that stand first on every order that a walk assumes, in
/// their order, each the folder of an `__init__.py` that ran or a folder
/// that such a package's path holds before the rest; and the rest, which
/// stand after them in the order of their roots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::written) struct Path {
    /// The places known to stand first, in their order.
    first: Vec<Place>,
    /// The other places.
    rest: Vec<Place>,
}

/// One way in which an allowed order takes a name (2.54).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::written) struct Way {
    /// What each part taken is, in the name's order.
    pub(in crate::written) taken: Vec<Part>,
    /// Whether the part after the last one taken gives nothing.
    pub(in crate::written) lacks: bool,
    /// Where a part after the last one taken is looked up.
    path: Path,
    /// What the way assumes of the order.
    pub(in crate::written) assumed: Assumed,
}

impl Way {
    /// Returns whether the name gives `file` on this way: every part is
    /// taken, and that file holds the last.
    pub(in crate::written) fn gives(&self, file: &str) -> bool {
        let last = self.taken.last().and_then(Option::as_ref);
        !self.lacks && last.is_some_and(|(_, held)| held == file)
    }

    /// Returns this way as that of the name less its last part, which
    /// gave nothing.
    pub(in crate::written) fn before_it_lacks(&self) -> Self {
        Self {
            lacks: false,
            ..self.clone()
        }
    }

    /// Returns the paths at which the file of the part of `parts` that
    /// gives nothing on this way would stand (2.68): in the folder of each
    /// place where it is looked up, `part.py` and `part/__init__.py`. None
    /// on a way that takes each part, and for a part that is empty, the
    /// first of a relative name that goes beyond the top of its package.
    pub(in crate::written) fn would_be(&self, parts: &[&str]) -> Vec<String> {
        let lacking = parts.get(self.taken.len()).filter(|_| self.lacks);
        let Some(part) = lacking.filter(|part| !part.is_empty()) else {
            return Vec::new();
        };
        let places = self.path.first.iter().chain(&self.path.rest);
        places
            .flat_map(|place| {
                [
                    joined(&place.folder, &format!("{part}.py")),
                    joined(&place.folder, &format!("{part}/__init__.py")),
                ]
            })
            .collect()
    }
}

/// A codebase's files with the orders of its roots that are allowed: what
/// a name is looked up in.
pub(in crate::written) struct Walker<'c> {
    /// The codebase.
    pub(in crate::written) codebase: &'c Codebase,
    /// Its files, as a set.
    pub(in crate::written) files: &'c Files,
    /// The allowed orders.
    pub(in crate::written) allowed: &'c Allowed,
}

/// One place that holds something of a part, with the folder or the file
/// that it holds there.
type Held = (Place, Part);

/// Returns `held` with what its file is, where it holds a package or a
/// module, and none where it holds a folder with no `__init__.py`.
fn holder(held: &Held) -> Option<(&Held, Kind)> {
    held.1.as_ref().map(|(kind, _)| (held, *kind))
}

/// Returns the places of `held` in which a package of several folders
/// has a portion (2.38), other than `but`: those that hold a package or
/// a folder with no `__init__.py`, and none that holds a module.
fn portions(held: &[Held], but: Option<&Place>) -> Vec<Place> {
    let portion =
        |(place, part): &&Held| Some(place) != but && !matches!(part, Some((Kind::Module, _)));
    let portions = held.iter().filter(portion);
    portions.map(|(place, _)| place.clone()).collect()
}

/// Returns where the part after one that `chosen` holds is looked up
/// (2.20, 2.38): nowhere for a module; in the one folder of a regular
/// package; and, for a package that extends its path, in its own folder
/// first and then in each other portion, those of `first` before those
/// of `rest`.
fn below(chosen: &Place, kind: Kind, first: &[Held], rest: &[Held]) -> Path {
    match kind {
        Kind::Module => Path::default(),
        Kind::Regular => Path {
            first: vec![chosen.clone()],
            rest: Vec::new(),
        },
        Kind::Extends => {
            let mut leads = vec![chosen.clone()];
            leads.extend(portions(first, Some(chosen)));
            Path {
                first: leads,
                rest: portions(rest, Some(chosen)),
            }
        }
    }
}

impl Walker<'_> {
    /// Returns what `part` is in `place` (2.19), with the folder of that
    /// name there: the package `part/__init__.py`, regular or one that
    /// extends its path, by whether the codebase gives `__path__` among
    /// the names that the file binds (2.37); or else the module
    /// `part.py`; or else a folder under which a file stands; and `None`
    /// where the place holds none of them.
    fn stands(&self, place: &Place, part: &str) -> Option<Held> {
        let folder = joined(&place.folder, part);
        let init = format!("{folder}/__init__.py");
        let module = format!("{folder}.py");
        let inside = format!("{folder}/");
        let from = (Bound::Included(inside.as_str()), Bound::Unbounded);
        let mut under = self.files.range::<str, _>(from);
        let held = if self.files.contains(&init) {
            let extends = self.codebase.binds(&init, PATH);
            let kind = if extends {
                Kind::Extends
            } else {
                Kind::Regular
            };
            Some((kind, init))
        } else if self.files.contains(&module) {
            Some((Kind::Module, module))
        } else if under.next().is_some_and(|file| file.starts_with(&inside)) {
            None
        } else {
            return None;
        };
        let root = place.root;
        Some((Place { folder, root }, held))
    }

    /// Returns each way in which an order of `assumed` takes the part
    /// `name` in `path`, with where the next part is looked up and what
    /// is then assumed (2.20, 2.38). The first place known to stand first
    /// that holds a package or a module decides, on every such order.
    /// Where none does, each of the other places that holds one decides
    /// on the orders that have its root before the roots of the others
    /// that hold one, and is kept where an allowed order stands so. Where
    /// no place holds a package or a module, the folders with no
    /// `__init__.py` are one package with no file, in the places' order.
    /// Nothing where no place holds anything, and for the part
    /// `__init__` and an empty one.
    fn part(&self, path: &Path, name: &str, assumed: &Assumed) -> Vec<(Part, Path, Assumed)> {
        if name.is_empty() || name == "__init__" {
            return Vec::new();
        }
        let held = |place: &Place| self.stands(place, name);
        let first: Vec<Held> = path.first.iter().filter_map(held).collect();
        let rest: Vec<Held> = path.rest.iter().filter_map(held).collect();
        if let Some(((place, part), kind)) = first.iter().find_map(holder) {
            let next = below(place, kind, &first, &rest);
            return vec![(part.clone(), next, assumed.clone())];
        }
        let holders: Vec<(&Held, Kind)> = rest.iter().filter_map(holder).collect();
        if holders.is_empty() && first.len() + rest.len() > 0 {
            let folders = Path {
                first: portions(&first, None),
                rest: portions(&rest, None),
            };
            return vec![(None, folders, assumed.clone())];
        }
        let mut taken = Vec::new();
        for ((place, part), kind) in &holders {
            let others = holders.iter().map(|((other, _), _)| other.root);
            let mut more = assumed.clone();
            more.extend(
                others
                    .filter(|other| *other != place.root)
                    .map(|other| (place.root, other)),
            );
            if self.allowed.admits(&more) {
                taken.push((part.clone(), below(place, *kind, &first, &rest), more));
            }
        }
        taken
    }

    /// Returns each way in which an order of `assumed` takes the dotted
    /// name of `parts`: its first part looked up in the roots, and each
    /// later part where the part before it says, up to the first part
    /// that gives nothing.
    pub(in crate::written) fn ways(&self, parts: &[&str], assumed: &Assumed) -> Vec<Way> {
        let roots = self.allowed.roots.iter().enumerate();
        let roots = roots.map(|(root, held)| Place {
            folder: held.folder.clone(),
            root,
        });
        let mut ways = vec![Way {
            taken: Vec::new(),
            lacks: false,
            path: Path {
                first: Vec::new(),
                rest: roots.collect(),
            },
            assumed: assumed.clone(),
        }];
        for part in parts {
            let mut longer = Vec::new();
            for way in ways {
                let steps = if way.lacks {
                    Vec::new()
                } else {
                    self.part(&way.path, part, &way.assumed)
                };
                if steps.is_empty() {
                    longer.push(Way { lacks: true, ..way });
                    continue;
                }
                for (part, path, assumed) in steps {
                    let taken = [way.taken.as_slice(), &[part]].concat();
                    longer.push(Way {
                        taken,
                        lacks: false,
                        path,
                        assumed,
                    });
                }
            }
            ways = longer;
        }
        ways
    }

    /// Returns how many places hold an `__init__.py` among those in
    /// which a part after the last of `way` is looked up: the portions
    /// of a namespace package that hold one (2.38).
    pub(in crate::written) fn with_a_file(&self, way: &Way) -> usize {
        let places = way.path.first.iter().chain(&way.path.rest);
        let holds = |place: &&Place| self.files.contains(&joined(&place.folder, "__init__.py"));
        places.filter(holds).count()
    }
}
