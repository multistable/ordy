// SPDX-License-Identifier: MIT OR Apache-2.0
//! An `acyclic_siblings` contract judged as import-linter 2.15 judges it on grimp 3.20: the packages whose children are judged, and for each, the imports between its children that grimp nominates to break their cycles, ported from grimp's `nominate_cycle_breakers` (4.6 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Role, View};

use crate::contract::Siblings;
use crate::fields::Expression;
use crate::modules::Modules;

/// The imports between children, by the importing child and the imported
/// one.
type Between = BTreeMap<(String, String), Vec<(String, String)>>;

/// The imports of a codebase, module to module, each once.
pub(crate) struct Imports(BTreeSet<(String, String)>);

/// What one package's children break: one importing child's imports of
/// another, nominated to break a cycle.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Nominated {
    /// The package.
    pub package: String,
    /// The importing child.
    pub importer: String,
    /// The imported child.
    pub imported: String,
    /// The imports between them, module to module, in order.
    pub imports: Vec<(String, String)>,
}

/// Returns the modules that `expressions` name, as import-linter asks that
/// each name something.
///
/// # Errors
///
/// An expression with no wildcard that names no module of the graph, or
/// one with a wildcard that matches none, in import-linter's words.
fn named<R: Role>(
    modules: &Modules<'_, '_, R>,
    expressions: &[Expression],
) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    for expression in expressions {
        let found = modules.expand(expression);
        if expression.is_wild() && found.is_empty() {
            return Err(format!(
                "The expression '{}' did not match any modules.",
                expression.0
            ));
        }
        if !expression.is_wild() && !modules.present(&expression.0) {
            return Err(format!("Module '{}' does not exist.", expression.0));
        }
        names.extend(found);
    }
    Ok(names)
}

/// Returns the packages of `form` whose children are judged, in the order
/// that import-linter visits them: each ancestor in the order of their
/// names, and below it each child, to the depth, but those skipped; a
/// package with fewer than two children is visited and not judged, and a
/// package that two ancestors reach is judged once, where it is first
/// reached.
///
/// # Errors
///
/// An expression given both as an ancestor and as a descendant skipped, or
/// one that names nothing, in import-linter's words; or an ancestor that
/// is an external package, in grimp's.
pub(crate) fn packages<R: Role>(
    modules: &Modules<'_, '_, R>,
    form: &Siblings,
) -> Result<Vec<String>, String> {
    let mut both: Vec<&Expression> = form
        .ancestors
        .iter()
        .filter(|ancestor| form.skipped.contains(ancestor))
        .collect();
    both.sort();
    if let Some(first) = both.first() {
        return Err(if first.is_wild() {
            format!(
                "Cannot skip descendant '{}' as the same expression is in ancestors.",
                first.0
            )
        } else {
            format!("Cannot skip '{}' as it is also an ancestor.", first.0)
        });
    }
    let ancestors = named(modules, &form.ancestors)?;
    let skipped = named(modules, &form.skipped)?;
    if ancestors
        .iter()
        .any(|name| modules.external(name).is_some())
    {
        return Err("Cannot find children of a squashed module.".to_owned());
    }
    let mut packages = Vec::new();
    for ancestor in &ancestors {
        visit(modules, ancestor, form.depth, &skipped, &mut packages);
    }
    let mut seen = BTreeSet::new();
    packages.retain(|package| seen.insert(package.clone()));
    Ok(packages)
}

/// Visits `package` with `depth` levels left below it.
fn visit<R: Role>(
    modules: &Modules<'_, '_, R>,
    package: &str,
    depth: usize,
    skipped: &BTreeSet<String>,
    packages: &mut Vec<String>,
) {
    let children = modules.children(package);
    if children.is_empty() {
        return;
    }
    if children.len() >= 2 {
        packages.push(package.to_owned());
    }
    if depth == 0 {
        return;
    }
    for child in children.iter().filter(|child| !skipped.contains(*child)) {
        visit(modules, child, depth - 1, skipped, packages);
    }
}

impl Imports {
    /// Returns the imports, module to module, of the edges that `view`
    /// follows between two files of `modules`.
    #[must_use]
    pub(crate) fn of<R: Role>(modules: &Modules<'_, '_, R>, view: &View<'_, R>) -> Self {
        let graph = modules.graph();
        let mut imports = BTreeSet::new();
        for file in graph.files() {
            let Some(from) = modules.name(file) else {
                continue;
            };
            for edge in graph.edges_from(file).filter(|edge| view.follows(edge)) {
                if let Some(to) = modules.name(edge.to) {
                    imports.insert((from.to_owned(), to.to_owned()));
                }
            }
        }
        Self(imports)
    }

    /// Returns the imports `pairs`, each importer with the module it
    /// imports.
    #[must_use]
    pub(crate) const fn listed(pairs: BTreeSet<(String, String)>) -> Self {
        Self(pairs)
    }

    /// Returns how many imports there are.
    #[must_use]
    pub(crate) fn count(&self) -> usize {
        self.0.len()
    }

    /// Returns the imports nominated to break the cycles among the
    /// children of `package`, `children` its children: for each pair of
    /// children of which the first imports the second against the order
    /// that grimp makes of them, the imports between the two.
    #[must_use]
    pub(crate) fn nominated(&self, package: &str, children: &[String]) -> Vec<Nominated> {
        if children.len() < 2 {
            return Vec::new();
        }
        let below = format!("{package}.");
        let child = |name: &str| -> Option<String> {
            let rest = name.strip_prefix(&below)?;
            let first = rest.split('.').next()?;
            let held = format!("{below}{first}");
            children.contains(&held).then_some(held)
        };
        let after = format!("{package}/");
        let imports = self
            .0
            .range((below.clone(), String::new())..(after, String::new()));
        breaking(children, between(imports, child))
            .map(|((downstream, upstream), imports)| Nominated {
                package: package.to_owned(),
                importer: downstream,
                imported: upstream,
                imports,
            })
            .collect()
    }

    /// Returns the imports that grimp nominates to break the cycles among
    /// `nodes`, each with every module below it, which share none: each
    /// import of one node's module by another's, against the order that
    /// grimp makes of them, in the order of the imports.
    #[must_use]
    pub(crate) fn breakers(&self, nodes: &[String]) -> Vec<(String, String)> {
        if nodes.len() < 2 {
            return Vec::new();
        }
        let node = |name: &str| -> Option<String> {
            nodes
                .iter()
                .find(|node| {
                    name.strip_prefix(node.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
                })
                .cloned()
        };
        let mut broken: Vec<(String, String)> = breaking(nodes, between(self.0.iter(), node))
            .flat_map(|(_, imports)| imports)
            .collect();
        broken.sort();
        broken
    }
}

/// Returns `imports` between the groups that `group` puts their modules
/// in, by the importing group and the imported one; an import within one
/// group, or of a module of none, is not among them.
fn between<'i>(
    imports: impl Iterator<Item = &'i (String, String)>,
    group: impl Fn(&str) -> Option<String>,
) -> Between {
    let mut between: Between = BTreeMap::new();
    for (from, to) in imports {
        let (Some(downstream), Some(upstream)) = (group(from), group(to)) else {
            continue;
        };
        if downstream != upstream {
            between
                .entry((downstream, upstream))
                .or_default()
                .push((from.clone(), to.clone()));
        }
    }
    between
}

/// Returns the imports of `between` that go against the order that grimp
/// makes of `groups`, by the importing group and the imported one.
fn breaking(
    groups: &[String],
    between: Between,
) -> impl Iterator<Item = ((String, String), Vec<(String, String)>)> {
    let order = ordered(groups, &between);
    let place = move |name: &str| order.iter().position(|held| held == name);
    between
        .into_iter()
        .filter(move |((downstream, upstream), _)| place(upstream) < place(downstream))
}

/// What is left of the children while they are ordered: each child's
/// imports of each, and what each imports of and is imported by those
/// left.
struct Left {
    /// How many imports, module to module, go from each child to each.
    weights: Vec<Vec<isize>>,
    /// Whether each child is still to be placed.
    open: Vec<bool>,
    /// How many children left each imports.
    out: Vec<usize>,
    /// How many children left import each.
    into: Vec<usize>,
    /// Each child's imports of those left, less theirs of it.
    difference: Vec<isize>,
}

/// The end of what is left that a round takes out.
#[derive(Clone, Copy)]
enum End {
    /// The children that no child left imports.
    Sources,
    /// The children that import no child left.
    Sinks,
}

/// Adds `by` to the item at `at` of `items`, where it has one.
fn add<T: std::ops::AddAssign + Copy>(items: &mut [T], at: usize, by: T) {
    if let Some(item) = items.get_mut(at) {
        *item += by;
    }
}

impl Left {
    /// Returns how many imports go from `from` to `to`.
    fn weight(&self, from: usize, to: usize) -> isize {
        self.weights
            .get(from)
            .and_then(|row| row.get(to))
            .copied()
            .unwrap_or(0)
    }

    /// Takes `node` out.
    fn take(&mut self, node: usize) {
        if let Some(open) = self.open.get_mut(node) {
            *open = false;
        }
        for other in 0..self.open.len() {
            let there = self.weight(node, other);
            if there > 0 {
                if let Some(into) = self.into.get_mut(other) {
                    *into = into.saturating_sub(1);
                }
                add(&mut self.difference, other, there);
            }
            let back = self.weight(other, node);
            if back > 0 {
                if let Some(out) = self.out.get_mut(other) {
                    *out = out.saturating_sub(1);
                }
                add(&mut self.difference, other, -back);
            }
        }
    }

    /// Returns the children left, by their place, for which `pick` holds.
    fn those(&self, pick: impl Fn(usize) -> bool) -> Vec<usize> {
        (0..self.open.len())
            .filter(|node| self.open.get(*node) == Some(&true) && pick(*node))
            .collect()
    }

    /// Returns the children left that no other child left imports, or
    /// that import none, as `counts` says.
    fn free(&self, counts: &[usize]) -> Vec<usize> {
        self.those(|node| counts.get(node) == Some(&0))
    }

    /// Takes out, round by round, the children at `end` of what is left,
    /// and returns each round.
    fn rounds(&mut self, end: End) -> Vec<Vec<usize>> {
        let mut rounds = Vec::new();
        loop {
            let round = match end {
                End::Sources => self.free(&self.into),
                End::Sinks => self.free(&self.out),
            };
            if round.is_empty() {
                return rounds;
            }
            for node in &round {
                self.take(*node);
            }
            rounds.push(round);
        }
    }
}

/// Returns grimp's order of `children`, `between` the imports from each
/// to each: the sources, found round by round; then those left, each the
/// one whose imports out outweigh its imports in the most, the first by
/// name where several do; then the sinks, the last found first.
fn ordered(children: &[String], between: &Between) -> Vec<String> {
    let mut names: Vec<&String> = children.iter().collect();
    names.sort();
    let size = names.len();
    let place: BTreeMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(at, name)| (name.as_str(), at))
        .collect();
    let mut state = Left {
        weights: vec![vec![0; size]; size],
        open: vec![true; size],
        out: vec![0; size],
        into: vec![0; size],
        difference: vec![0; size],
    };
    for ((from, to), imports) in between {
        let (Some(&from), Some(&to)) = (place.get(from.as_str()), place.get(to.as_str())) else {
            continue;
        };
        let weight = isize::try_from(imports.len()).unwrap_or(isize::MAX);
        if let Some(cell) = state.weights.get_mut(from).and_then(|row| row.get_mut(to)) {
            *cell = weight;
        }
        add(&mut state.out, from, 1);
        add(&mut state.into, to, 1);
        add(&mut state.difference, from, weight);
        add(&mut state.difference, to, -weight);
    }
    let sources: Vec<usize> = state.rounds(End::Sources).into_iter().flatten().collect();
    let sinks: Vec<usize> = state
        .rounds(End::Sinks)
        .into_iter()
        .rev()
        .flatten()
        .collect();
    let mut middle: Vec<usize> = Vec::new();
    loop {
        let mut best: Option<(usize, isize)> = None;
        for node in state.those(|_| true) {
            let here = state.difference.get(node).copied().unwrap_or(0);
            if best.is_none_or(|(_, held)| here > held) {
                best = Some((node, here));
            }
        }
        let Some((node, _)) = best else {
            break;
        };
        state.take(node);
        middle.push(node);
    }
    sources
        .into_iter()
        .chain(middle)
        .chain(sinks)
        .filter_map(|node| names.get(node).map(|name| (*name).clone()))
        .collect()
}
