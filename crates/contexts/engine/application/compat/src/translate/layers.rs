// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `layers` or an `independence` contract read into forbids: one for each element of a layer in each container, to the elements above it and to its siblings in an independent layer, avoiding every other element, as import-linter's routes step through none, each layer's union read once and shared by its elements' forbids; refused where two elements stand one inside the other, as grimp refuses them; and an exhaustive contract's children that no layer declares (4.3 and 4.4 of `docs/spec/compat.md`).

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use graph::{Role, Selector};
use rules::Forbids;

use super::{Among, Paired, Session, Side, absent, expanded, forbid_of, selector, within};
use crate::contract::{Independence, Layers};
use crate::fields::{Layer, Tail};
use crate::modules::{Modules, Scope};

/// Grimp's words for the layers of a contract, or the modules of an
/// `independence` contract, two of which stand one inside the other.
const NESTED: &str = "Modules have shared descendants.";

/// One element of a layer in one container.
struct Element {
    /// The place of its layer, the highest first.
    layer: usize,
    /// Whether its layer's elements may not import each other.
    independent: bool,
    /// Its module.
    name: String,
    /// Its selector, read once.
    set: Selector,
}

/// Returns the forbids of `form`, the contract `id`, and, where it is
/// exhaustive, the children of its containers that it leaves undeclared.
///
/// # Errors
///
/// Why the contract is not judged: a container outside the root packages,
/// a layer that is not optional and that grimp's graph does not hold, a
/// container of an exhaustive contract that the graph does not hold, a
/// module in two layers, or a container of any other contract that the graph
/// does not hold, the three in grimp's words, in that order.
pub(super) fn layered<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    id: &str,
    form: &Layers,
) -> Result<(Vec<Paired>, Vec<String>), String> {
    let containers = expanded(modules, &form.containers);
    let tails: Vec<&Tail> = form.stack.iter().flat_map(|layer| &layer.tails).collect();
    for container in &containers {
        if !session.roots.iter().any(|root| within(container, root)) {
            return Err(outside(container, &session.roots));
        }
        for tail in tails.iter().filter(|tail| !tail.optional) {
            let name = format!("{container}.{}", tail.name);
            if !modules.holds(&name) {
                return Err(format!(
                    "Missing layer in container '{container}': module {name} does not exist."
                ));
            }
        }
    }
    if form.containers.is_empty() {
        for tail in tails.iter().filter(|tail| !tail.optional) {
            if !modules.present(&tail.name) {
                return Err(format!(
                    "Missing layer '{0}': module {0} does not exist.",
                    tail.name
                ));
            }
        }
    }
    let undeclared = if form.exhaustive {
        left_undeclared(modules, &containers, form)?
    } else {
        Vec::new()
    };
    if let Some(why) = twice(&tails) {
        return Err(why);
    }
    if let Some(missing) = containers.iter().find(|name| !modules.holds(name)) {
        return Err(format!("Container {missing} does not exist."));
    }
    let homes: Vec<Option<&str>> = if form.containers.is_empty() {
        vec![None]
    } else {
        containers
            .iter()
            .map(|container| Some(container.as_str()))
            .collect()
    };
    let mut rules = Vec::new();
    for home in homes {
        let label = home.map_or_else(|| id.to_owned(), |home| format!("{id}/{home}"));
        rules.extend(of_elements(modules, session, &label, home, &form.stack)?);
    }
    Ok((rules, undeclared))
}

/// Returns the children of `containers` that `form` leaves undeclared, in
/// the order of their names, as import-linter's `_get_undeclared_modules`
/// finds them: a module that the codebase holds one part below a
/// container, as grimp's `find_children` gives it, whose last part is
/// neither the name of an element of a layer, as the layer writes it, nor
/// one of the contract's `exhaustive_ignores`.
///
/// # Errors
///
/// A container that the graph holds no module of, in grimp's words, as
/// grimp's `find_children` refuses it.
fn left_undeclared<R: Role>(
    modules: &Modules<'_, '_, R>,
    containers: &[String],
    form: &Layers,
) -> Result<Vec<String>, String> {
    let declared: BTreeSet<&str> = form
        .stack
        .iter()
        .flat_map(|layer| &layer.tails)
        .map(|tail| tail.name.as_str())
        .chain(form.exhaustive_ignores.iter().map(String::as_str))
        .collect();
    let mut undeclared = BTreeSet::new();
    for container in containers {
        if !modules.holds(container) {
            return Err(format!("\"{container}\" not present in the graph."));
        }
        for child in modules.children(container) {
            let last = child.rsplit('.').next().unwrap_or_default();
            if !declared.contains(last) {
                undeclared.insert(child);
            }
        }
    }
    Ok(undeclared.into_iter().collect())
}

/// Returns the forbids of `form`, the contract `id`: its modules one
/// independent layer.
///
/// # Errors
///
/// Why the contract is not judged: a module that grimp's graph does not
/// hold.
pub(super) fn independent<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    id: &str,
    form: &Independence,
) -> Result<Vec<Paired>, String> {
    let names = expanded(modules, &form.modules);
    if let Some(why) = absent(modules, &names) {
        return Err(why);
    }
    let layer = Layer {
        tails: names
            .into_iter()
            .map(|name| Tail {
                name,
                optional: false,
            })
            .collect(),
        independent: true,
    };
    of_elements(modules, session, id, None, &[layer])
}

/// Returns why `tails` may not be layers, in grimp's words, where a module
/// stands in more than one of them; none where none does.
fn twice(tails: &[&Tail]) -> Option<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut twice = std::collections::BTreeSet::new();
    for tail in tails {
        if !seen.insert(tail.name.as_str()) {
            twice.insert(tail.name.as_str());
        }
    }
    (!twice.is_empty()).then(|| {
        let listed: Vec<String> = twice.iter().map(|name| format!("'{name}'")).collect();
        format!(
            "Modules can only belong to one layer, but the following appear in more than one: {}.",
            listed.join(", ")
        )
    })
}

/// Returns why `container` may not hold layers, in import-linter's words.
fn outside(container: &str, roots: &[String]) -> String {
    match roots {
        [root] => format!(
            "Invalid container '{container}': a container must either be a subpackage of {root}, or {root} itself."
        ),
        _ => format!(
            "Invalid container '{container}': a container must either be a root package, or a subpackage of one of them. (The root packages are: {}.)",
            roots.join(", ")
        ),
    }
}

/// Returns the union of the sets of `elements`, none where there is none,
/// each element's selector shared and not read again.
fn joined<'e>(elements: impl IntoIterator<Item = &'e Element>) -> Option<Selector> {
    elements
        .into_iter()
        .map(|element| element.set.clone())
        .reduce(Selector::or)
}

/// Returns whether one of `elements` stands inside another, as a package.
fn nested(elements: &[Element]) -> bool {
    let names: BTreeSet<&str> = elements
        .iter()
        .map(|element| element.name.as_str())
        .collect();
    names.iter().any(|name| {
        std::iter::successors(name.rsplit_once('.'), |(above, _)| above.rsplit_once('.'))
            .any(|(above, _)| names.contains(above))
    })
}

/// Returns the forbids of `layers` in `home`, the container, or the
/// codebase where it is none, each id under `label`: each element's forbid
/// to the elements of every layer above it, and of its own where its layer
/// is independent, less itself, avoiding every element less itself; but
/// none of an external package, which imports nothing. Since
/// no element stands inside another, each set less the element is the
/// union of the others; and each layer's union, the union of every
/// element, and each side's names are made once, and shared by the
/// forbids of every element, so that a layer of many elements costs them
/// once and not once for each.
///
/// # Errors
///
/// Why the contract is not judged: two elements, one inside the other, as
/// grimp refuses them; or a selector that is refused.
fn of_elements<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    label: &str,
    home: Option<&str>,
    layers: &[Layer],
) -> Result<Vec<Paired>, String> {
    let mut elements: Vec<Element> = Vec::new();
    for (at, layer) in layers.iter().enumerate() {
        for tail in &layer.tails {
            let name =
                home.map_or_else(|| tail.name.clone(), |home| format!("{home}.{}", tail.name));
            let Some(text) = modules.imported(&name, Scope::Package) else {
                continue;
            };
            if elements.iter().any(|held| held.name == name) {
                continue;
            }
            elements.push(Element {
                layer: at,
                independent: layer.independent,
                name,
                set: selector(&text)?,
            });
        }
    }
    if nested(&elements) {
        return Err(NESTED.to_owned());
    }
    let Some(every) = joined(&elements) else {
        return Ok(Vec::new());
    };
    let mut reached: BTreeMap<usize, (Selector, Arc<Among>)> = BTreeMap::new();
    let mut rules = Vec::new();
    let importing = elements
        .iter()
        .filter(|element| modules.external(&element.name).is_none());
    for element in importing {
        let held: Vec<&Element> = elements
            .iter()
            .filter(|other| {
                other.layer < element.layer || (other.layer == element.layer && element.independent)
            })
            .collect();
        if !held.iter().any(|other| other.name != element.name) {
            continue;
        }
        let (to, imported) = match reached.entry(element.layer) {
            Entry::Occupied(made) => made.into_mut(),
            Entry::Vacant(place) => {
                let Some(to) = joined(held.iter().copied()) else {
                    continue;
                };
                let names = held
                    .iter()
                    .map(|other| (other.name.clone(), Scope::Package));
                place.insert((to, Among::of(names)))
            }
        };
        let to = if element.independent {
            to.clone().except(element.set.clone())
        } else {
            to.clone()
        };
        let avoiding = every.clone().except(element.set.clone());
        let rule = forbid_of(
            session,
            format!("{label}/{}", element.name),
            (element.set.clone(), to, Some(avoiding)),
            Forbids::Reaching,
        );
        rules.push(Paired {
            rule,
            importer: Side::Among(Among::of([(element.name.clone(), Scope::Package)])),
            imported: Side::Among(Arc::clone(imported)),
            overlapping: None,
        });
    }
    Ok(rules)
}
