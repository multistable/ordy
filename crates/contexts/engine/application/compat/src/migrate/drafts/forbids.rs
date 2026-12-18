// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `forbidden` contract and a `protected` one drafted as forbids, each judging what compat's reading of it judges (4.2 and 4.5 of `docs/spec/compat.md`): its modules written as its patterns write them, and what import-linter skips left out by its text, so that a module added later is judged as compat judges it.

use std::collections::{BTreeMap, BTreeSet};

use graph::Role;

use crate::contract::{Forbidden, Protected};
use crate::fields::Expression;
use crate::migrate::Cause;
use crate::migrate::sets::{Side, Written, except, named, naming, patterned, spelled, written};
use crate::modules::Scope;
use crate::translate::overlap;

use super::pairs::{Pair, covered, pair};
use super::{Drafted, Drafting, Form, Rule};

/// The key of a `forbidden` contract's sources.
const SOURCES: &str = "source_modules";

/// The key of its forbidden modules.
const TARGETS: &str = "forbidden_modules";

/// The key of a `protected` contract's protected modules.
const PROTECTED: &str = "protected_modules";

/// The key of its allowed importers.
const ALLOWED: &str = "allowed_importers";

/// A forbid drafted from a contract's expressions: its sources, the module
/// left out of them, its targets and the module left out of them.
type Sides<'e> = (
    Vec<&'e Expression>,
    Option<String>,
    Vec<&'e Expression>,
    Option<String>,
);

/// Returns the forbids of each of `sources` to each of `targets`, read in
/// `scope`: first one for each group of sources that can overlap none of
/// the same targets; then, for each target that a source can overlap, one
/// that leaves out by its text what import-linter skips; none where a pair
/// overlaps in no one module, which only the modules of the tree can tell.
fn sides<'e>(
    sources: &[&'e Expression],
    targets: &[&'e Expression],
    scope: Scope,
) -> Option<Vec<Sides<'e>>> {
    let mut groups: BTreeMap<Vec<usize>, Vec<&Expression>> = BTreeMap::new();
    let mut within: BTreeMap<(usize, String), Vec<&Expression>> = BTreeMap::new();
    let mut beside: BTreeMap<(usize, String), Vec<&Expression>> = BTreeMap::new();
    for (at, source) in sources.iter().enumerate() {
        let mut apart = Vec::new();
        for (of, target) in targets.iter().enumerate() {
            match pair(source, target, scope) {
                Pair::Apart => apart.push(of),
                Pair::Skipped => {}
                Pair::Sources(name) => within.entry((of, name)).or_default().push(source),
                Pair::Targets(name) => beside.entry((at, name)).or_default().push(target),
                Pair::Tangled => return None,
            }
        }
        if !apart.is_empty() {
            groups.entry(apart).or_default().push(source);
        }
    }
    let at = |held: &[&'e Expression], place: usize| held.get(place).copied();
    let groups = groups.into_iter().map(|(apart, sources)| {
        let targets = apart.iter().filter_map(|of| at(targets, *of)).collect();
        (sources, None, targets, None)
    });
    let within = within.into_iter().map(|((of, name), sources)| {
        let target = at(targets, of).into_iter().collect();
        (sources, Some(name), target, None)
    });
    let beside = beside.into_iter().map(|((of, name), targets)| {
        let source = at(sources, of).into_iter().collect();
        (source, None, targets, Some(name))
    });
    Some(groups.chain(within).chain(beside).collect())
}

/// Returns the patterns among `held`, one side of a contract read in
/// `scope`, of which a module can overlap one that the side `others` names:
/// those whose glob would name, once the tree grows, what import-linter
/// skips.
fn tied<'e>(held: &[&'e Expression], others: &[&Expression], scope: Scope) -> Vec<&'e Expression> {
    let ties = |one: &Expression| {
        let mut pairs = others.iter().map(|other| pair(one, other, scope));
        pairs.any(|pair| !matches!(pair, Pair::Apart | Pair::Skipped))
    };
    let held = held.iter().copied();
    held.filter(|one| one.is_wild() && ties(one)).collect()
}

/// Returns the sides of `sources` and `targets` grouped by the targets that
/// each source does not overlap on the tree, each module by module where
/// an expression's are split: what is written where their texts tell no one
/// module to leave out.
fn grouped<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (sources, targets): (&[Expression], &[Expression]),
    scope: Scope,
) -> Vec<(BTreeSet<String>, BTreeSet<String>)> {
    let targets = named(drafting, targets);
    let mut groups: BTreeMap<BTreeSet<String>, BTreeSet<String>> = BTreeMap::new();
    let mut sources = named(drafting, sources);
    sources.retain(|source| Side::Importing.takes(drafting, source));
    for source in sources {
        let apart: BTreeSet<String> = targets
            .iter()
            .filter(|target| !overlap(&source, target, scope))
            .cloned()
            .collect();
        if !apart.is_empty() {
            groups.entry(apart).or_default().insert(source);
        }
    }
    let sides = groups
        .into_iter()
        .map(|(targets, sources)| (sources, targets));
    sides.collect()
}

/// Lists each expression of `less`, the values of `key`, as one that does
/// not grow as its contract's, for its cause.
fn listed<'e>(
    drafted: &mut Drafted,
    key: &str,
    less: impl IntoIterator<Item = (Cause, &'e Expression)>,
) {
    for (cause, expression) in less {
        drafted.leave(cause, (key, &expression.0), None);
    }
}

/// Drafts `form`: one forbid for each of its [`sides`], on reaching, or on
/// naming where indirect imports are allowed, each pattern written as its
/// glob where one names alike; and where a pair of patterns overlaps in no
/// one module, the modules grouped as the tree holds them, and each pattern
/// that can overlap the other side written module by module and listed. A forbidden module inside the root packages that the
/// tree does not hold cannot be written, and is left.
pub(super) fn forbidden<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Forbidden,
    drafted: &mut Drafted,
) {
    let scope = form.scope;
    let sources = naming(drafting, (SOURCES, Side::Importing, &form.sources), drafted);
    let mut targets = Vec::new();
    for target in &form.targets {
        if target.is_wild() {
            let one = std::slice::from_ref(target);
            targets.extend(naming(drafting, (TARGETS, Side::Imported, one), drafted));
        } else if written(drafting, &target.0, scope).is_some() {
            targets.push(target);
        } else {
            drafted.leave(Cause::ForbidsNothing, (TARGETS, &target.0), None);
        }
    }
    let mut rules: Vec<(Written, Written)> = Vec::new();
    if let Some(sides) = sides(&sources, &targets, scope) {
        for (sources, outside, targets, beside) in sides {
            let mut side =
                |(key, side): (&str, Side), held: Vec<&Expression>, left: Option<String>| {
                    let (mut set, less) =
                        patterned(drafting, held, scope, &|name| side.takes(drafting, name));
                    listed(drafted, key, less);
                    if let Some(left) = left.and_then(|name| written(drafting, &name, scope)) {
                        set.texts = vec![except(&set.texts, &left.texts)];
                    }
                    set
                };
            let from = side((SOURCES, Side::Importing), sources, outside);
            rules.push((from, side((TARGETS, Side::Imported), targets, beside)));
        }
    } else {
        let split = [
            (SOURCES, tied(&sources, &targets, scope)),
            (TARGETS, tied(&targets, &sources, scope)),
        ];
        for (key, split) in &split {
            let split = split.iter().copied();
            listed(drafted, key, split.map(|one| (Cause::Expanded, one)));
        }
        let [(_, split_from), (_, split_to)] = &split;
        for (sources, targets) in grouped(drafting, (&form.sources, &form.targets), scope) {
            let mut side = |key: &str,
                            (held, split): (&[Expression], &[&Expression]),
                            kept: &BTreeSet<String>| {
                let (split, whole): (Vec<&Expression>, Vec<&Expression>) =
                    held.iter().partition(|one| split.contains(one));
                let (mut set, less) =
                    patterned(drafting, whole, scope, &|name| kept.contains(name));
                listed(drafted, key, less);
                let names = split.iter().flat_map(|one| drafting.modules.expand(one));
                let names: BTreeSet<String> = names.filter(|name| kept.contains(name)).collect();
                for one in names
                    .iter()
                    .filter_map(|name| written(drafting, name, scope))
                {
                    set.extend(&one);
                }
                set
            };
            let from = side(SOURCES, (&form.sources, split_from), &sources);
            rules.push((from, side(TARGETS, (&form.targets, split_to), &targets)));
        }
    }
    rules.retain(|(from, to)| !from.is_empty() && !to.is_empty());
    let many = rules.len() > 1;
    for (at, (from, to)) in rules.into_iter().enumerate() {
        let id = if many {
            format!("{}-{}", drafted.id, at + 1)
        } else {
            drafted.id.clone()
        };
        let paths = (from.placing(), to.placing());
        let form = Form::Forbid {
            from: from.texts,
            to: to.texts,
            avoiding: None,
            direct: form.indirect,
        };
        drafted.rules.push(Rule::of(id, form, paths));
    }
}

/// Drafts `form` as forbids on naming, from every file of the root packages
/// outside the allowed importers: one to every protected module, where the
/// allowed importers' own text covers each of them, so that no protected
/// module may name another; else, as compat reads it, one to each from
/// every file outside it too, and then a pattern of protected modules is
/// listed, since one rule for each module does not grow.
pub(super) fn protected<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Protected,
    drafted: &mut Drafted,
) {
    let scope = form.scope;
    let importers = naming(drafting, (ALLOWED, Side::Importing, &form.allowed), drafted);
    let (allowed, less) = patterned(drafting, importers, scope, &|name| {
        Side::Importing.takes(drafting, name)
    });
    listed(drafted, ALLOWED, less);
    let mut modules = Vec::new();
    for module in &form.modules {
        if module.is_wild() {
            let one = std::slice::from_ref(module);
            modules.extend(naming(drafting, (PROTECTED, Side::Imported, one), drafted));
        } else {
            modules.push(module);
        }
    }
    let roots: Vec<String> = drafting
        .session
        .roots
        .iter()
        .flat_map(|root| drafting.places.folders(root))
        .collect();
    let tops: Vec<String> = roots.iter().map(|root| format!("//{root}")).collect();
    let rule = |id: String, to: Written| {
        let inside = to.texts.iter().filter(|text| !text.starts_with("ext:"));
        let others = allowed.texts.iter().filter(|text| !to.texts.contains(text));
        let out: Vec<String> = inside.chain(others).cloned().collect();
        let placing = to.placing();
        let form = Form::Forbid {
            from: vec![except(&tops, &out)],
            to: to.texts,
            avoiding: None,
            direct: true,
        };
        Rule::of(id, form, (roots.clone(), placing))
    };
    let covers = |module: &&Expression| covered(&form.allowed, module, scope);
    if !modules.is_empty() && modules.iter().all(covers) {
        let (to, less) = patterned(drafting, modules, scope, &|_| true);
        listed(drafted, PROTECTED, less);
        drafted.rules.push(rule(drafted.id.clone(), to));
        return;
    }
    let wild = modules.iter().copied().filter(|module| module.is_wild());
    listed(
        drafted,
        PROTECTED,
        wild.map(|module| (Cause::Expanded, module)),
    );
    let protected: BTreeSet<String> = modules
        .iter()
        .flat_map(|module| drafting.modules.expand(module))
        .collect();
    let many = protected.len() > 1;
    for module in &protected {
        let id = if many {
            format!("{}-{}", drafted.id, spelled(module))
        } else {
            drafted.id.clone()
        };
        match written(drafting, module, scope) {
            Some(to) => drafted.rules.push(rule(id, to)),
            None => drafted.leave(Cause::ForbidsNothing, (PROTECTED, module), None),
        }
    }
}
