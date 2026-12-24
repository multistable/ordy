// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `layers` contract and an `independence` one drafted: each container a unit with the contract's layers, those that a pattern names the units of one match, which a container added later joins, where the rules that the layers make, which judge the source files, find on the head the breaches that compat finds; and else, as compat reads them, one forbid for each element, to the elements above it and to its peers in an independent layer, avoiding every other element, with an open unit at the container whose exhaustive set leaves out what compat finds undeclared (4.3 and 4.4 of `docs/spec/compat.md`, 13.6 and 13.9 of `docs/spec/rules.md`). Independent modules that a pattern names are the units of one match too.

use std::collections::BTreeSet;

use graph::{Role, Selector};

use crate::contract::{Independence, Layers};
use crate::fields::{Expression, Layer};
use crate::migrate::Cause;
use crate::migrate::homes::within;
use crate::migrate::sets::{Side, Written, named, naming, spelled, written};
use crate::modules::Scope;

use super::{Drafted, Drafting, Form, Rule, Unit};

/// The key of a `layers` contract's layers.
const LAYERS: &str = "layers";

/// The key of its containers.
const CONTAINERS: &str = "containers";

/// The key of the children that need not be a layer.
const IGNORED: &str = "exhaustive_ignores";

/// The key of an `independence` contract's modules.
const MODULES: &str = "modules";

/// An element of a layered contract: its module, its level, top first,
/// and whether the elements of its level may not load each other.
struct Element {
    /// Its module.
    name: String,
    /// Its level.
    level: usize,
    /// Whether its level's elements are independent.
    independent: bool,
}

/// Drafts `elements` as compat reads a contract of them: one forbid for each
/// module, and none for an external package, on reaching, to the elements above
/// it and to its peers in an independent level, avoiding every other element.
fn forbids<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    elements: &[Element],
    drafted: &mut Drafted,
) {
    let each: Vec<Option<Written>> = elements
        .iter()
        .map(|element| written(drafting, &element.name, Scope::Package))
        .collect();
    for (at, element) in elements.iter().enumerate() {
        let Some(Some(from)) = each.get(at) else {
            continue;
        };
        let (mut to, mut avoiding) = (Written::default(), Written::default());
        for (other, (of, held)) in elements.iter().zip(&each).enumerate() {
            let Some(held) = held.as_ref().filter(|_| other != at) else {
                continue;
            };
            avoiding.extend(held);
            let peer = of.level == element.level && element.independent;
            if of.level < element.level || peer {
                to.extend(held);
            }
        }
        if from.external || to.is_empty() {
            continue;
        }
        let id = format!("{}-{}", drafted.id, spelled(&element.name));
        let paths = (from.paths.clone(), to.placing());
        let form = Form::Forbid {
            from: from.texts.clone(),
            to: to.texts,
            avoiding: (!avoiding.is_empty()).then_some(avoiding.texts),
            direct: false,
        };
        let rule = Rule::of(id, form, paths).joining(to.standing);
        drafted.rules.push(rule);
    }
}

/// Drafts `form`: the units of one match, each kept from the others, where
/// one pattern names its modules and a match names alike; else its modules
/// one independent level, each pattern among them listed.
pub(super) fn independence<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    form: &Independence,
    drafted: &mut Drafted,
) {
    let modules = naming(drafting, (MODULES, Side::Imported, &form.modules), drafted);
    if let [module] = modules.as_slice()
        && let Some(units) = drafting.alike(module, &drafting.modules.expand(module))
    {
        let members = units.2.clone();
        let form = Form::Siblings(drafting.matching(units, None));
        let id = drafted.id.clone();
        drafted
            .rules
            .push(Rule::of(id, form, (members, Vec::new())));
        return;
    }
    for module in modules.iter().filter(|module| module.is_wild()) {
        drafted.leave(Cause::Expanded, (MODULES, &module.0), None);
    }
    let elements: Vec<Element> = named(drafting, &form.modules)
        .into_iter()
        .map(|name| Element {
            name,
            level: 0,
            independent: true,
        })
        .collect();
    forbids(drafting, &elements, drafted);
}

/// Returns the elements of `stack` under the package `container`, none for the
/// layers named whole, less each optional one that the graph lacks, listed.
fn elements<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    stack: &[Layer],
    container: Option<&str>,
    drafted: &mut Drafted,
) -> Vec<Element> {
    let mut elements = Vec::new();
    for (level, layer) in stack.iter().enumerate() {
        for tail in &layer.tails {
            let name =
                container.map_or_else(|| tail.name.clone(), |c| format!("{c}.{}", tail.name));
            if tail.optional && !drafting.modules.present(&name) {
                drafted.leave(Cause::OptionalAbsent, (LAYERS, &tail.name), container);
                continue;
            }
            elements.push(Element {
                name,
                level,
                independent: layer.independent,
            });
        }
    }
    elements
}

/// What a container of a `layers` contract becomes.
enum Container {
    /// A unit at its one folder, with the layers that the codebase holds
    /// and its exhaustive set.
    Unit(String, Unit),
    /// One forbid for each element, and at each of its folders, where the
    /// contract is exhaustive, an open unit with its exhaustive set alone.
    Forbids(Vec<(String, Vec<String>)>),
}

/// The levels of a unit's layers, top first, each its layers' paths inside
/// the unit and whether they are independent.
type Levels = Vec<(Vec<String>, bool)>;

/// Returns the levels of `form` that one of `containers` holds, with the
/// optional layers that none does.
fn levels<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Layers,
    containers: &[String],
) -> (Levels, Vec<String>) {
    let mut levels = Vec::new();
    let mut absent = Vec::new();
    for layer in &form.stack {
        let mut paths = Vec::new();
        for tail in &layer.tails {
            let mut names = containers
                .iter()
                .map(|held| format!("{held}.{}", tail.name));
            if names.any(|name| drafting.modules.holds(&name)) {
                paths.push(tail.name.replace('.', "/"));
            } else {
                absent.push(tail.name.clone());
            }
        }
        if !paths.is_empty() {
            levels.push((paths, layer.independent));
        }
    }
    (levels, absent)
}

/// Returns whether `child`, a child of a unit, can be named in the unit's
/// `exhaustive.except`, which names a child by its text alone, read as a
/// selector: where it reads as its own path, and not as a word of a
/// selector, as `files` or `self` do, nor in quotes.
fn excepts(child: &str) -> bool {
    Selector::read(child, "").is_ok_and(|read| read.names_path(child) == Some(true))
        && !Selector::written_path(child).starts_with('"')
        && !child.contains('*')
}

/// Returns the children of the folder `folder`, of the container
/// `container`, that its exhaustive set leaves out: each child on the head
/// that holds none of `layers` and that compat does not find among
/// `undeclared`; none where a child that compat finds undeclared holds a
/// layer, which a unit with that layer cannot say.
///
/// # Errors
///
/// A child that compat finds undeclared and that is no child on the head,
/// or one that the exhaustive set must leave out and that no `except` can
/// spell, which no native form says.
fn excepted<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (container, folder): (&str, &str),
    layers: &[String],
    undeclared: &[String],
) -> Result<Option<Vec<String>>, String> {
    let left: BTreeSet<&str> = undeclared
        .iter()
        .filter_map(|name| name.strip_prefix(container)?.strip_prefix('.'))
        .filter(|child| !child.contains('.'))
        .collect();
    let children = drafting.places.children(folder);
    if let Some(lost) = left.iter().find(|child| !children.contains(**child)) {
        return Err(format!(
            "compat finds `{container}.{lost}` undeclared, which is no child of `{folder}` on the head"
        ));
    }
    let mut except = Vec::new();
    for child in children {
        let layered = layers.iter().any(|layer| within(layer, &child));
        match (layered, left.contains(child.as_str())) {
            (true, true) => return Ok(None),
            (true, false) | (false, true) => {}
            (false, false) if !excepts(&child) => {
                return Err(format!(
                    "the exhaustive set of `{folder}` must leave out its child `{child}`, which no `except` can name"
                ));
            }
            (false, false) => except.push(child),
        }
    }
    Ok(Some(except))
}

/// Returns what `container`, a container of `form` whose folders are
/// `folders`, becomes: a unit where it has one folder that no other
/// contract's layers or exhaustive set hold, whose layers' rules were not
/// found to judge otherwise than compat on the head, and whose exhaustive
/// set can say what compat finds undeclared; and else forbids.
///
/// # Errors
///
/// Where its exhaustive set can be written at none of its folders: one
/// that another contract's unit holds, or a child that no `except` says.
fn container<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (form, undeclared): (&Layers, &[String]),
    (container, folders): (&str, &[String]),
) -> Result<Container, String> {
    let taken = |folder: &String| {
        drafting
            .units
            .get(folder)
            .is_some_and(|unit| !unit.layers.is_empty() || unit.exhaustive.is_some())
    };
    if let [folder] = folders
        && !taken(folder)
        && !drafting.parted.contains(&(drafting.at, folder.clone()))
    {
        let (levels, _) = levels(drafting, form, &[container.to_owned()]);
        let paths: Vec<String> = levels.iter().flat_map(|(paths, _)| paths.clone()).collect();
        let exhaustive = if form.exhaustive {
            excepted(drafting, (container, folder), &paths, undeclared)?.map(Some)
        } else {
            Some(None)
        };
        if let Some(exhaustive) = exhaustive {
            let unit = Unit {
                layers: levels,
                exhaustive,
                words: (None, None),
            };
            return Ok(Container::Unit(folder.clone(), unit));
        }
    }
    let mut units = Vec::new();
    for folder in folders.iter().filter(|_| form.exhaustive) {
        if taken(folder) {
            return Err(format!(
                "its container `{folder}` is the unit of another contract's layers or exhaustive set"
            ));
        }
        let except = excepted(drafting, (container, folder), &[], undeclared)?;
        units.push((folder.clone(), except.unwrap_or_default()));
    }
    Ok(Container::Forbids(units))
}

/// Returns the paths of the layers of `levels` that make rules: each but
/// those of the top level, and those of a top level of independent peers.
fn ruled(levels: &[(Vec<String>, bool)]) -> Vec<String> {
    let mut ruled = Vec::new();
    let mut above = 0_usize;
    for (paths, independent) in levels {
        let peers = *independent && paths.len() > 1;
        if above > 0 || peers {
            ruled.extend(paths.iter().cloned());
        }
        above += paths.len();
    }
    ruled
}

/// Returns the unit that each container `names`, which the units of a match
/// are, takes of `form`: every layer that one of them holds, and what each
/// of them may leave undeclared; none where one match cannot say what compat
/// finds undeclared in each.
fn shared<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (form, undeclared): (&Layers, &[String]),
    names: &[String],
) -> Option<Unit> {
    let (levels, _) = levels(drafting, form, names);
    let paths: Vec<String> = levels.iter().flat_map(|(paths, _)| paths.clone()).collect();
    let mut except: BTreeSet<String> = BTreeSet::new();
    let folders = names.iter().flat_map(|name| {
        let folders = drafting.places.folders(name);
        folders
            .into_iter()
            .map(move |folder| (name.as_str(), folder))
    });
    for (name, folder) in folders.filter(|_| form.exhaustive) {
        let these = excepted(drafting, (name, &folder), &paths, undeclared);
        except.extend(these.ok().flatten()?);
    }
    let hidden = undeclared.iter().any(|child| {
        let (container, child) = child.rsplit_once('.').unwrap_or_default();
        except.contains(child) && names.iter().any(|name| name == container)
    });
    (!hidden).then(|| Unit {
        layers: levels,
        exhaustive: form.exhaustive.then(|| except.into_iter().collect()),
        words: (None, None),
    })
}

/// Drafts the containers that the pattern `written` names, `names`, as the
/// units of one match with the layers of `form`, and returns whether it
/// did: where a match names alike, its units say what compat finds
/// undeclared, and their rules were not found to judge otherwise than
/// compat on the head.
fn matched<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    (form, undeclared): (&Layers, &[String]),
    (written, names): (&Expression, &[String]),
    drafted: &mut Drafted,
) -> bool {
    let Some(units) = drafting.alike(written, names) else {
        return false;
    };
    let path = format!("{}/{}", units.0, units.1.join("/"));
    if drafting.parted.contains(&(drafting.at, path)) {
        return false;
    }
    let Some(mut unit) = shared(drafting, (form, undeclared), names) else {
        return false;
    };
    let held = names.iter().filter_map(|name| {
        let held = levels(drafting, form, std::slice::from_ref(name)).0;
        let ruled = ruled(&held);
        let path = drafting.places.unit(name)?;
        (!ruled.is_empty() || form.exhaustive).then_some((name, path, ruled))
    });
    let held: Vec<(&String, String, Vec<String>)> = held.collect();
    absent(drafting, form, (names, &written.0), drafted);
    if held.is_empty() {
        return true;
    }
    unit.words.clone_from(&drafted.words);
    let at = drafting.matching(units, Some(unit));
    for (name, path, ruled) in held {
        tested(drafting, (written, name, &path), drafted);
        drafted.layered.push(((Some(at), path), ruled));
    }
    true
}

/// Lists the optional layers and, where `form` is exhaustive, the items of
/// its `exhaustive_ignores` that none of `containers`, which `of` names,
/// holds.
fn absent<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Layers,
    (containers, of): (&[String], &str),
    drafted: &mut Drafted,
) {
    for layer in levels(drafting, form, containers).1 {
        drafted.leave(Cause::OptionalAbsent, (LAYERS, &layer), Some(of));
    }
    let held = |item: &String| {
        let mut folders = containers
            .iter()
            .flat_map(|name| drafting.places.folders(name));
        folders.any(|folder| drafting.places.children(&folder).contains(item))
    };
    for item in form.exhaustive_ignores.iter().filter(|item| !held(item)) {
        if form.exhaustive {
            drafted.leave(Cause::OptionalAbsent, (IGNORED, item), Some(of));
        }
    }
}

/// Lists the container `name`, that `written` names and whose unit stands
/// at `path`, where it holds a test file, which its layers' rules do not
/// judge and import-linter does.
fn tested<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (written, name, path): (&Expression, &str, &str),
    drafted: &mut Drafted,
) {
    if drafting.places.tested(path) {
        let what = (CONTAINERS, written.0.as_str());
        drafted.leave(Cause::TestsNotJudged, what, Some(name));
    }
}

/// Drafts `form`, whose containers' children compat finds `undeclared`
/// where it is exhaustive: the containers of a pattern as [`matched`] says,
/// each other as [`container`] does, each optional layer and each item of
/// `exhaustive_ignores` that the head does not hold left; with no
/// container, one forbid for each element; and the contract not migrated
/// where no native form says one of its containers.
pub(super) fn layers<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    (form, undeclared): (&Layers, &[String]),
    drafted: &mut Drafted,
) {
    if form.containers.is_empty() {
        let elements = elements(drafting, &form.stack, None, drafted);
        forbids(drafting, &elements, drafted);
        return;
    }
    let before = (drafting.units.clone(), drafting.matches.clone());
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let containers = (CONTAINERS, Side::Importing, form.containers.as_slice());
    for written in naming(drafting, containers, drafted) {
        let names = drafting.modules.expand(written);
        let new = names.iter().all(|name| !seen.contains(name));
        if new && matched(drafting, (form, undeclared), (written, &names), drafted) {
            seen.extend(names);
            continue;
        }
        if written.is_wild() {
            drafted.leave(Cause::Expanded, (CONTAINERS, &written.0), None);
        }
        for name in names {
            if !seen.insert(name.clone()) {
                continue;
            }
            let folders = drafting.places.folders(&name);
            match container(drafting, (form, undeclared), (&name, &folders)) {
                Ok(made) => contained(drafting, form, (written, &name, made), drafted),
                Err(why) => {
                    drafted.not = Some(why);
                    (*drafting.units, *drafting.matches) = before;
                    return;
                }
            }
        }
    }
}

/// Declares what the container `name` of `form`, that `written` names,
/// became.
fn contained<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    form: &Layers,
    (written, name, made): (&Expression, &str, Container),
    drafted: &mut Drafted,
) {
    absent(drafting, form, (&[name.to_owned()], name), drafted);
    match made {
        Container::Unit(folder, mut unit) => {
            let ruled = ruled(&unit.layers);
            if ruled.is_empty() && unit.exhaustive.is_none() {
                return;
            }
            tested(drafting, (written, name, &folder), drafted);
            drafted.layered.push(((None, folder.clone()), ruled));
            unit.words.clone_from(&drafted.words);
            drafting.units.insert(folder, unit);
        }
        Container::Forbids(units) => {
            let elements = elements(drafting, &form.stack, Some(name), drafted);
            forbids(drafting, &elements, drafted);
            for (folder, except) in units {
                let unit = drafting.units.entry(folder.clone()).or_default();
                unit.exhaustive = Some(except);
                unit.words.clone_from(&drafted.words);
                drafted.layered.push(((None, folder), Vec::new()));
            }
        }
    }
}
