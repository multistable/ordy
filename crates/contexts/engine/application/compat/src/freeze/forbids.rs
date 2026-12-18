// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid read for its flat form: `protected` where it names, from every file of the root packages but some, what those others hold; `independence` where it keeps the units of one match from their siblings; an element of a group of levels where it avoids a set; and else `forbidden`, from its members to its second set.

use std::collections::BTreeSet;

use declarations::Units;
use graph::{Outline, Selector};
use rules::{Declaration, Forbids, Form, Grain};

use super::frozen::{Contract, Kind, Listing, lines};
use super::names::{Names, covers};
use super::sets::{Modules, read};
use super::settings::{Settings, tops};
use crate::ini::Text;

/// What a forbid's flat form is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Read {
    /// A contract of its own, with what its sets write otherwise than they
    /// say.
    Contract(Contract, Vec<(Listing, String)>),
    /// An element of a group of levels.
    Element(Element),
}

/// A forbid that avoids a set, as one element of a group of levels: its
/// element, the elements that it may not reach, and every element of the
/// group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Element {
    /// Its id, as a check names it.
    pub(super) id: String,
    /// Its member, one module.
    pub(super) member: String,
    /// The elements that it may not reach.
    pub(super) to: BTreeSet<String>,
    /// Every element of its group: its member and its set to avoid.
    pub(super) elements: BTreeSet<String>,
}

/// What reading a forbid reads.
pub(super) struct Reading<'a> {
    /// The module names of the head.
    pub(super) names: &'a Names,
    /// What the declarations say of units.
    pub(super) units: &'a [Units],
}

/// Returns the module expressions that the units named `name` stand at: the
/// paths of a `[[units]]` whose `name` it is, or of one with no `name` whose
/// one path ends with it.
pub(super) fn matched(reading: &Reading<'_>, name: &str) -> Option<BTreeSet<String>> {
    let units = reading.units.iter().find(|units| match &units.name {
        Some(named) => named == name,
        None => matches!(units.matched.as_slice(), [one] if one.rsplit('/').next() == Some(name)),
    })?;
    let modules: Option<BTreeSet<String>> = units
        .matched
        .iter()
        .map(|path| reading.names.named(path).map(|named| named.module))
        .collect();
    modules.filter(|modules| !modules.is_empty())
}

/// Returns the contract of `kind`, of the rule `declaration` whose
/// settings are `settings`, with `options`, asking the root packages that
/// hold `modules` where its universe names none.
pub(super) fn contract<'m>(
    declaration: &Declaration,
    settings: &Settings,
    (kind, options): (Kind, Vec<(&'static str, Text)>),
    modules: impl IntoIterator<Item = &'m String>,
) -> Contract {
    let id = &declaration.rule.id;
    Contract {
        id: id.rsplit('/').next().unwrap_or(id).to_owned(),
        kind,
        options,
        ignores: Vec::new(),
        words: (declaration.why.clone(), declaration.fix.clone()),
        rules: vec![id.clone()],
        units: Vec::new(),
        place: declaration.place.clone().unwrap_or_else(|| rules::Place {
            file: String::new(),
            line: 0,
        }),
        point: Some(settings.point),
        roots: settings.roots.clone().unwrap_or_else(|| tops(modules)),
        sources: settings.roots.is_none(),
        external: false,
    }
}

/// Returns `modules` as a contract writes a list of them: the modules and
/// module expressions, then the external packages.
fn listed(modules: &Modules) -> Text {
    lines(modules.names.iter().chain(&modules.external).cloned())
}

/// Returns why the sides `one` and `other` of a forbid take out of a set
/// what no contract writes: a module that an `except` takes out of one side
/// and that overlaps no module of the other, which import-linter would
/// judge; none where each so taken out overlaps one, as import-linter
/// skips a pair that overlaps.
fn unskipped(one: &Modules, other: &Modules) -> Option<String> {
    let overlaps = |taken: &String| {
        other
            .all()
            .iter()
            .any(|module| covers(module, taken) || covers(taken, module))
    };
    let judged: Vec<&str> = one
        .taken
        .iter()
        .filter(|taken| !overlaps(taken))
        .map(String::as_str)
        .collect();
    (!judged.is_empty()).then(|| {
        format!(
            "Its sets leave out `{}`, which a contract's modules hold and judge.",
            judged.join("`, `")
        )
    })
}

/// Returns the flat form of the forbid `declaration`, whose settings are
/// `settings`, read on the head of `reading`.
///
/// # Errors
///
/// Why it has none: a grant, a member's unit, a set that a contract does
/// not write, or a set to avoid outside a group of levels.
pub(super) fn forbid(
    reading: &Reading<'_>,
    declaration: &Declaration,
    settings: &Settings,
) -> Result<Read, String> {
    let Form::Forbid {
        subject,
        to,
        forbids,
        avoiding,
        granted,
    } = &declaration.rule.form
    else {
        return Err("It is no forbid.".to_owned());
    };
    if !granted.is_empty() {
        return Err("What its grants let through has no flat form.".to_owned());
    }
    if let Some(read) = siblings(reading, declaration, settings)? {
        return Ok(read);
    }
    if subject.grain == Grain::Units {
        return Err("Its members are units, which a contract does not name.".to_owned());
    }
    if let Some(avoiding) = avoiding {
        return element(reading, declaration, (&subject.set, to, avoiding));
    }
    let direct = *forbids == Forbids::Naming;
    if direct && let Some(read) = protected(reading, declaration, settings)? {
        return Ok(read);
    }
    let mut sources = read(reading.names, &subject.set)?;
    let mut targets = read(reading.names, to)?;
    let alone = sources.own || targets.own;
    if alone {
        for side in [&mut sources, &mut targets] {
            if !side.own {
                side.names = reading.names.expanded(&side.names);
            }
        }
    }
    if !sources.external.is_empty() {
        return Err(
            "Its members hold an external package, which a contract's source modules cannot."
                .to_owned(),
        );
    }
    let found: Vec<(Listing, String)> =
        [unskipped(&sources, &targets), unskipped(&targets, &sources)]
            .into_iter()
            .flatten()
            .map(|why| (Listing::Widened, why))
            .collect();
    let mut options = vec![
        ("source_modules", listed(&sources)),
        ("forbidden_modules", listed(&targets)),
    ];
    if direct {
        options.push(("allow_indirect_imports", Text::One("True".to_owned())));
    }
    if alone {
        options.push(("as_packages", Text::One("False".to_owned())));
    }
    let mut contract = contract(
        declaration,
        settings,
        (Kind::Forbidden, options),
        &sources.names,
    );
    contract.external = !targets.external.is_empty();
    Ok(Read::Contract(contract, found))
}

/// Returns the element of a group of levels that the forbid `declaration`
/// is, from `set` to `to`, avoiding `avoiding`.
///
/// # Errors
///
/// Why it is none: its member is no one module, or a set is no union of
/// modules.
fn element(
    reading: &Reading<'_>,
    declaration: &Declaration,
    (set, to, avoiding): (&Selector, &Selector, &Selector),
) -> Result<Read, String> {
    let alone = "It avoids a set, which a contract says only of the layers of a `layers` contract and the modules of an `independence` one: its member must be one module, and its sets modules.";
    let member = read(reading.names, set).map_err(|_| alone.to_owned())?;
    let to = read(reading.names, to).map_err(|_| alone.to_owned())?;
    let avoided = read(reading.names, avoiding).map_err(|_| alone.to_owned())?;
    let plain =
        |modules: &Modules| modules.external.is_empty() && modules.taken.is_empty() && !modules.own;
    let named: Vec<&String> = member.names.iter().collect();
    let ([element], true) = (
        named.as_slice(),
        plain(&member) && plain(&to) && plain(&avoided),
    ) else {
        return Err(alone.to_owned());
    };
    let mut elements = avoided.names.clone();
    elements.insert((*element).clone());
    Ok(Read::Element(Element {
        id: declaration.rule.id.clone(),
        member: (*element).clone(),
        to: to.names,
        elements,
    }))
}

/// Returns the `independence` contract that the forbid `declaration` is,
/// where it keeps each unit of one match from the others: its members the
/// units of a match, its second set their siblings and its set to avoid
/// those units; none where it is not so.
///
/// # Errors
///
/// Where its units stand at no path that a contract writes.
fn siblings(
    reading: &Reading<'_>,
    declaration: &Declaration,
    settings: &Settings,
) -> Result<Option<Read>, String> {
    let Form::Forbid {
        subject,
        to,
        avoiding: Some(avoiding),
        ..
    } = &declaration.rule.form
    else {
        return Ok(None);
    };
    let (Outline::Unit(name), Outline::Siblings) = (subject.set.outline(), to.outline()) else {
        return Ok(None);
    };
    if avoiding.outline() != Outline::Unit(name) {
        return Ok(None);
    }
    let modules = matched(reading, name).ok_or_else(|| {
        format!(
            "Its units, `{}`, stand at no path that a contract writes.",
            subject.set
        )
    })?;
    let options = vec![("modules", lines(modules.iter().cloned()))];
    let contract = contract(
        declaration,
        settings,
        (Kind::Independence, options),
        &modules,
    );
    Ok(Some(Read::Contract(contract, Vec::new())))
}

/// Returns the `protected` contract that the forbid on naming
/// `declaration` is, where its members are every file of the root packages
/// but what it may not name and what else may name it, `<roots> except
/// (<to> union <allowed>)`; none where it is not so. Its allowed importers
/// are those others; and where it protects several modules, or a pattern
/// of them, which may then name each other, as a contract's allowed
/// importers let them, each of them that no other covers too.
///
/// # Errors
///
/// Where a set is no union of modules.
fn protected(
    reading: &Reading<'_>,
    declaration: &Declaration,
    settings: &Settings,
) -> Result<Option<Read>, String> {
    let Form::Forbid { subject, to, .. } = &declaration.rule.form else {
        return Ok(None);
    };
    let Outline::Except(kept, taken) = subject.set.outline() else {
        return Ok(None);
    };
    let roots = read(reading.names, &kept)?;
    let out = read(reading.names, &taken)?;
    let protected = read(reading.names, to)?;
    let whole = roots.names.iter().all(|root| !root.contains('.'))
        && settings
            .roots
            .as_ref()
            .is_none_or(|held| *held == roots.names)
        && roots.external.is_empty();
    if !whole || !protected.names.is_subset(&out.names) || !out.external.is_empty() {
        return Ok(None);
    }
    let mut allowed: BTreeSet<String> = out.names.difference(&protected.names).cloned().collect();
    if protected.names.len() > 1 || protected.names.iter().any(|name| name.contains('*')) {
        let uncovered: Vec<String> = protected
            .names
            .iter()
            .filter(|module| !allowed.iter().any(|other| covers(other, module)))
            .cloned()
            .collect();
        allowed.extend(uncovered);
    }
    if allowed.is_empty() {
        // A contract allows one importer at least: its modules alone, which
        // it judges no import within, is what allows no other.
        allowed.clone_from(&protected.names);
    }
    let mut protected = protected;
    let alone = protected.own || out.own;
    if alone && !out.own {
        allowed = reading.names.expanded(&allowed);
    }
    if alone && !protected.own {
        protected.names = reading.names.expanded(&protected.names);
    }
    let mut options = vec![
        ("protected_modules", listed(&protected)),
        ("allowed_importers", lines(allowed.iter().cloned())),
    ];
    if alone {
        options.push(("as_packages", Text::One("False".to_owned())));
    }
    let mut contract = contract(
        declaration,
        settings,
        (Kind::Protected, options),
        &roots.names,
    );
    contract.roots = roots.names;
    contract.external = !protected.external.is_empty();
    Ok(Some(Read::Contract(contract, Vec::new())))
}
