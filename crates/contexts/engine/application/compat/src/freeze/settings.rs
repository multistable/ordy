// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a rule's settings become in the flat file: the point that it follows up to, which import-linter decides once for the whole run; the root packages that its universe names; and what its mode, its mechanisms and its universe say that a contract says otherwise, or cannot say.

use std::collections::BTreeSet;

use graph::{Graph, IMPORT_STATEMENT, Kind, Point, Role, Selector};
use rules::{Declaration, Form, Mode, Rule, Universe};

use super::frozen::Listing;
use super::names::Names;
use super::sets::read;
use crate::migrate::set;

/// A rule's settings, as the flat file writes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Settings {
    /// The point that it follows up to.
    pub(super) point: Point,
    /// The root packages that its universe names; none where it names
    /// none that a contract writes, and the root packages are then those
    /// of its sets.
    pub(super) roots: Option<BTreeSet<String>>,
    /// What the flat file writes otherwise than it says, each with why.
    pub(super) listed: Vec<(Listing, String)>,
    /// Whether its second set names a folder with no `__init__.py` and an
    /// installed package of its name, so that the file must include external
    /// packages: import-linter then reads an import of what its walk finds
    /// in neither as one of the root package's own module (3.6 of
    /// `docs/spec/compat.md`).
    pub(super) outward: bool,
}

/// Returns what a rule that judges the source files alone, as one that names
/// no universe or a unit's own does, writes otherwise than it says.
pub(super) fn sourced() -> (Listing, String) {
    let why = "It judges the source files alone, and import-linter judges the test files of the root packages too.";
    (Listing::Widened, why.to_owned())
}

/// Returns the root packages that hold `modules`: the first part of each,
/// each once.
pub(super) fn tops<'m>(modules: impl IntoIterator<Item = &'m String>) -> BTreeSet<String> {
    modules
        .into_iter()
        .filter_map(|module| module.split('.').next())
        .map(str::to_owned)
        .collect()
}

/// Returns what the mode `mode` writes, or why it has no flat form.
fn moded(mode: Mode, listed: &mut Vec<(Listing, String)>) -> Result<(), String> {
    match mode {
        Mode::Report => {
            Err("It only reports its breaches, and a contract fails on each one.".to_owned())
        }
        Mode::Hold => {
            listed.push((
                Listing::Widened,
                "It refuses no change by a possible breach, and import-linter fails on that import as on any other.".to_owned(),
            ));
            Ok(())
        }
        Mode::HoldPossible => Ok(()),
    }
}

/// Returns what the mechanisms `labels` write, or why they have no flat
/// form.
fn mechanised<'l>(
    labels: impl ExactSizeIterator<Item = &'l str>,
    listed: &mut Vec<(Listing, String)>,
) -> Result<(), String> {
    let labels: BTreeSet<&str> = labels.collect();
    if labels.is_empty() {
        listed.push((
            Listing::Narrowed,
            "It follows every mechanism, and import-linter follows import statements alone."
                .to_owned(),
        ));
        return Ok(());
    }
    if !labels.contains(IMPORT_STATEMENT) {
        return Err(
            "It follows no import statement, and import-linter follows import statements alone."
                .to_owned(),
        );
    }
    if labels.len() > 1 {
        listed.push((
            Listing::Narrowed,
            "It follows other mechanisms than import statements too, which import-linter does not follow.".to_owned(),
        ));
    }
    Ok(())
}

/// Returns the root packages that the universe `universe` names, with what
/// it writes otherwise than it says: each module that it leaves out and
/// that import-linter reads.
fn universal(
    names: &Names,
    universe: &Universe,
    listed: &mut Vec<(Listing, String)>,
) -> Option<BTreeSet<String>> {
    let selector = match universe {
        Universe::Sources => {
            listed.push(sourced());
            return None;
        }
        Universe::WithTests => {
            listed.push((
                Listing::Narrowed,
                "It judges the files outside the root packages too, which import-linter does not read.".to_owned(),
            ));
            return None;
        }
        Universe::Named(given) => given.selector(),
    };
    match read(names, selector) {
        Ok(modules) if modules.external.is_empty() && !modules.names.is_empty() => {
            if !modules.taken.is_empty() {
                let taken: Vec<&str> = modules.taken.iter().map(String::as_str).collect();
                listed.push((
                    Listing::Widened,
                    format!(
                        "Its universe leaves out `{}`, and import-linter reads every module of the root packages.",
                        taken.join("`, `")
                    ),
                ));
            }
            Some(tops(&modules.names))
        }
        Ok(_) | Err(_) => {
            listed.push((
                Listing::Widened,
                format!(
                    "Its universe, `{selector}`, is written as the root packages, which import-linter reads whole."
                ),
            ));
            None
        }
    }
}

/// Returns the path of each file of `held` that the forbid `rule` judges and
/// that import-linter does not read, though an import can name it, as one of
/// a folder with no `__init__.py` in a package.
fn unread<'b, R: Role>(
    (graph, names): (&Graph<'b, R>, &Names),
    rule: &Rule,
    held: &Selector,
) -> Vec<&'b str> {
    let universe = match &rule.universe {
        Universe::Named(universe) => set(graph, universe.selector()),
        Universe::Sources | Universe::WithTests => None,
    };
    let judged = |file| match &universe {
        Some(universe) => universe.holds_file(graph, file),
        None => rule.universe != Universe::Sources || graph.kind(file) == Some(Kind::Source),
    };
    let files = set(graph, held).into_iter().flat_map(|held| {
        let files: Vec<_> = held.files(graph).filter(|file| judged(*file)).collect();
        files
    });
    files
        .filter_map(|file| graph.path(file))
        .filter(|path| names.unread(path) && names.module(path).is_some())
        .collect()
}

/// Reads into `settings` what the sets of `declaration`, a forbid, hold that
/// no module of the file's root packages is, by what they name and not by
/// what is imported today: what an installed package holds below the name of
/// a folder of the tree, for which the file includes external packages; and
/// each file that is [`unread`], for which the rule is listed narrowed, but
/// one of such a folder in its second set.
fn unheld<R: Role>(
    (graph, names): (&Graph<'_, R>, &Names),
    declaration: &Declaration,
    settings: &mut Settings,
) {
    let Form::Forbid { subject, to, .. } = &declaration.rule.form else {
        return;
    };
    let told = read(names, to).unwrap_or_default();
    let found = |path: &&str| {
        let mut parts = names.module(path).unwrap_or(path).split('.');
        parts.next().is_some_and(|top| told.installed.contains(top))
    };
    let rule = &declaration.rule;
    let from = unread((graph, names), rule, &subject.set);
    let mut into = unread((graph, names), rule, to);
    into.retain(|path| !found(path));
    settings.outward = !told.installed.is_empty();
    for (which, paths, misses) in [
        ("first", from, "misses an import that one of them makes"),
        ("second", into, "may miss an import of one of them"),
    ] {
        if let Some(path) = paths.first() {
            settings.listed.push((
                Listing::Narrowed,
                format!(
                    "Its {which} set holds `{}`, which import-linter does not read in its package, as a folder with no `__init__.py`, so that its contract {misses}.",
                    names.skipped(path)
                ),
            ));
        }
    }
}

/// Returns the settings of a rule whose mode is `mode`, which follows the
/// imports up to `point` by the mechanisms `labels`, before its universe is
/// read.
///
/// # Errors
///
/// Why the rule has no flat form: it only reports, it follows the imports
/// up to `at-import`, or it follows no import statement.
pub(super) fn held<'l>(
    mode: Mode,
    point: Point,
    labels: impl ExactSizeIterator<Item = &'l str>,
) -> Result<Settings, String> {
    let mut listed = Vec::new();
    moded(mode, &mut listed)?;
    if point == Point::AtImport {
        return Err("It follows the imports up to `at-import`, and import-linter follows them up to `mentioned`, or to `loaded` where it leaves out the imports for types only.".to_owned());
    }
    mechanised(labels, &mut listed)?;
    Ok(Settings {
        point,
        roots: None,
        listed,
        outward: false,
    })
}

/// Returns the settings of `declaration` on `graph`, whose names are `names`.
///
/// # Errors
///
/// As [`held`], and where a root package that its contract asks for, one of
/// its universe or, where it names none, of its members, is a module of one
/// file.
pub(super) fn settings<R: Role>(
    (graph, names): (&Graph<'_, R>, &Names),
    declaration: &Declaration,
) -> Result<Settings, String> {
    let followed = &declaration.rule.followed;
    let mut settings = held(declaration.mode, followed.point(), followed.labels())?;
    settings.roots = universal(names, &declaration.rule.universe, &mut settings.listed);
    let asked = match (&settings.roots, &declaration.rule.form) {
        (None, Form::Forbid { subject, .. }) => {
            read(names, &subject.set).map_or_else(|_| BTreeSet::new(), |set| tops(&set.names))
        }
        (roots, _) => roots.clone().unwrap_or_default(),
    };
    if let Some(module) = asked.iter().find(|root| !names.matches(root)) {
        return Err(format!(
            "Its contract asks for the root package `{module}`, which is a module of one file, and import-linter refuses the whole file for a root package that is no package."
        ));
    }
    unheld((graph, names), declaration, &mut settings);
    Ok(settings)
}
