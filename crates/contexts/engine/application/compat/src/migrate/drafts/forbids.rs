// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `forbidden` contract and a `protected` one drafted as forbids, each judging what compat's reading of it judges (4.2 and 4.5 of `docs/spec/compat.md`): its modules written as its patterns write them, and what import-linter skips left out by its text, so that a module added later is judged as compat judges it.

use std::collections::{BTreeMap, BTreeSet};

use graph::Role;

use crate::contract::{Forbidden, Protected};
use crate::fields::Expression;
use crate::migrate::Cause;
use crate::migrate::places::Standing;
use crate::migrate::sets::{Side, Written, except, named, naming, patterned, spelled, written};
use crate::modules::Scope;
use crate::translate::{overlap, within};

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

/// Why a contract is not migrated where a pattern of it can name a pair
/// of which one module stands inside the other.
const INNER: &str = "No rule says it: import-linter 2.18 judges a pair of which one module stands inside the other less the inner one, and a pattern of it can name such pairs, of which no one rule says each.";

/// What a forbid writes of a source expression and a forbidden one, as
/// import-linter 2.18 checks their pairs.
enum Kept {
    /// Every pair, in one rule with the source's other targets.
    Apart,
    /// No pair: the two are one module, which import-linter skips.
    Same,
    /// Each pair less what is within this module, left out of the sources
    /// of a rule to the target alone.
    Sources(String),
    /// The same, left out of the targets of a rule from the source alone.
    Targets(String),
    /// Pairs that overlap in no one module, which only the modules of the
    /// tree tell.
    Tangled,
    /// Pairs of which one module stands inside a package that the tree
    /// holds, each judged less the inner module, which no one rule says for
    /// each module that a pattern names.
    Inner,
}

/// How a contract's forbids are drafted.
enum Shape<'e> {
    /// Each forbid, its sides told by the texts.
    Told(Vec<Sides<'e>>),
    /// One for each group of modules, as the tree holds them.
    Tangled,
    /// None: the contract is not migrated, as [`INNER`] says.
    Inner,
}

/// Returns whether `pattern`, of which `fixed` can hold a module, can name
/// one deeper than `fixed`.
fn deeper(pattern: &Expression, fixed: &Expression) -> bool {
    pattern.parts().count() > fixed.parts().count() || pattern.parts().any(|part| part == "**")
}

/// Returns what a forbid writes of `source` and `target`, read in `scope`,
/// where `package` tells the modules that the tree holds as packages: where
/// one module holds the other, the pair less the inner module, as 2.18
/// checks it, and the same module skipped, as every version skips it.
fn kept(
    (source, target): (&Expression, &Expression),
    scope: Scope,
    package: &impl Fn(&str) -> bool,
) -> Kept {
    let inside = |pattern: &Expression, fixed: &Expression| {
        scope == Scope::Package && pattern.is_wild() && package(&fixed.0) && deeper(pattern, fixed)
    };
    match pair(source, target, scope) {
        Pair::Apart => Kept::Apart,
        Pair::Skipped if inside(source, target) || inside(target, source) => Kept::Inner,
        Pair::Skipped if source.is_wild() || target.is_wild() || source.0 == target.0 => Kept::Same,
        Pair::Skipped if within(&source.0, &target.0) => Kept::Targets(source.0.clone()),
        Pair::Skipped => Kept::Sources(target.0.clone()),
        Pair::Sources(name) if name != target.0 => Kept::Sources(target.0.clone()),
        Pair::Sources(_) if inside(source, target) => Kept::Inner,
        Pair::Sources(name) => Kept::Sources(name),
        Pair::Targets(name) if name != source.0 => Kept::Targets(source.0.clone()),
        Pair::Targets(_) if inside(target, source) => Kept::Inner,
        Pair::Targets(name) => Kept::Targets(name),
        Pair::Tangled => Kept::Tangled,
    }
}

/// Returns the forbids of each of `sources` to each of `targets`, read in
/// `scope`: first one for each group of sources that can overlap none of
/// the same targets; then, for each target that a source can overlap, one
/// that leaves out by its text what import-linter 2.18 does not judge; none
/// where a pair overlaps in no one module, which only the modules of the
/// tree can tell, or where a pattern can name a module inside a package
/// that `package` tells, as [`kept`] reads them.
fn sides<'e>(
    (sources, targets): (&[&'e Expression], &[&'e Expression]),
    scope: Scope,
    package: &impl Fn(&str) -> bool,
) -> Shape<'e> {
    let mut groups: BTreeMap<Vec<usize>, Vec<&Expression>> = BTreeMap::new();
    let mut within: BTreeMap<(usize, String), Vec<&Expression>> = BTreeMap::new();
    let mut beside: BTreeMap<(usize, String), Vec<&Expression>> = BTreeMap::new();
    let mut tangled = false;
    for (at, source) in sources.iter().enumerate() {
        let mut apart = Vec::new();
        for (of, target) in targets.iter().enumerate() {
            match kept((source, target), scope, package) {
                Kept::Apart => apart.push(of),
                Kept::Same => {}
                Kept::Sources(name) => within.entry((of, name)).or_default().push(source),
                Kept::Targets(name) => beside.entry((at, name)).or_default().push(target),
                Kept::Tangled => tangled = true,
                Kept::Inner => return Shape::Inner,
            }
        }
        if !apart.is_empty() {
            groups.entry(apart).or_default().push(source);
        }
    }
    if tangled {
        return Shape::Tangled;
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
    Shape::Told(groups.chain(within).chain(beside).collect())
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
) -> Option<Vec<(BTreeSet<String>, BTreeSet<String>)>> {
    let targets = named(drafting, targets);
    let mut groups: BTreeMap<BTreeSet<String>, BTreeSet<String>> = BTreeMap::new();
    let mut sources = named(drafting, sources);
    sources.retain(|source| Side::Importing.takes(drafting, source));
    for source in sources {
        let (apart, overlapping): (BTreeSet<String>, BTreeSet<String>) = targets
            .iter()
            .cloned()
            .partition(|target| !overlap(&source, target, scope));
        if overlapping.iter().any(|target| *target != source) {
            return None;
        }
        if !apart.is_empty() {
            groups.entry(apart).or_default().insert(source);
        }
    }
    let sides = groups
        .into_iter()
        .map(|(targets, sources)| (sources, targets));
    Some(sides.collect())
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

/// Returns the two sets of each of `sides`, read in `scope`, each pattern
/// written as its glob where one names alike, and each module that a side
/// leaves out taken from its set.
fn told<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    sides: Vec<Sides<'_>>,
    scope: Scope,
    drafted: &mut Drafted,
) -> Vec<(Written, Written)> {
    let mut rules = Vec::new();
    for (sources, outside, targets, beside) in sides {
        let mut side = |(key, side): (&str, Side), held: Vec<&Expression>, left: Option<String>| {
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
    rules
}

/// Returns the two sets of each of `groups`, the modules of `form` grouped
/// as the tree holds them, each pattern of `sources` and `targets` that can
/// overlap the other side written module by module and listed.
fn tangled<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Forbidden,
    (sources, targets): (&[&Expression], &[&Expression]),
    groups: Vec<(BTreeSet<String>, BTreeSet<String>)>,
    drafted: &mut Drafted,
) -> Vec<(Written, Written)> {
    let scope = form.scope;
    let split = [
        (SOURCES, tied(sources, targets, scope)),
        (TARGETS, tied(targets, sources, scope)),
    ];
    for (key, split) in &split {
        let split = split.iter().copied();
        listed(drafted, key, split.map(|one| (Cause::Expanded, one)));
    }
    let [(_, split_from), (_, split_to)] = &split;
    let mut rules = Vec::new();
    for (sources, targets) in groups {
        let mut side = |key: &str,
                        (held, split): (&[Expression], &[&Expression]),
                        kept: &BTreeSet<String>| {
            let (split, whole): (Vec<&Expression>, Vec<&Expression>) =
                held.iter().partition(|one| split.contains(one));
            let (mut set, less) = patterned(drafting, whole, scope, &|name| kept.contains(name));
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
    rules
}

/// Returns what a forbid to `to` that follows routes avoids: what the tree
/// holds of an external package's name, since import-linter follows no route
/// out of an external package; and nothing for a module of a root package
/// that it does not see, which is written as one that it sees.
fn avoiding(to: &Written) -> Option<Vec<String>> {
    let standing = to.standing.iter().filter(|one| !one.is_unseen());
    let standing: Vec<String> = standing.map(Standing::text).collect();
    (!standing.is_empty()).then_some(standing)
}

/// Drafts `form`: one forbid for each of its [`sides`], on reaching, or on
/// naming where indirect imports are allowed, as [`told`] writes them; and
/// where a pair of patterns overlaps in no one module, the modules grouped
/// as the tree holds them, as [`tangled`] writes them. A forbidden module
/// inside the root packages that compat does not see is written by the path
/// of what an import of it loads, and listed, since the rule is then stricter
/// than the contract; one by which an import loads nothing cannot be written,
/// and is left; and a contract whose pairs of a module inside another no
/// one rule writes is not migrated, as [`INNER`] says.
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
        } else if let Some(one) = written(drafting, &target.0, scope) {
            if one.standing.iter().any(Standing::is_unseen) {
                drafted.leave(Cause::UnseenModule, (TARGETS, &target.0), None);
            }
            targets.push(target);
        } else {
            drafted.leave(Cause::ForbidsNothing, (TARGETS, &target.0), None);
        }
    }
    let package = |name: &str| drafting.modules.package(name);
    let rules = match sides((&sources, &targets), scope, &package) {
        Shape::Told(sides) => Some(told(drafting, sides, scope, drafted)),
        Shape::Tangled => grouped(drafting, (&form.sources, &form.targets), scope)
            .map(|groups| tangled(drafting, form, (&sources, &targets), groups, drafted)),
        Shape::Inner => None,
    };
    let Some(mut rules) = rules else {
        drafted.not = Some(INNER.to_owned());
        return;
    };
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
            avoiding: avoiding(&to).filter(|_| !form.indirect),
            to: to.texts,
            direct: form.indirect,
        };
        drafted
            .rules
            .push(Rule::of(id, form, paths).joining(to.standing));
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
        let outside = |text: &String| to.standing.iter().any(|one| one.text() == *text);
        let inside = to.texts.iter();
        let inside = inside.filter(|text| !text.starts_with("ext:") && !outside(text));
        let others = allowed.texts.iter().filter(|text| !to.texts.contains(text));
        let out: Vec<String> = inside.chain(others).cloned().collect();
        let placing = to.placing();
        let form = Form::Forbid {
            from: vec![except(&tops, &out)],
            to: to.texts,
            avoiding: None,
            direct: true,
        };
        Rule::of(id, form, (roots.clone(), placing)).joining(to.standing)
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
