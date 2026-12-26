// SPDX-License-Identifier: MIT OR Apache-2.0
//! The freezing's one entry, `freeze`: each declaration placed and read for its flat form, drafted, and written as one file, with what is listed.

use std::collections::BTreeSet;

use declarations::{Declarations, Placed, Resolved, Says, resolve};
use graph::{Graph, Point, Role};
use rules::{Declaration, Form, Place};

use super::acyclic::{self, Generation};
use super::forbids::{self, Read};
use super::frozen::{Contract, Frozen, Listed, Listing};
use super::groups::{self, Held};
use super::imports::Imports;
use super::names::Names;
use super::settings::{self, Settings};
use super::{ignores, roots, units, written};

/// What the rules freeze to before they are written.
#[derive(Default)]
struct Drafts {
    /// The contracts of one rule or one `[[units]]`, with the settings of
    /// each.
    contracts: Vec<(Contract, Settings)>,
    /// The elements of groups of levels.
    elements: Vec<Held>,
    /// The generations of ancestors' descendants.
    generations: Vec<Generation>,
    /// What is listed, in no order.
    listed: Vec<Listed>,
    /// Whether a rule asks that the file include external packages.
    outward: bool,
}

/// Why nothing of a local file whose folder is no unit has a flat form.
const NO_UNIT: &str = "It stands in a folder that is no unit, so a check judges nothing that it declares, and refuses it `not_a_unit`.";

/// Why the grants of a local file have no flat form.
const GRANTS: &str =
    "What its unit may name outside it, and what of it others may name, has no flat form.";

/// Why a template's rule that no unit has has no flat form.
const NO_INSTANCE: &str = "Its template gives it to no unit, since no unit that applies the template stands in the tree, so a check judges it nowhere.";

/// Returns where `declaration` stands; the top's first line where no file
/// holds it.
fn place(declaration: &Declaration) -> Place {
    declaration.place.clone().unwrap_or(Place {
        file: String::new(),
        line: 0,
    })
}

impl Drafts {
    /// Lists `declaration` as `listing`, with why.
    fn list(&mut self, listing: Listing, declaration: &Declaration, why: String) {
        self.listed.push(Listed {
            place: place(declaration),
            listing,
            id: declaration.rule.id.clone(),
            why,
        });
    }

    /// Lists what `settings` of `declaration` write otherwise than they say.
    fn settled(&mut self, declaration: &Declaration, settings: &Settings) {
        for (listing, why) in &settings.listed {
            self.list(*listing, declaration, why.clone());
        }
    }

    /// Drafts the rule `declaration`, read on `graph`, whose names are
    /// `names`, and `resolved`, its contract's id `id` where it is the instance of a template.
    fn rule<R: Role>(
        &mut self,
        (graph, names): (&Graph<'_, R>, &Names),
        (resolved, declarations): (&Resolved, &Declarations),
        (declaration, id): (&Declaration, Option<String>),
    ) {
        let settings = match settings::settings((graph, names), declaration) {
            Ok(settings) => settings,
            Err(why) => return self.list(Listing::LeftOut, declaration, why),
        };
        self.outward |= settings.outward;
        let read = match &declaration.rule.form {
            Form::Forbid { .. } => {
                let reading = forbids::Reading {
                    names,
                    units: &declarations.units,
                };
                forbids::forbid(&reading, declaration, &settings)
            }
            Form::Acyclic { .. } => {
                match acyclic::generation((names, &resolved.units), declaration, &settings) {
                    Ok(generation) => {
                        self.settled(declaration, &settings);
                        self.generations.push(generation);
                        return;
                    }
                    Err(why) => Err(why),
                }
            }
        };
        match read {
            Ok(Read::Contract(mut contract, listed)) => {
                self.settled(declaration, &settings);
                for (listing, why) in listed {
                    self.list(listing, declaration, why);
                }
                if let Some(id) = id {
                    contract.id = id;
                }
                self.contracts.push((contract, settings));
            }
            Ok(Read::Element(element)) => {
                self.settled(declaration, &settings);
                self.elements.push((element, declaration.clone(), settings));
            }
            Err(why) => self.list(Listing::LeftOut, declaration, why),
        }
    }

    /// Drafts the contracts of the `[[units]]` of `declarations`, which
    /// `resolved` makes on the head whose names are `names`, and lists what
    /// has no flat form: what a closed unit may name, a local file's
    /// grants, all of a local file whose folder is no unit, and a
    /// template's rule that no unit has.
    fn units(&mut self, names: &Names, resolved: &Resolved, declarations: &Declarations) {
        let ids: Vec<String> = resolved
            .rules
            .iter()
            .map(|rule| rule.rule.id.clone())
            .collect();
        let reading = units::Reading {
            names,
            units: &resolved.units,
            rules: &ids,
        };
        let mut layered = Vec::new();
        for declared in &declarations.units {
            let read = units::units(&reading, declared);
            let left = read.left.into_iter().map(|left| (Listing::LeftOut, left));
            let narrowed = read
                .narrowed
                .into_iter()
                .map(|narrowed| (Listing::Narrowed, narrowed));
            for (listing, (id, why)) in left.chain(narrowed) {
                self.listed.push(Listed {
                    place: declared.place.clone(),
                    listing,
                    id,
                    why,
                });
            }
            layered.extend(read.contracts);
        }
        for (contract, settings) in groups::containers(layered) {
            for (listing, why) in &settings.listed {
                self.listed.push(Listed {
                    place: contract.place.clone(),
                    listing: *listing,
                    id: contract.id.clone(),
                    why: why.clone(),
                });
            }
            self.contracts.push((contract, settings));
        }
        let mut left = |place: Place, id: &str, why: &str| {
            self.listed.push(Listed {
                place,
                listing: Listing::LeftOut,
                id: id.to_owned(),
                why: why.to_owned(),
            });
        };
        for local in &declarations.locals {
            let place = local.place();
            let no_unit = resolved
                .found
                .iter()
                .any(|found| matches!(found.says, Says::NotAUnit(_)) && found.place == place);
            if no_unit {
                left(place, &local.folder, NO_UNIT);
            } else if !local.reads.is_empty() || !local.publishes.is_empty() {
                left(place, &local.folder, GRANTS);
            }
        }
        for template in &declarations.templates {
            for given in &template.given {
                let made = resolved
                    .given
                    .iter()
                    .any(|one| one.template == template.name && one.id == given.id);
                if !made {
                    left(given.place.clone(), &given.id, NO_INSTANCE);
                }
            }
        }
    }
}

/// Returns the rules of `declarations` that a check judges and that
/// `resolved` makes of them but the units' own, each with the contract id
/// of a template's instance: the root's rules, those of the local files,
/// and the instances of templates.
fn ruled<'r>(
    declarations: &'r Declarations,
    resolved: &'r Resolved,
) -> Vec<(&'r Declaration, Option<String>)> {
    let given: Vec<&str> = resolved
        .given
        .iter()
        .flat_map(|instances| instances.rules.iter().map(String::as_str))
        .collect();
    let instances = resolved
        .rules
        .iter()
        .filter(|declaration| given.contains(&declaration.rule.id.as_str()))
        .map(|declaration| {
            let id = crate::migrate::spelled(&declaration.rule.id);
            (declaration, Some(id))
        });
    declarations
        .rules
        .iter()
        .chain(&resolved.declared)
        .map(|declaration| (declaration, None))
        .chain(instances)
        .collect()
}

/// Lists, of `asides`, each that `listed` names with why.
fn aside_listed(listed: Vec<(Listing, Placed, String)>) -> Vec<Listed> {
    listed
        .into_iter()
        .map(|(listing, placed, why)| Listed {
            place: placed.aside.place,
            listing,
            id: placed.rule.unwrap_or(placed.named),
            why,
        })
        .collect()
}

/// Lists each rule of the contracts of `contracts` that `found` gives, by
/// their indexes, as `listing`, with why.
fn told(contracts: &[Contract], listing: Listing, found: Vec<(usize, String)>) -> Vec<Listed> {
    let mut listed = Vec::new();
    for (at, why) in found {
        let Some(contract) = contracts.get(at) else {
            continue;
        };
        for rule in &contract.rules {
            listed.push(Listed {
                place: contract.place.clone(),
                listing,
                id: rule.clone(),
                why: why.clone(),
            });
        }
    }
    listed
}

/// Lists each rule of `left`, the contracts that follow the imports up to
/// another point than `point`, the file's, left out.
fn minority(point: Point, left: &[Contract]) -> Vec<Listed> {
    let mut listed = Vec::new();
    for contract in left {
        let Some(own) = contract.point else {
            continue;
        };
        let why = format!(
            "It follows the imports up to `{}`, and the file's other contracts up to `{}`, which import-linter decides once for the whole run.",
            word(own),
            word(point)
        );
        for rule in &contract.rules {
            listed.push(Listed {
                place: contract.place.clone(),
                listing: Listing::LeftOut,
                id: rule.clone(),
                why: why.clone(),
            });
        }
    }
    listed
}

/// Returns `declarations`, read as a check reads them, frozen on `graph`,
/// the head's.
#[must_use]
pub fn freeze<R: Role>(graph: &Graph<'_, R>, declarations: &Declarations) -> Frozen {
    let names = Names::of(graph);
    let mut paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    paths.sort_unstable();
    paths.dedup();
    let resolved = resolve(declarations, &paths);
    let mut drafts = Drafts::default();
    for (declaration, id) in ruled(declarations, &resolved) {
        drafts.rule(
            (graph, &names),
            (&resolved, declarations),
            (declaration, id),
        );
    }
    drafts.units(&names, &resolved, declarations);
    let (grouped, refused) = groups::contracts(&drafts.elements);
    let (acyclic, unread) = acyclic::contracts(&names, std::mem::take(&mut drafts.generations));
    for (declaration, why) in refused.into_iter().chain(unread) {
        drafts.list(Listing::LeftOut, &declaration, why);
    }
    let contracts: Vec<Contract> = drafts
        .contracts
        .into_iter()
        .map(|(contract, _)| contract)
        .chain(grouped)
        .chain(acyclic)
        .collect();
    let contracts = groups::protected(contracts);
    let (point, mut kept, left) = written::parted(contracts);
    drafts.listed.extend(minority(point, &left));
    let none = BTreeSet::new();
    let imports = Imports::of((graph, &names), point, (|_: &str| true, &none));
    let roots = roots::roots(&names, &imports, &kept);
    let outward = drafts.outward || kept.iter().any(|contract| !contract.external.is_empty());
    let whole = if outward { &roots } else { &none };
    let within = |module: &str| names.reads(module, &roots);
    let read = Imports::of((graph, &names), point, (within, whole));
    let reading = (&names, &read, &resolved.units[..]);
    let ignored = ignores::ignored(reading, &resolved.asides, &mut kept);
    drafts.listed.extend(aside_listed(ignored));
    roots::allowed(&mut kept, &roots);
    let narrowed = roots::unimported(&mut kept, &read);
    let widened = roots::widened(&imports, &kept, &roots);
    for (listing, found) in [(Listing::Narrowed, narrowed), (Listing::Widened, widened)] {
        drafts.listed.extend(told(&kept, listing, found));
    }
    let (text, contracts) = written::file((point, &roots, outward), kept);
    drafts.listed.sort();
    drafts.listed.dedup();
    Frozen {
        text,
        contracts,
        listed: drafts.listed,
        read: names.read_of(&roots),
    }
}

/// Returns the word of `point`, as a rule's `when` writes it.
const fn word(point: Point) -> &'static str {
    match point {
        Point::AtImport => "at-import",
        Point::Loaded => "loaded",
        Point::Mentioned => "mentioned",
    }
}
