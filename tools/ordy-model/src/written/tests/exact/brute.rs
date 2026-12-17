// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rule read a second time, by going over every order of the roots that is allowed: each file's statement read on each order alone, by the model's reading under roots given in that order, and the orders that count folded as 2.36 and 2.56 to 2.58 of `docs/spec/graph.md` say.
//!
//! Nothing here calls the lookup where no root is given: a codebase is
//! read under the roots given in one order, once for each order, and the
//! orders that are allowed, those that count, and what an edge and a
//! failing statement are over them, are worked here.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::Certainty;
use crate::recorded::orders_of;

use super::super::super::{
    AsRead, Bound, Codebase, Found, Given, Import, Imported, Origin, look_up, module_name, read,
};
use super::drawn::Drawn;

/// What one file's statement gives where no root is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Folded {
    /// The file's module name.
    pub(super) module: Option<String>,
    /// Each edge of the file, by its target and its label, with how sure
    /// it is.
    pub(super) edges: BTreeMap<(String, String), Certainty>,
    /// The external packages that the statement names.
    pub(super) external: BTreeSet<String>,
    /// The missing imports that it writes.
    pub(super) missing: BTreeSet<String>,
}

/// What going over the orders found of one file's statement, beside what
/// it gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Told {
    /// How many orders are allowed.
    pub(super) allowed: usize,
    /// How many of them count.
    pub(super) counted: usize,
    /// How many different things the orders that count give.
    pub(super) outcomes: usize,
    /// Whether the projects stand in any order for the statement.
    pub(super) any_order: bool,
    /// On how many of the orders that count the statement fails closed.
    pub(super) closed: usize,
    /// On how many of them it fails open.
    pub(super) open: usize,
    /// Whether some file is the target of an edge that one order that
    /// counts reads as certain and another as possible (2.24).
    pub(super) sure_on_some: bool,
}

/// One order of the roots, with the codebase read under the roots given
/// in that order.
pub(super) struct Run {
    /// The codebase under those roots.
    codebase: Codebase,
    /// What the model reads of it.
    read: AsRead,
}

/// Every order of a drawn codebase's roots in which each project gives
/// its roots together and in its own order, with the project that stands
/// first on it.
pub(super) struct Orders {
    /// Each order of the projects, by the project that stands first,
    /// with the place of its order of the roots among the runs.
    of_projects: Vec<(usize, usize)>,
    /// One run for each order of the roots.
    runs: Vec<Run>,
}

/// Returns what the statement of `file` gives in `read`, a codebase read
/// under given roots: its edges, its external packages and its missing
/// imports.
pub(super) fn on_one(read: &AsRead, file: &str) -> Folded {
    let edges = read.edges.iter().filter(|edge| edge.from == file);
    let external = read.external.iter().filter(|edge| edge.file == file);
    let missing = read.missing.iter().filter(|import| import.file == file);
    Folded {
        module: None,
        edges: edges
            .map(|edge| ((edge.to.clone(), edge.mechanism.clone()), edge.certainty))
            .collect(),
        external: external.map(|edge| edge.package.clone()).collect(),
        missing: missing.map(|import| import.name.clone()).collect(),
    }
}

/// Returns `imported`, written in the file at `path` that runs as
/// `module`, with its module named from the top (2.23); `Err` holds the
/// missing import's name where its level names nothing: the dots, the
/// module after them and the name imported (2.27).
fn from_the_top(imported: &Imported, path: &str, module: Option<&str>) -> Result<Imported, String> {
    let (origin, name) = match imported {
        Imported::Module { .. } => return Ok(imported.clone()),
        Imported::Name { origin, name } => (origin, Some(name)),
        Imported::Star { origin } => (origin, None),
    };
    let Origin::Relative {
        level,
        module: after,
    } = origin
    else {
        return Ok(imported.clone());
    };
    let dots = ".".repeat(usize::try_from(level.get()).unwrap());
    let after = after.clone().unwrap_or_default();
    let by_its_dots = match name {
        Some(name) if after.is_empty() => format!("{dots}{name}"),
        Some(name) => format!("{dots}{after}.{name}"),
        None => format!("{dots}{after}"),
    };
    let mut package: Vec<&str> = module.map_or_default(|name| name.split('.').collect());
    if !path.ends_with("/__init__.py") {
        package.pop();
    }
    let dropped = dots.len() - 1;
    if package.len() <= dropped {
        return Err(by_its_dots);
    }
    package.truncate(package.len() - dropped);
    package.extend(after.split('.').filter(|part| !part.is_empty()));
    let origin = Origin::Absolute {
        module: package.join("."),
    };
    Ok(match name {
        Some(name) => Imported::Name {
            origin,
            name: name.clone(),
        },
        None => Imported::Star { origin },
    })
}

/// Returns the parts of the dotted name that `imported`, named from the
/// top, asks for: the module's, and then the name that a `from`
/// statement imports.
fn asked(imported: &Imported) -> Vec<String> {
    let (origin, name) = match imported {
        Imported::Module { module } => return module.split('.').map(str::to_owned).collect(),
        Imported::Name { origin, name } => (origin, Some(name.clone())),
        Imported::Star { origin } => (origin, None),
    };
    let Origin::Absolute { module } = origin else {
        return Vec::new();
    };
    module.split('.').map(str::to_owned).chain(name).collect()
}

impl Orders {
    /// Returns every order of the roots of `drawn`, each with the
    /// codebase read under the roots given so.
    pub(super) fn of(drawn: &Drawn) -> Self {
        let mut flat: Vec<Vec<String>> = Vec::new();
        let mut of_projects = Vec::new();
        for order in orders_of(drawn.projects.len()) {
            let mut roots: Vec<String> = Vec::new();
            for root in order.iter().flat_map(|project| &drawn.projects[*project].1) {
                if !roots.contains(root) {
                    roots.push(root.clone());
                }
            }
            let known = flat.iter().position(|one| *one == roots);
            let at = known.unwrap_or(flat.len());
            if at == flat.len() {
                flat.push(roots);
            }
            of_projects.push((order[0], at));
        }
        let run = |order: Vec<String>| {
            let codebase = drawn.codebase(Found::Given(order));
            let read = read(&codebase);
            Run { codebase, read }
        };
        Self {
            of_projects,
            runs: flat.into_iter().map(run).collect(),
        }
    }

    /// Returns each order of the roots that has the project `first`
    /// first, or every order where it names none.
    fn allowed(&self, first: Option<usize>) -> Vec<&Run> {
        let leads = |(leads, _): &&(usize, usize)| first.is_none_or(|first| first == *leads);
        let led = self.of_projects.iter().filter(leads);
        let runs: BTreeSet<usize> = led.map(|(_, at)| *at).collect();
        runs.into_iter().map(|at| &self.runs[at]).collect()
    }
}

/// Returns whether, on the order of `run`, the name of `parts` passes
/// through a namespace package of which at least two roots of `drawn`
/// hold an `__init__.py` and at least two projects give such a root
/// (2.59): a prefix of the name gives an `__init__.py` that extends its
/// path, with only such files and packages with no file before it, and
/// so many roots hold an `__init__.py` of that prefix.
fn passes_through(drawn: &Drawn, parts: &[String], file: &str, run: &Run) -> bool {
    for count in 1..=parts.len() {
        let prefix = &parts[..count];
        let looked = look_up(&prefix.join("."), file, &run.codebase);
        let init = match looked.first().map(|looked| &looked.gives) {
            None | Some(Given::Nothing) => return false,
            Some(Given::Package) => continue,
            Some(Given::File(path)) => path.clone(),
        };
        let extends = |binding: &Bound| binding.file == init && binding.name == "__path__";
        let extends = drawn.binds.iter().any(extends);
        if !init.ends_with("/__init__.py") || !extends {
            return false;
        }
        let below = format!("{}/__init__.py", prefix.join("/"));
        let holds = |root: &&String| drawn.files.contains(&format!("{root}/{below}"));
        let holders: Vec<&String> = drawn.roots().into_iter().filter(holds).collect();
        let gives =
            |(_, roots): &&(String, Vec<String>)| holders.iter().any(|root| roots.contains(root));
        if holders.len() > 1 && drawn.projects.iter().filter(gives).count() > 1 {
            return true;
        }
    }
    false
}

/// Returns what the statement `imported` of `file`, a file that runs as
/// `module`, gives on the order of `run`: read from the run where the
/// statement names its module from the top, and otherwise from the same
/// codebase read with the statement so named; a level that names nothing
/// writes its missing import.
fn on_order(run: &Run, file: &str, imported: &Imported, module: Option<&str>) -> Folded {
    let named = match from_the_top(imported, file, module) {
        Ok(named) => named,
        Err(by_its_dots) => {
            return Folded {
                missing: BTreeSet::from([by_its_dots]),
                ..Folded::default()
            };
        }
    };
    if named == *imported {
        return on_one(&run.read, file);
    }
    let mut codebase = run.codebase.clone();
    for (holder, import) in &mut codebase.imports {
        if holder == file {
            *import = Import {
                imported: named.clone(),
                ..import.clone()
            };
        }
    }
    on_one(&read(&codebase), file)
}

/// Returns what the statement of `file` gives where no root is given,
/// by going over `orders`, every order of the roots of `drawn`, and what
/// that found. The file's module name is its name of fewest parts among
/// those by which an order with its own project first gives it (1.10).
/// The orders allowed are those with its own project first, or every
/// order where the name passes through a namespace package of several
/// `__init__.py` on one of those that counts (2.59); an order counts
/// where it gives the file for its module name, and every order for a
/// file that has none (2.56). An edge is certain where every order that
/// counts gives a certain edge to its file, and possible otherwise
/// (2.57). A statement that fails on every order that counts names each
/// external package that one names, or writes each missing import where
/// none names any (2.58).
pub(super) fn folded(drawn: &Drawn, orders: &Orders, file: &str) -> (Folded, Told) {
    let own_first = orders.allowed(drawn.own(file));
    let names = own_first
        .iter()
        .filter_map(|run| module_name(file, &run.codebase));
    let module = names.min_by_key(|name| name.split('.').count());
    let counts = |run: &&&Run| {
        let outcomes = |name: &String| look_up(name, file, &run.codebase);
        let outcomes = module.as_ref().map_or_default(outcomes);
        let itself = Given::File(file.to_owned());
        module.is_none() || outcomes.iter().any(|looked| looked.gives == itself)
    };
    let mut folded = Folded {
        module: module.clone(),
        ..Folded::default()
    };
    let Some((_, imported)) = drawn.imports.iter().find(|(holder, _)| holder == file) else {
        return (folded, Told::default());
    };
    let absolute = from_the_top(imported, file, module.as_deref());
    let parts = absolute.map_or_default(|absolute| asked(&absolute));
    let passes = |run: &&Run| passes_through(drawn, &parts, file, run);
    let any_order = own_first.iter().filter(counts).any(passes);
    let allowed = if any_order {
        orders.allowed(None)
    } else {
        own_first
    };
    let counted = allowed.iter().filter(counts);
    let each: Vec<Folded> = counted
        .map(|run| on_order(run, file, imported, module.as_deref()))
        .collect();
    let sure = |target: &String| {
        let certain = |one: &Folded| {
            let mut to = one.edges.iter().filter(|((to, _), _)| to == target);
            to.any(|(_, sure)| *sure == Certainty::Certain)
        };
        each.iter().all(certain)
    };
    for (to, label) in each.iter().flat_map(|one| one.edges.keys()) {
        let certainty = if sure(to) {
            Certainty::Certain
        } else {
            Certainty::Possible
        };
        folded.edges.insert((to.clone(), label.clone()), certainty);
    }
    let open = each.iter().filter(|one| !one.external.is_empty()).count();
    let closed = each.iter().filter(|one| !one.missing.is_empty()).count();
    if open + closed == each.len() {
        folded.external = each.iter().flat_map(|one| one.external.clone()).collect();
        if folded.external.is_empty() {
            folded.missing = each.iter().flat_map(|one| one.missing.clone()).collect();
        }
    }
    let mut outcomes: Vec<&Folded> = Vec::new();
    for one in &each {
        if !outcomes.contains(&one) {
            outcomes.push(one);
        }
    }
    let reads = |target: &(String, String), sure: Certainty| {
        each.iter().any(|one| one.edges.get(target) == Some(&sure))
    };
    let targets = each.iter().flat_map(|one| one.edges.keys());
    let sure_on_some = targets
        .filter(|target| reads(target, Certainty::Certain))
        .any(|target| reads(target, Certainty::Possible));
    let told = Told {
        sure_on_some,
        allowed: allowed.len(),
        counted: each.len(),
        outcomes: outcomes.len(),
        any_order,
        closed,
        open,
    };
    (folded, told)
}
