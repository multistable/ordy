// SPDX-License-Identifier: MIT OR Apache-2.0
//! Exceptions and accepts read as the ignored imports of the contract that their rule is written in, under a comment that says what each is, `design: <why>` or `debt (owner: <owner>): <why>`, which a migration reads back as an exception or an accept: each pair of what their two ends name, `importer -> imported`, a package's modules below it named by `<package>.**`, where it matches an import of the head that import-linter reads, once a contract; and of an accept, each first import of a route between its ends that no such pair matches, but in an `acyclic_siblings` contract, where an accept names two members in either order and is written one way, from the first by name to the second. An aside whose ends no such import joins is left out, since import-linter refuses the whole file for an ignored import that matches none, and so is an ignored import of a module whose name no expression takes. An accept is widened: the file masks every import that its ends name, where an accept takes on only the breaches that the base holds.

use std::collections::{BTreeMap, BTreeSet};

use declarations::{Placed, Taken, Unit};
use graph::{Outline, Selector};

use super::acyclic::unit_paths;
use super::frozen::{Contract, Kind, Listing};
use super::imports::Imports;
use super::names::{Names, expressed, names_alone};
use super::sets::{Modules, keeps_glob, read};
use crate::contract::UNMATCHED;
use crate::ini::Text;

/// An ignored import as it is written: its importer and what it imports.
type Import = (String, String);

/// What of the asides the file writes otherwise than they say, or not at
/// all, each with its aside and why.
type Listed = Vec<(Listing, Placed, String)>;

/// What the asides are read on: the head's names, the imports that
/// import-linter reads of the file's root packages, and the units.
type Reading<'r> = (&'r Names, &'r Imports, &'r [Unit]);

/// Returns the comment that `placed` is written under.
fn comment(placed: &Placed) -> String {
    let why = placed
        .aside
        .why
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    match &placed.aside.taken {
        Taken::Exception => format!("design: {why}"),
        Taken::Accept { owner } => format!("debt (owner: {owner}): {why}"),
    }
}

/// Returns the patterns that `name`, a module or an expression of `modules`,
/// is on a side of an ignored import: itself, and the modules below it,
/// unless its last part already names them, or each of `modules` stands for
/// its own module alone.
fn each(modules: &Modules, name: &str) -> Vec<String> {
    let mut patterns = vec![name.to_owned()];
    if !modules.own && !name.ends_with("**") {
        patterns.push(format!("{name}.**"));
    }
    patterns
}

/// Returns the patterns that `modules` writes on a side of an ignored
/// import: those of each module or expression, and each external package.
fn patterns(modules: &Modules) -> Vec<String> {
    let named = modules.names.iter().flat_map(|name| each(modules, name));
    named.chain(modules.external.iter().cloned()).collect()
}

/// Returns what `selector`, an end of an aside, names on `names`: the
/// modules of those of `units` that it names, or what a set does; and of a
/// union of units with paths, or of a package's own file with a folder, each
/// module that a part of it names, alone.
///
/// # Errors
///
/// As [`read`].
fn end((names, units): (&Names, &[Unit]), selector: &Selector) -> Result<Modules, String> {
    if let Some(paths) = unit_paths(selector, units) {
        let module = |path: &str| names.named(path).map(|named| named.module);
        return Ok(Modules {
            names: paths.into_iter().filter_map(module).collect(),
            ..Modules::default()
        });
    }
    let whole = read(names, selector);
    let alike = |whole: &Modules| !whole.own || keeps_glob(selector);
    let apart = !whole.as_ref().is_ok_and(alike);
    let (true, Outline::Union(operands)) = (apart, selector.outline()) else {
        return whole;
    };
    let mut joined = Modules {
        own: true,
        ..Modules::default()
    };
    for operand in &operands {
        let mut part = end((names, units), operand)?;
        if !part.own {
            part.names = names.expanded(&part.names);
        }
        joined.extend(part);
    }
    Ok(joined)
}

/// Returns the pairs of patterns that `placed`, whose ends are `from` and
/// `to`, writes in a contract of `kind`. An accept of an acyclic rule names
/// its two members in either order, so in an `acyclic_siblings` contract it
/// is written from the first of each two by name to the second: where every
/// two members of a cycle are accepted, no cycle is left.
fn pairs(placed: &Placed, (from, to): (&Modules, &Modules), kind: Kind) -> Vec<Import> {
    let joined = |importers: Vec<String>, imported: &[String]| -> Vec<Import> {
        let each = importers.into_iter();
        each.flat_map(|one| imported.iter().map(move |to| (one.clone(), to.clone())))
            .collect()
    };
    if kind != Kind::Siblings || placed.aside.taken == Taken::Exception {
        return joined(patterns(from), &patterns(to));
    }
    let with = |one| to.names.iter().map(move |other| (one, other));
    let two = from.names.iter().flat_map(with);
    two.flat_map(|(one, other)| {
        let (first, second) = (each(from, one), each(to, other));
        if one <= other {
            joined(first, &second)
        } else {
            joined(second, &first)
        }
    })
    .collect()
}

/// The ignored imports that an aside writes.
struct Written {
    /// Each import, by its importer and its imported.
    imports: Vec<Import>,
    /// The external packages among what they import.
    external: BTreeSet<String>,
    /// Those that it would write and that grimp does not take, for the name
    /// of one of their modules.
    untaken: BTreeSet<Import>,
    /// Whether some may match no import: into a folder with no `__init__.py`
    /// and an installed package of its name, of which what is installed where
    /// import-linter runs decides by which name it reads an import.
    unsure: bool,
}

/// Returns the ignored imports that `placed`, an aside of a rule whose
/// contract is of `kind`, writes, as `reading` has the head.
///
/// # Errors
///
/// Why it has no flat form: an end that names no module, takes some out,
/// or names an external package as the importer; or ends that no import
/// that import-linter reads joins.
fn written(
    (names, imports, units): Reading<'_>,
    placed: &Placed,
    kind: Kind,
) -> Result<Written, String> {
    let from = end((names, units), &placed.aside.from)?;
    let to = end((names, units), &placed.aside.to)?;
    if !from.external.is_empty() || !from.taken.is_empty() || !to.taken.is_empty() {
        return Err("Its ends take modules out, or name an external package as the importer, which an ignored import cannot.".to_owned());
    }
    let taken = |(importer, imported): &Import| expressed(importer) && expressed(imported);
    let unsure = !to.installed.is_empty();
    let matched = pairs(placed, (&from, &to), kind)
        .into_iter()
        .filter(|(importer, imported)| unsure || imports.matched((importer, imported)));
    let (mut written, untaken): (Vec<Import>, Vec<Import>) = matched.partition(taken);
    let mut untaken: BTreeSet<Import> = untaken.into_iter().collect();
    if matches!(placed.aside.taken, Taken::Accept { .. }) && kind != Kind::Siblings {
        let mut cut = imports.cut(&from, &to);
        cut.retain(|(importer, imported)| {
            !written
                .iter()
                .any(|(one, other)| names_alone(one, importer) && names_alone(other, imported))
        });
        let (more, less): (Vec<Import>, Vec<Import>) = cut.into_iter().partition(taken);
        written.extend(more);
        untaken.extend(less);
    }
    if written.is_empty() && untaken.is_empty() {
        let joins = if kind == Kind::Siblings && placed.aside.taken != Taken::Exception {
            "leads from the first of its two ends by name to the second, the one way that an accept of a cycle is written"
        } else {
            "joins its ends"
        };
        return Err(format!(
            "No import of the head that import-linter reads of the file's root packages {joins}, and it refuses the whole file for an ignored import that matches none."
        ));
    }
    let external = written
        .iter()
        .filter(|(_, imported)| to.external.contains(imported))
        .map(|(_, imported)| imported.clone())
        .collect();
    Ok(Written {
        imports: written,
        external,
        untaken,
        unsure,
    })
}

/// Adds each of `asides` to the ignored imports of the contract of its rule
/// among `contracts`, read as `reading` has the head, and returns what is
/// listed of them.
pub(super) fn ignored(
    reading: Reading<'_>,
    asides: &[Placed],
    contracts: &mut [Contract],
) -> Listed {
    let mut of: BTreeMap<&str, usize> = BTreeMap::new();
    for (at, contract) in contracts.iter().enumerate() {
        for rule in &contract.rules {
            of.entry(rule.as_str()).or_insert(at);
        }
    }
    let of: BTreeMap<String, usize> = of
        .into_iter()
        .map(|(rule, at)| (rule.to_owned(), at))
        .collect();
    let mut listed = Listed::new();
    for placed in asides {
        let Some(at) = placed.rule.as_deref().and_then(|rule| of.get(rule)) else {
            continue;
        };
        let Some(contract) = contracts.get_mut(*at) else {
            continue;
        };
        match written(reading, placed, contract.kind) {
            Ok(written) => {
                let above = comment(placed);
                contract.external.extend(written.external);
                let quiet = (UNMATCHED.0, Text::One("none".to_owned()));
                if written.unsure {
                    let why = "What is installed where import-linter runs decides by which name it finds this import, so its contract refuses no ignored import that matches nothing: one that is no longer needed goes unsaid.";
                    listed.push((Listing::Narrowed, placed.clone(), why.to_owned()));
                    if !contract.options.contains(&quiet) {
                        contract.options.push(quiet);
                    }
                }
                for (importer, imported) in &written.untaken {
                    let why = format!(
                        "It masks `{importer} -> {imported}`, and import-linter refuses the whole file for an ignored import of a module whose name holds more than letters, digits and `_`."
                    );
                    listed.push((Listing::LeftOut, placed.clone(), why));
                }
                if written.imports.is_empty() {
                    continue;
                }
                for (importer, imported) in written.imports {
                    let import = format!("{importer} -> {imported}");
                    if contract.ignores.iter().all(|(_, held)| *held != import) {
                        contract.ignores.push((vec![above.clone()], import));
                    }
                }
                if matches!(placed.aside.taken, Taken::Accept { .. }) {
                    let why = "It is an accept, and the file masks every import that its ends name, where an accept takes on only the breaches that the base holds.";
                    listed.push((Listing::Widened, placed.clone(), why.to_owned()));
                }
            }
            Err(why) => listed.push((Listing::LeftOut, placed.clone(), why)),
        }
    }
    listed
}
