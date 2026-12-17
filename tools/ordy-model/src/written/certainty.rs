// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether the edge of `from a.b import c` to the file of `a.b.c` is certain or possible on one outcome: what the file of `a.b` may make at its top level on each order, and what it loads at import there (2.24 and 2.52 of `docs/spec/graph.md`).

use crate::graph::{Certainty, File, Loads};

use super::codebase::{Bound, Codebase, Import, Imported};
use super::lookup::{Reading, Walker};
use super::names::{Named, names};
use super::order::Assumed;

/// The name of the function by which a module answers for a name that it
/// does not bind.
const GETATTR: &str = "__getattr__";

/// Returns whether `file` makes the name `name` at its top level
/// whatever the order (2.24): where the codebase gives the name as bound
/// there, by a definition or by an assignment, where the file binds
/// `__getattr__`, by one of those or by an import, lazy or not, and
/// where it holds a star import that stands at import.
fn defines(file: &File, name: &str, codebase: &Codebase) -> bool {
    let answers = |(holder, import): &(File, Import)| {
        let star =
            import.loads == Loads::AtImport && matches!(import.imported, Imported::Star { .. });
        holder == file && (star || import.binds.as_deref() == Some(GETATTR))
    };
    codebase.binds(file, name)
        || codebase.binds(file, GETATTR)
        || codebase.imports.iter().any(answers)
}

/// Returns whether `file` may have made the name that `import`, a
/// statement of its own, imports from a module, by the line on which
/// that statement starts: on a line above it, or on that line, the file
/// binds the name or `__getattr__`, or holds a star import that stands
/// at import, or another import of it binds the name or `__getattr__`.
/// Python then takes the name from the module and does not load what
/// the whole name gives (2.24).
fn bound_before(file: &File, import: &Import, codebase: &Codebase) -> bool {
    let Imported::Name { name, .. } = &import.imported else {
        return false;
    };
    let by_a_definition = |binding: &Bound| {
        binding.file == *file
            && binding.line <= import.line
            && (binding.name == *name || binding.name == GETATTR)
    };
    let by_an_import = |(holder, other): &(File, Import)| {
        let star =
            other.loads == Loads::AtImport && matches!(other.imported, Imported::Star { .. });
        let bound = other.binds.as_deref();
        let makes = star || bound == Some(name) || bound == Some(GETATTR);
        holder == file && other.line <= import.line && !std::ptr::eq(other, import) && makes
    };
    codebase.binds.iter().any(by_a_definition) || codebase.imports.iter().any(by_an_import)
}

/// Returns each import of `file` that binds the name `name` at its top
/// level: one that makes the name wherever it names another file than
/// the module of that name (2.24).
fn binding<'c>(file: &File, name: &str, codebase: &'c Codebase) -> Vec<&'c Imported> {
    let binds = |(holder, import): &&(File, Import)| {
        holder == file && import.binds.as_deref() == Some(name)
    };
    let own = codebase.imports.iter().filter(binds);
    own.map(|(_, import)| &import.imported).collect()
}

/// Returns whether `file` may make the name `name` at its top level
/// where no module of that name is named (2.21), in the sense in which
/// 2.24 says that a file makes a name: by a definition, by an
/// assignment, by a `__getattr__` that it binds, by a star import that
/// stands at import, or by an import that binds the name.
pub(super) fn makes(file: &File, name: &str, codebase: &Codebase) -> bool {
    defines(file, name, codebase) || !binding(file, name, codebase).is_empty()
}

/// One import of a file that stands at import: what it names, and whether
/// the file may have made the name that it imports by its line, so that
/// it loads only what it loads before the last part of its name.
type AtImport<'c> = (&'c Imported, bool);

/// Returns each way in which an order of `assumed` reads `file`, whose
/// names under the roots are `names`, the deepest root's first: as the
/// module of the first of those names by which that order gives the
/// file, or as no module, with what is then assumed (1.10).
fn runs_as<'n, 'f>(
    walker: &Walker<'_>,
    file: &str,
    names: &'n [Named<'f>],
    assumed: &Assumed,
) -> Vec<(Option<&'n Named<'f>>, Assumed)> {
    let Some((name, later)) = names.split_first() else {
        return vec![(None, assumed.clone())];
    };
    let mut runs = Vec::new();
    for way in walker.ways(&name.0, assumed) {
        if way.gives(file) {
            runs.push((Some(name), way.assumed));
        } else {
            runs.extend(runs_as(walker, file, later, &way.assumed));
        }
    }
    runs
}

/// Returns whether, on every order of `assumed`, one of `statements`
/// names the file `named` or loads it on the way, each written in a file
/// that those orders run as the module `module`; one by whose line the
/// file may have made the name that it imports loads only what it loads
/// before the last part of its name.
fn one_loads(
    walker: &Walker<'_>,
    statements: &[AtImport<'_>],
    module: Option<&Named<'_>>,
    named: &File,
    assumed: &Assumed,
) -> bool {
    let Some(((first, bound_before), later)) = statements.split_first() else {
        return false;
    };
    let Ok(readings) = walker.read_on(first, module, assumed) else {
        return one_loads(walker, later, module, named, assumed);
    };
    readings.iter().all(|reading| {
        let loads = if *bound_before {
            reading.loads_before_the_last(named)
        } else {
            reading.loads(named)
        };
        loads || one_loads(walker, later, module, named, &reading.assumed)
    })
}

/// Returns whether, on every order of `assumed`, each import of
/// `binding` names the file `named`, or else one of `statements` names
/// that file or loads it on the way: whether on none of them an import
/// of a file that those orders run as the module `module` binds a name
/// to another thing than the module in `named` while no statement of
/// the file loads that module (2.24).
fn each_names_or_one_loads(
    walker: &Walker<'_>,
    binding: &[&Imported],
    statements: &[AtImport<'_>],
    module: Option<&Named<'_>>,
    named: &File,
    assumed: &Assumed,
) -> bool {
    let Some((first, later)) = binding.split_first() else {
        return true;
    };
    let Ok(readings) = walker.read_on(first, module, assumed) else {
        return one_loads(walker, statements, module, named, assumed);
    };
    readings.iter().all(|reading| {
        if reading.names() == Some(named) {
            each_names_or_one_loads(walker, later, statements, module, named, &reading.assumed)
        } else {
            one_loads(walker, statements, module, named, &reading.assumed)
        }
    })
}

/// Returns whether, on every order of `assumed`, the file `binder` does
/// not make the name `name` at its top level, or loads the file `named`
/// (2.24, 2.52). The file is read, on each order, as the module of the
/// first of its names under the roots for which that order gives it,
/// whatever its own module name is. It makes the name
/// where it defines it, and where an import of its own that binds the
/// name names another file than `named` on that order; and it loads the
/// file where a statement of its own that stands at import names it or
/// loads it on the way.
fn sure(walker: &Walker<'_>, binder: &File, name: &str, named: &File, assumed: &Assumed) -> bool {
    let codebase = walker.codebase;
    let defined = defines(binder, name, codebase);
    let binding = binding(binder, name, codebase);
    let own = codebase.imports.iter();
    let own = own.filter(|(holder, import)| holder == binder && import.loads == Loads::AtImport);
    let mut statements: Vec<AtImport<'_>> = Vec::new();
    for (_, import) in own {
        let bound_before = bound_before(binder, import, codebase);
        statements.push((&import.imported, bound_before));
    }
    let under_roots = names(binder, codebase);
    let runs = runs_as(walker, binder, &under_roots, assumed);
    runs.iter().all(|(module, assumed)| {
        if defined {
            one_loads(walker, &statements, *module, named, assumed)
        } else {
            each_names_or_one_loads(walker, &binding, &statements, *module, named, assumed)
        }
    })
}

/// Returns the certainty, on the outcome `reading`, of the edge by which
/// `imported` names the file `named` (2.24, 2.52): possible where it is
/// `from a.b import c` that names the file of `a.b.c`, and, on one of
/// the outcome's orders, the file that they give for `a.b` makes the
/// name `c` at its top level without loading `a.b.c`: by a definition,
/// an assignment, `__getattr__` or a star import, or by an import that
/// names another file than that of `a.b.c` on that order; and certain
/// otherwise.
pub(super) fn certainty(
    walker: &Walker<'_>,
    imported: &Imported,
    reading: &Reading,
    named: &File,
) -> Certainty {
    let (Imported::Name { name, .. }, Some(binder)) = (imported, &reading.binder) else {
        return Certainty::Certain;
    };
    if sure(walker, binder, name, named, &reading.assumed) {
        Certainty::Certain
    } else {
        Certainty::Possible
    }
}
