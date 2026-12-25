// SPDX-License-Identifier: MIT OR Apache-2.0
//! Contracts checked on one graph: each read into rules, every rule judged at once with its contract's cut, each breach named by the pair of modules that it stands under in import-linter's terms, and each pair's chains, which share no import (5.1 and 5.2 of `docs/spec/compat.md`); the contracts read, and their pairs found, each apart from the others on a [`Spread`].

use std::collections::{BTreeMap, BTreeSet};

use graph::{
    Certainty, Cut, FileId, Graph, Head, Hop, Node, Role, Set, Signs, Spread, View, Witness,
};
use rules::{Breach, Forbidden, Forbids, Form, Judgment, Member, Proof, judge_all_without};

use crate::chains::apart;
use crate::contract::{Contract, made};
use crate::dead::warned;
use crate::modules::Modules;
use crate::nominate::Imports;
use crate::options::Options;
use crate::report::{Checked, Pair, Report, Unseen, Verdict};
use crate::table::{Reader, Table, built};
use crate::translate::{Paired, Session, Side, Translated, overlap, translated, within};

/// Returns the contracts of `options` checked on the graph of grimp 3.20's
/// modules, read from `graph`, whose roots are the folders `folders`, in
/// the order that stands for Python's path, the pieces that depend on none
/// of each other run on `spread`.
///
/// # Errors
///
/// Why no contract is checked, as import-linter stops: no root package
/// named, or one that is a module, that the path does not hold, or that
/// stands in a regular package.
pub fn check<R: Role>(
    graph: &Graph<'_, R>,
    folders: &[String],
    options: &Options,
    spread: &impl Spread,
) -> Result<Report, String> {
    let roots = options.roots();
    let table = Table::of(graph, folders, &roots).map_err(|unbuilt| unbuilt.to_string())?;
    let reader = Reader {
        table: &table,
        folders,
        roots: &roots,
        external: options.says("include_external_packages"),
    };
    let snapshot = built(graph, &reader)?;
    let contracts = contracts(options);
    let mut report = reported(&Graph::<Head>::of(&snapshot), options, &contracts, spread)?;
    warned(graph, &table, &contracts, &mut report);
    report.unseen = table.unseen();
    Ok(report)
}

/// Returns the contracts of `options` checked on `graph`, whose files are
/// grimp's modules already, as a graph recorded from grimp holds them, the
/// pieces that depend on none of each other run on `spread`.
///
/// # Errors
///
/// Why no contract is checked, as import-linter stops: no root package
/// named, or one that the graph does not hold.
pub fn check_modules<R: Role>(
    graph: &Graph<'_, R>,
    options: &Options,
    spread: &impl Spread,
) -> Result<Report, String> {
    reported(graph, options, &contracts(options), spread)
}

/// Returns the contracts that `options` declare, each made.
fn contracts(options: &Options) -> Vec<Contract> {
    let custom = options.custom();
    let declared = options.contracts.iter();
    declared.map(|declared| made(declared, &custom)).collect()
}

/// Returns `contracts`, those of `options`, checked on `graph`, as
/// [`check_modules`] checks them.
///
/// # Errors
///
/// As [`check_modules`].
fn reported<R: Role>(
    graph: &Graph<'_, R>,
    options: &Options,
    contracts: &[Contract],
    spread: &impl Spread,
) -> Result<Report, String> {
    let roots = options.roots();
    let point = options.point();
    let modules = Modules::of(graph, &roots, point);
    let external = options.says("include_external_packages");
    let session = Session::of(&modules, roots, (external, point))?;
    Ok(checked(&modules, &session, contracts, spread))
}

/// Returns the modules on `side` that `node` is of.
fn named<R: Role>(modules: &Modules<'_, '_, R>, side: &Side, node: Node<R>) -> Vec<String> {
    let graph = modules.graph();
    match (side, node) {
        (Side::Own, Node::File(file)) => {
            modules.name(file).map(str::to_owned).into_iter().collect()
        }
        (Side::Own, Node::External(package)) => graph
            .external_name(package)
            .map(str::to_owned)
            .into_iter()
            .collect(),
        (Side::Among(among), node) => among.naming(modules, node),
    }
}

/// Returns the node that a breach's member or reached file names.
fn node<R: Role>(modules: &Modules<'_, '_, R>, breach: &Breach<R>) -> Option<(Node<R>, Node<R>)> {
    let graph = modules.graph();
    let rules::Identity::Forbid {
        member, reached, ..
    } = &breach.identity
    else {
        return None;
    };
    let member = match member {
        Member::File(path) => Node::File(graph.file(path)?),
        Member::Unit(_) => return None,
    };
    let reached = match reached {
        Forbidden::File(path) => Node::File(graph.file(path)?),
        Forbidden::Package(name) => Node::External(graph.external(name)?),
        Forbidden::Missing(_) => return None,
    };
    Some((member, reached))
}

/// Returns the nodes of `witness`, in order.
fn nodes<R: Role>(witness: &Witness<R>) -> Vec<Node<R>> {
    std::iter::once(witness.start)
        .chain(witness.hops.iter().filter_map(Hop::to))
        .collect()
}

/// Returns `nodes` by their modules.
fn names<R: Role>(modules: &Modules<'_, '_, R>, nodes: &[Node<R>]) -> Vec<String> {
    let graph = modules.graph();
    nodes
        .iter()
        .map(|node| match *node {
            Node::File(file) => modules.name(file).unwrap_or_default().to_owned(),
            Node::External(package) => graph.external_name(package).unwrap_or_default().to_owned(),
        })
        .collect()
}

/// Returns a breach's chain, by its modules.
fn chain<R: Role>(modules: &Modules<'_, '_, R>, proof: &Proof<R>) -> Vec<String> {
    match proof {
        Proof::Chain(witness) => names(modules, &nodes(witness)),
        Proof::Hop(hop) => {
            let nodes: Vec<Node<R>> = std::iter::once(Node::File(hop.from()))
                .chain(hop.to())
                .collect();
            names(modules, &nodes)
        }
        Proof::Cycle { there, .. } => {
            let nodes: Vec<Node<R>> = there.witnesses().flat_map(nodes).collect();
            names(modules, &nodes)
        }
    }
}

/// What the chains of a contract's pairs are searched on: the view of the
/// rules' universe, and the contract's cut.
type Searched<'s, 'bytes, R> = (&'s View<'bytes, R>, &'s Cut<R>);

/// The pairs of modules that a contract's breaches stand under, each with
/// its chains, in the order that they are listed.
type Found = BTreeMap<(String, String), Vec<Vec<String>>>;

/// The files that start the breaches of one rule under each pair of
/// modules, and the nodes that they reach.
type Ends<R> = BTreeMap<(String, String), (BTreeSet<FileId<R>>, BTreeSet<Node<R>>)>;

/// Returns the pairs that `breaches` of `paired` stand under, with their
/// chains, merged into `pairs`: of a forbid on reaching, those that
/// [`apart`] gives, searched on `searched` from the files that start the
/// pair's breaches to the nodes that they reach, avoiding the rule's set to
/// avoid; of any other rule, each breach's proof.
fn pairs_of<R: Role>(
    modules: &Modules<'_, '_, R>,
    (paired, breaches): (&Paired, &[Breach<R>]),
    searched: Searched<'_, '_, R>,
    pairs: &mut Found,
) {
    let reaching = match &paired.rule.form {
        Form::Forbid {
            forbids: Forbids::Reaching,
            avoiding,
            ..
        } => Some(avoiding),
        Form::Forbid { .. } | Form::Acyclic { .. } => None,
    };
    let mut ends: Ends<R> = BTreeMap::new();
    let mut of_member: BTreeMap<Node<R>, Vec<String>> = BTreeMap::new();
    let mut of_reached: BTreeMap<Node<R>, Vec<String>> = BTreeMap::new();
    for breach in breaches {
        let Some((member, reached)) = node(modules, breach) else {
            continue;
        };
        let chain = reaching.is_none().then(|| chain(modules, &breach.proof));
        let from = of_member
            .entry(member)
            .or_insert_with(|| named(modules, &paired.importer, member));
        let to = of_reached
            .entry(reached)
            .or_insert_with(|| named(modules, &paired.imported, reached));
        for importer in from.iter() {
            for imported in to.iter() {
                if paired
                    .overlapping
                    .is_some_and(|scope| overlap(importer, imported, scope))
                {
                    continue;
                }
                let key = (importer.clone(), imported.clone());
                match (&chain, member) {
                    (Some(chain), _) => pairs.entry(key).or_default().push(chain.clone()),
                    (None, Node::File(file)) => {
                        let held = ends.entry(key).or_default();
                        held.0.insert(file);
                        held.1.insert(reached);
                    }
                    (None, Node::External(_)) => {
                        pairs.entry(key).or_default();
                    }
                }
            }
        }
    }
    let Some(avoiding) = reaching else {
        return;
    };
    let graph = modules.graph();
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Possible,
        followed: &paired.rule.followed,
    };
    let avoided: BTreeSet<FileId<R>> = avoiding
        .as_ref()
        .and_then(|avoiding| avoiding.set(graph, signs, None).ok())
        .map_or_else(BTreeSet::new, |set| {
            set.into_files(graph).files(graph).collect()
        });
    let view = searched.0.clone().without(searched.1);
    for (key, (from, to)) in ends {
        let chains = apart(&view, (&from, &to), &avoided);
        pairs
            .entry(key)
            .or_default()
            .extend(chains.iter().map(|chain| names(modules, chain)));
    }
}

/// What each rule of a contract is judged: its judgment, or none where
/// the rule is unbound.
type Judged<R> = Vec<Option<Judgment<R>>>;

/// A contract, with what it is read into and how its rules are judged.
type Of<'c, R> = (&'c Contract, (&'c Translated<R>, &'c Judged<R>));

/// Returns the judgments of the rules of each contract of `read`, in the
/// order of its rules, every rule judged at once with its contract's cut.
fn judged<R: Role>(modules: &Modules<'_, '_, R>, read: &[Translated<R>]) -> Vec<Judged<R>> {
    let mut rules = Vec::new();
    let mut cuts: Vec<&Cut<R>> = Vec::new();
    let mut owner: Vec<usize> = Vec::new();
    for (at, translated) in read.iter().enumerate() {
        if let Translated::Rules {
            rules: paired, cut, ..
        } = translated
        {
            for one in paired {
                rules.push(one.rule.clone());
                cuts.push(cut);
                owner.push(at);
            }
        }
    }
    let mut judged: Vec<Judged<R>> = read.iter().map(|_| Vec::new()).collect();
    for (at, judgment) in owner
        .into_iter()
        .zip(judge_all_without(modules.graph(), &rules, &cuts))
    {
        if let Some(of_contract) = judged.get_mut(at) {
            of_contract.push(judgment.ok());
        }
    }
    judged
}

/// Returns the pairs that the rules of `translated` are broken by, as
/// `judged` judges them in their order, each pair's chains searched on
/// `view`, and whether one of them is unbound.
fn found<R: Role>(
    modules: &Modules<'_, '_, R>,
    view: &View<'_, R>,
    (translated, judged): (&Translated<R>, &Judged<R>),
) -> (Found, bool) {
    let mut pairs: Found = BTreeMap::new();
    let mut unbound = false;
    if let Translated::Rules {
        rules: paired, cut, ..
    } = translated
    {
        for (one, judgment) in paired.iter().zip(judged) {
            match judgment {
                Some(judgment) => {
                    pairs_of(modules, (one, &judgment.breaches), (view, cut), &mut pairs);
                }
                None => unbound = true,
            }
        }
    }
    (pairs, unbound)
}

/// Returns `contract` checked: `translated`, what it is read into, with
/// the pairs `found` of its rules, `unbound` where one of them is; `whole`
/// is the imports of `view`, which a contract with no ignored import
/// nominates from, so that they are gathered once.
fn one<R: Role>(
    modules: &Modules<'_, '_, R>,
    (view, whole): (&View<'_, R>, &Imports),
    (contract, translated): (&Contract, &Translated<R>),
    (found, unbound): (Found, bool),
) -> Checked {
    let mut checked = Checked {
        id: contract.id.clone(),
        name: contract.name.clone(),
        kind: contract.kind.clone(),
        verdict: Verdict::Kept,
        pairs: Vec::new(),
        cycles: Vec::new(),
        undeclared: Vec::new(),
        ignored: 0,
        warnings: Vec::new(),
    };
    match translated {
        Translated::NotJudged(why) => checked.verdict = Verdict::NotJudged(why.clone()),
        Translated::Rules {
            ignored,
            warnings,
            undeclared,
            ..
        } => {
            checked.ignored = *ignored;
            checked.warnings.clone_from(warnings);
            checked.undeclared.clone_from(undeclared);
            checked.pairs = found
                .into_iter()
                .map(|((importer, imported), mut chains)| {
                    chains.sort();
                    Pair {
                        importer,
                        imported,
                        chains,
                    }
                })
                .collect();
            if unbound {
                checked.verdict = Verdict::NotJudged(
                    "a rule that it is read into names its own member".to_owned(),
                );
            } else if !checked.pairs.is_empty() || !checked.undeclared.is_empty() {
                checked.verdict = Verdict::Broken;
            }
        }
        Translated::Siblings {
            packages,
            cut,
            ignored,
            warnings,
        } => {
            checked.ignored = *ignored;
            checked.warnings.clone_from(warnings);
            let cut_imports =
                (!cut.is_empty()).then(|| Imports::of(modules, &view.clone().without(cut)));
            let imports = cut_imports.as_ref().unwrap_or(whole);
            checked.cycles = packages
                .iter()
                .flat_map(|package| imports.nominated(package, &modules.children(package)))
                .collect();
            checked.cycles.sort();
            if !checked.cycles.is_empty() {
                checked.verdict = Verdict::Broken;
            }
        }
    }
    checked
}

/// Returns each id that two contracts or more of `contracts` are given,
/// in order.
fn twice(contracts: &[Checked]) -> Vec<String> {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for checked in contracts {
        *seen.entry(checked.id.as_str()).or_default() += 1;
    }
    seen.into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(id, _)| id.to_owned())
        .collect()
}

/// Returns `contracts` checked on the graph of `modules`, read in
/// `session`: each contract read into rules on `spread`, every rule judged
/// at once, and each contract's pairs and nominated imports found on
/// `spread`, each apart from the others.
#[must_use]
pub(crate) fn checked<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    contracts: &[Contract],
    spread: &impl Spread,
) -> Report {
    let graph = modules.graph();
    let read: Vec<Translated<R>> = spread.each(contracts, &|contract| {
        translated(modules, session, contract)
    });
    let view = graph.view(Certainty::Possible, &session.followed);
    let universe = graph.files().filter(|file| {
        modules
            .name(*file)
            .is_some_and(|name| session.roots.iter().any(|root| within(name, root)))
    });
    let universe: Vec<FileId<R>> = universe.collect();
    let rules_view = view
        .clone()
        .within(&Set::of_files(universe.iter().copied(), []));
    let judged = judged(modules, &read);
    let whole = Imports::of(modules, &view);
    let each: Vec<Of<'_, R>> = contracts.iter().zip(read.iter().zip(&judged)).collect();
    let contracts: Vec<Checked> = spread.each(&each, &|(contract, of_contract)| {
        let found = found(modules, &rules_view, *of_contract);
        one(modules, (&view, &whole), (contract, of_contract.0), found)
    });
    let files = universe.len();
    let twice = twice(&contracts);
    Report {
        files,
        dependencies: whole.count(),
        contracts,
        twice,
        unseen: Unseen::default(),
    }
}
