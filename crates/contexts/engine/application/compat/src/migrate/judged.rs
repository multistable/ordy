// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration writes, read back as a check reads it and judged on the head: an exception that masks no breach of its rule nor a step of one, and an accept that takes on no breach, are dropped, since each would set nothing aside (16.7 of `docs/spec/rules.md`); and the native verdicts folded back to each contract.

use std::collections::{BTreeMap, BTreeSet};

use declarations::{Placed, Resolved, Says, Taken, read, read_local, resolve};
use graph::{
    Atoms, Certainty, FileId, Followed, Forest, Graph, IMPORT_STATEMENT, Node, Role, Selector, Set,
    Signs,
};
use rules::{
    Accept, Forbids, Form, Identity, Imports, Judgment, Rule, Stepping, Universe, judge_all_without,
};

use super::written::ROOT;
use super::{Migration, State, Written};

/// The rules and what sets them aside, read back.
pub(super) struct Back {
    /// The rules that the documents declare and that their units make.
    pub(super) rules: Vec<Rule>,
    /// What the documents make on the head.
    pub(super) resolved: Resolved,
}

/// A contract's native verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folded {
    /// The contract's id.
    pub id: String,
    /// Whether one of its rules is broken by a breach that no accept takes
    /// on, possible breaches among them, or what it became refuses the
    /// check, as a unit of its layers that leaves a child undeclared; none
    /// where it was not migrated.
    pub broken: Option<bool>,
}

/// Returns `files` read back on the head whose files are at `paths`, in
/// the order of their paths.
///
/// # Errors
///
/// The fault of a document, which a migration never writes.
pub(super) fn back(files: &[Written], paths: &[&str]) -> Result<Back, String> {
    let mut declarations = declarations::Declarations::default();
    let mut locals = Vec::new();
    for written in files {
        if written.file == ROOT {
            declarations = read(&written.document, ROOT).map_err(|fault| format!("{fault:?}"))?;
        } else {
            let local = read_local(&written.document, &written.file);
            locals.push(local.map_err(|fault| format!("{fault:?}"))?);
        }
    }
    declarations.locals = locals;
    let resolved = resolve(&declarations, paths);
    let rules = declarations
        .rules
        .iter()
        .chain(&resolved.rules)
        .chain(&resolved.declared)
        .map(|declared| declared.rule.clone())
        .collect();
    Ok(Back { rules, resolved })
}

/// Returns the set that `selector`, which follows no edge, names on
/// `graph`.
pub(crate) fn set<R: Role>(graph: &Graph<'_, R>, selector: &Selector) -> Option<Set<R>> {
    let every = Followed::up_to(graph::Point::Mentioned);
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Possible,
        followed: &every,
    };
    selector.set(graph, signs, None).ok()
}

/// Returns the edges that `rule` follows on `graph`, between files of its
/// universe, as a check reads them for its exceptions.
fn view<'g, R: Role>(graph: &Graph<'g, R>, rule: &Rule) -> graph::View<'g, R> {
    let naming = matches!(
        rule.form,
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        }
    );
    let followed = if naming {
        Followed::naming(rule.followed.point(), &[IMPORT_STATEMENT])
    } else {
        rule.followed.clone()
    };
    let view = graph.view(Certainty::Possible, &followed);
    match &rule.universe {
        Universe::Sources => view.sources(),
        Universe::WithTests => view,
        Universe::Named(named) => match set(graph, named.selector()) {
            Some(files) => view.within(&files),
            None => view,
        },
    }
}

/// Returns the imports that `placed`, an exception or an accept of
/// `rule`, masks on `graph`: each edge that the rule follows from a file of
/// its first end to a file or an external package of its second; of an
/// exception, with an end in the unit whose file holds it, where one does
/// (16.2 and 16.4); of an accept, wherever it stands, as the ignored import
/// that it was drafted from cuts it.
fn masks<R: Role>(graph: &Graph<'_, R>, rule: &Rule, placed: &Placed) -> Imports<R> {
    let (Some(from), Some(to)) = (set(graph, &placed.aside.from), set(graph, &placed.aside.to))
    else {
        return Imports::default();
    };
    let held = match placed.aside.taken {
        Taken::Exception => placed.unit.as_ref(),
        Taken::Accept { .. } => None,
    };
    let unit: Option<BTreeSet<FileId<R>>> = held.map(|name| {
        graph
            .unit(name)
            .map_or_else(BTreeSet::new, |unit| graph.unit_files(unit).collect())
    });
    let within = |file: FileId<R>| unit.as_ref().is_none_or(|unit| unit.contains(&file));
    let files: BTreeSet<FileId<R>> = to.files(graph).collect();
    let packages: BTreeSet<graph::ExternalId<R>> = to.externals().collect();
    let view = view(graph, rule);
    let mut masked = Imports::default();
    for file in from.files(graph) {
        for edge in view.edges_from(file) {
            if files.contains(&edge.to) && (within(file) || within(edge.to)) {
                masked.edges.insert((file, Node::File(edge.to)));
            }
        }
        if within(file) {
            for external in view.externals_from(file) {
                if packages.contains(&external.package) {
                    masked
                        .edges
                        .insert((file, Node::External(external.package)));
                }
            }
        }
    }
    masked
}

/// Returns the names that `selector` gives a breach's end on `graph`:
/// each file by its path, each unit of `units` all of whose files it
/// holds by its name, and each external package by its name.
fn named<R: Role>(
    graph: &Graph<'_, R>,
    selector: &Selector,
    units: &[(String, BTreeSet<String>)],
) -> BTreeSet<String> {
    let Some(set) = set(graph, selector) else {
        return BTreeSet::new();
    };
    let paths: BTreeSet<String> = set
        .files(graph)
        .filter_map(|file| graph.path(file).map(str::to_owned))
        .collect();
    let packages = set
        .externals()
        .filter_map(|package| graph.external_name(package).map(str::to_owned));
    let whole = units
        .iter()
        .filter(|(_, files)| !files.is_empty() && files.is_subset(&paths))
        .map(|(name, _)| name.clone());
    paths.iter().cloned().chain(packages).chain(whole).collect()
}

/// What a judgment of the documents read back gives.
pub(super) struct Judged<R: Role> {
    /// Each rule's judgment with its exceptions' cut, none where it is
    /// unbound.
    pub(super) judgments: Vec<Option<Judgment<R>>>,
    /// The breaches of each rule that its accepts' imports, cut too, would
    /// hide: what compat's ignored imports leave out and the exceptions do
    /// not.
    pub(super) hidden: Vec<Vec<Identity>>,
    /// Whether each placed exception or accept masks a breach of its rule
    /// or a step of one.
    pub(super) used: Vec<bool>,
    /// Each placed accept's ends, with its rule's place.
    pub(super) accepts: Vec<Option<(usize, Accept)>>,
    /// The imports that each placed exception and accept masks.
    pub(super) masks: Vec<Imports<R>>,
    /// The imports that each rule's exceptions mask.
    pub(super) designs: Vec<Imports<R>>,
}

/// The imports that each placed exception and accept of `back` masks on
/// `graph`, those that each rule's exceptions mask, and the cuts of each
/// rule: its exceptions', and its exceptions' with its accepts'.
type Masked<R> = (
    Vec<Imports<R>>,
    Vec<Imports<R>>,
    Vec<graph::Cut<R>>,
    Vec<graph::Cut<R>>,
);

/// Returns what `back`'s exceptions and accepts mask on `graph`.
fn masked<R: Role>(graph: &Graph<'_, R>, back: &Back, by_id: &BTreeMap<&str, usize>) -> Masked<R> {
    let mut designs: Vec<Imports<R>> = back.rules.iter().map(|_| Imports::default()).collect();
    let mut debts = designs.clone();
    let mut each = Vec::new();
    for placed in &back.resolved.asides {
        let at = placed.rule.as_deref().and_then(|id| by_id.get(id).copied());
        let rule = at.and_then(|at| back.rules.get(at));
        let mask = rule.map_or_else(Imports::default, |rule| masks(graph, rule, placed));
        let held = match &placed.aside.taken {
            Taken::Exception => &mut designs,
            Taken::Accept { .. } => &mut debts,
        };
        if let Some(cut) = at.and_then(|at| held.get_mut(at)) {
            cut.extend(mask.clone());
        }
        each.push(mask);
    }
    let cut = |imports: &Imports<R>| graph::Cut::of(imports.edges.iter().copied());
    let design: Vec<graph::Cut<R>> = designs.iter().map(cut).collect();
    let both: Vec<graph::Cut<R>> = designs
        .iter()
        .zip(&debts)
        .map(|(design, debt)| {
            let mut both = design.clone();
            both.extend(debt.clone());
            cut(&both)
        })
        .collect();
    (each, designs, design, both)
}

/// Returns the cuts of each rule of `back` on `graph`: its exceptions', and
/// its exceptions' with its accepts', which are what compat leaves out.
pub(super) fn cuts<R: Role>(graph: &Graph<'_, R>, back: &Back) -> [Vec<graph::Cut<R>>; 2] {
    let (_, _, design, both) = masked(graph, back, &by_id(back));
    [design, both]
}

/// Returns the place of each rule of `back` by its id.
fn by_id(back: &Back) -> BTreeMap<&str, usize> {
    let rules = back.rules.iter().enumerate();
    rules.map(|(at, rule)| (rule.id.as_str(), at)).collect()
}

/// Returns `back` judged on `graph`, its units given.
pub(super) fn judged<R: Role>(graph: &Graph<'_, R>, back: &Back, paths: &[&str]) -> Judged<R> {
    let by_id = by_id(back);
    let units: Vec<(String, BTreeSet<String>)> = back
        .resolved
        .units
        .iter()
        .map(|unit| {
            let files = unit.files.iter().filter_map(|at| paths.get(*at));
            (
                unit.name.clone(),
                files.map(|path| (*path).to_owned()).collect(),
            )
        })
        .collect();
    let (each, designs, design, both) = masked(graph, back, &by_id);
    let judge = |cuts: &[graph::Cut<R>]| -> Vec<Option<Judgment<R>>> {
        let cuts: Vec<&graph::Cut<R>> = cuts.iter().collect();
        let judged = judge_all_without(graph, &back.rules, &cuts);
        judged.into_iter().map(Result::ok).collect()
    };
    let judgments = judge(&design);
    let hidden = judgments
        .iter()
        .zip(judge(&both))
        .map(|(native, compat)| {
            let left: BTreeSet<&Identity> = compat
                .iter()
                .flat_map(|judgment| judgment.breaches.iter().map(|breach| &breach.identity))
                .collect();
            native
                .iter()
                .flat_map(|judgment| judgment.breaches.iter().map(|breach| &breach.identity))
                .filter(|identity| !left.contains(identity))
                .cloned()
                .collect()
        })
        .collect();
    let mut stepping = Stepping::new(graph);
    let mut used = Vec::new();
    let mut accepts = Vec::new();
    for (placed, mask) in back.resolved.asides.iter().zip(&each) {
        let at = placed.rule.as_deref().and_then(|id| by_id.get(id).copied());
        let rule = at.and_then(|at| back.rules.get(at).map(|rule| (at, rule)));
        used.push(rule.is_some_and(|(_, rule)| !stepping.steps(rule, mask).is_empty()));
        accepts.push(match (&placed.aside.taken, rule) {
            (Taken::Accept { .. }, Some((at, _))) => Some((
                at,
                Accept {
                    members: named(graph, &placed.aside.from, &units),
                    seconds: named(graph, &placed.aside.to, &units),
                    standing: false,
                },
            )),
            (Taken::Accept { .. } | Taken::Exception, _) => None,
        });
    }
    Judged {
        judgments,
        hidden,
        used,
        accepts,
        masks: each,
        designs,
    }
}

/// Returns the paths of `graph`'s files, in their order.
pub(super) fn paths_of<'g, R: Role>(graph: &Graph<'g, R>) -> Vec<&'g str> {
    let mut paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    paths.sort_unstable();
    paths
}

/// Returns the forest of the units that `back` makes on `graph`.
///
/// # Errors
///
/// Where the units make no forest, which a migration's never fail to.
pub(super) fn forest<R: Role>(
    graph: &Graph<'_, R>,
    back: &Back,
    paths: &[&str],
) -> Result<Forest<R>, String> {
    let units = back.resolved.units.iter().map(|unit| {
        let files = unit
            .files
            .iter()
            .filter_map(|at| graph.file(paths.get(*at)?));
        (unit.name.clone(), files.collect())
    });
    Forest::of(graph, units).map_err(|tangled| format!("the units make no forest: {tangled:?}"))
}

/// Returns whether `says`, a finding of the declarations, refuses the
/// check: each but a grant that is unused or overridden (5.1 of
/// `docs/spec/check.md`).
const fn refuses(says: &Says) -> bool {
    match says {
        Says::Unused { .. } | Says::Overridden { .. } => false,
        Says::MatchesNothing(..)
        | Says::NotExhaustive(_)
        | Says::SameName(_)
        | Says::NotAUnit(_)
        | Says::Outside(..)
        | Says::OverLimit(_) => true,
    }
}

/// Returns the codes of what `back`, judged on `graph` as `judged` gives
/// it, breaks or refuses: the id of each rule broken by a breach that no
/// accept takes on, judged on no graph, that matches nothing, or beside
/// which an exception masks nothing or an accept takes on nothing; and the
/// code of each finding of the declarations that refuses the check, that of
/// a local file's rule with no end in its unit among them, which the graph
/// tells (15.5 of `docs/spec/rules.md`).
fn refused<R: Role>(graph: &Graph<'_, R>, back: &Back, judged: &Judged<R>) -> BTreeSet<String> {
    let mut taken: BTreeMap<usize, Vec<&Accept>> = BTreeMap::new();
    for (at, accept) in judged.accepts.iter().flatten() {
        taken.entry(*at).or_default().push(accept);
    }
    let mut refused: BTreeSet<String> = BTreeSet::new();
    let atoms = Atoms::of(graph);
    for (at, (rule, judgment)) in back.rules.iter().zip(&judged.judgments).enumerate() {
        let accepts = taken.get(&at).map_or(&[][..], Vec::as_slice);
        let breaches = judgment
            .as_ref()
            .map_or(&[][..], |judgment| judgment.breaches.as_slice());
        let broken = judgment.is_none()
            || breaches
                .iter()
                .any(|breach| !accepts.iter().any(|accept| accept.takes(&breach.identity)));
        let idle = accepts
            .iter()
            .any(|accept| !breaches.iter().any(|breach| accept.takes(&breach.identity)));
        let nothing = rules::declared(rule, &atoms).is_ok_and(|unmatched| !unmatched.is_empty());
        if broken || idle || nothing {
            refused.insert(rule.id.clone());
        }
    }
    for (placed, used) in back.resolved.asides.iter().zip(&judged.used) {
        if !used && placed.aside.taken == Taken::Exception {
            refused.extend(placed.rule.clone());
        }
    }
    let Resolved {
        rules,
        declared,
        within,
        ..
    } = &back.resolved;
    let speaking: Vec<_> = rules.iter().chain(declared).cloned().collect();
    let held = declarations::within(&atoms, within, &speaking);
    let found = back.resolved.found.iter().chain(&held.found);
    let found = found.filter(|found| refuses(&found.says));
    refused.extend(found.map(|found| found.code.clone()));
    refused
}

/// Returns each contract of `migration` with its native verdict: its
/// documents read back as a check reads them and judged on `graph`, each
/// rule with its exceptions' cut, a breach that an accept takes on read as
/// an ignored import, and a possible breach as a broken one, as the
/// compatible reading follows every import as certain. A contract is
/// broken by what breaks or refuses one of its rules or the units whose
/// layers or exhaustive set it became, and every contract by what refuses
/// the check and is no contract's.
///
/// # Errors
///
/// Where the documents do not read back, which a migration's always do.
pub fn folded<R: Role>(graph: &Graph<'_, R>, migration: &Migration) -> Result<Vec<Folded>, String> {
    let paths = paths_of(graph);
    let back = back(&migration.files, &paths)?;
    let forest = forest(graph, &back, &paths)?;
    let united = graph.with_units(&forest);
    let judged = judged(&united, &back, &paths);
    let refused = refused(&united, &back, &judged);
    let codes = |contract: &super::Migrated| -> BTreeSet<String> {
        let units = contract
            .units
            .iter()
            .map(|unit| Selector::written_path(unit));
        contract.rules.iter().cloned().chain(units).collect()
    };
    let owned: BTreeSet<String> = migration.contracts.iter().flat_map(codes).collect();
    let whole = refused.iter().any(|code| !owned.contains(code));
    Ok(migration
        .contracts
        .iter()
        .map(|contract| Folded {
            id: contract.id.clone(),
            broken: match contract.state {
                State::NotMigrated(_) => None,
                State::Migrated => {
                    Some(whole || codes(contract).iter().any(|code| refused.contains(code)))
                }
            },
        })
        .collect())
}
