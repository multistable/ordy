// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule set judged as a check counts it: each breach by its identity and its certainty, those of a forbid on reaching read from one closure of each view, split at the set to avoid, whose columns are the nodes of the second sets that its forbids ask, so that the forbids that a template gives each of many units share it; and a breach's chain found only where it is asked for (1.5, 1.32 and 7.14 of `docs/spec/rules.md`, 4.6 of `docs/spec/check.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use graph::{Certainty, Cut, Followed, Graph, Node, Point, Role, Set, Unbound, View};

use super::Reading;
use super::asked::{Asked, Held};
use super::plan::{self, Ask, Target};
use super::whole::{UNIT_GRAPH_PAYS, one_graph};
use crate::breach::{Forbidden, Identity, Proof};
use crate::rule::{Forbids, Form, Rule};
use crate::verdict::{Found, Verdict};

/// A breach of a rule as a check counts it: its identity, its certainty,
/// and its proof, or what finds it.
pub(crate) struct Counted<R: Role> {
    /// What names the breach.
    pub(crate) identity: Identity,
    /// Certain where the lenient reading finds it; possible where the
    /// strict reading alone does.
    pub(crate) certainty: Certainty,
    /// Its proof, or what finds it.
    proved: Proved<R>,
}

/// How a breach is proved.
enum Proved<R: Role> {
    /// By its proof, built as the rule was judged.
    Built(Proof<R>),
    /// By the chain, found when it is asked for, from the files of the
    /// member at its place among those of the reading that found the
    /// breach to the node that it reaches.
    Unbuilt {
        /// The member's place.
        member: usize,
        /// The node of the second set that it reaches.
        node: Node<R>,
    },
}

/// What finds the chain of a breach that one reading found of a forbid on
/// reaching: the view of the rule on it, its members, and its set to
/// avoid.
#[derive(Clone)]
struct Chained<'a, R: Role> {
    /// The view.
    view: View<'a, R>,
    /// The members, in the order of their names.
    members: Rc<[Held<R>]>,
    /// The set to avoid, empty where the rule has none.
    avoided: Set<R>,
}

/// A rule judged as a check counts it: its verdict, its breaches in the
/// order of their identities, and what finds the chain of each that was
/// counted with none.
pub(crate) struct Tally<'a, R: Role> {
    /// The rule's verdict.
    pub(crate) verdict: Verdict,
    /// Every breach of the strict reading, each once, certain where the
    /// lenient reading finds it too.
    pub(crate) breaches: Vec<Counted<R>>,
    /// What finds a chain on the strict reading, and on the lenient one.
    chained: [Option<Chained<'a, R>>; 2],
}

/// What one reading finds of a rule: each breach by its identity, with how
/// it is proved, and what finds a chain where one was not built.
struct Read<'a, R: Role> {
    /// The breaches.
    found: BTreeMap<Identity, Proved<R>>,
    /// What finds a chain.
    chained: Option<Chained<'a, R>>,
}

impl<R: Role> Default for Read<'_, R> {
    fn default() -> Self {
        Self {
            found: BTreeMap::new(),
            chained: None,
        }
    }
}

impl<'a, R: Role> Tally<'a, R> {
    /// Returns the proof of `breach`, a breach of this rule: as the rule
    /// was judged, or the chain from its member's files to what it reaches,
    /// found now on the view of the reading that found it, as the judgment
    /// of [`judge_all`](super::judge_all) proves it (3.1, 3.2).
    pub(crate) fn proof(&self, breach: &Counted<R>) -> Option<Proof<R>> {
        let (member, node) = match &breach.proved {
            Proved::Built(proof) => return Some(proof.clone()),
            Proved::Unbuilt { member, node } => (*member, *node),
        };
        let reading = match breach.certainty {
            Certainty::Certain => 1,
            Certainty::Possible => 0,
        };
        let chained = self.chained.get(reading)?.as_ref()?;
        let held = chained.members.get(member)?;
        let from = Set::of_files(held.files.iter().copied(), []);
        let to = match node {
            Node::File(file) => Set::of_files([file], []),
            Node::External(package) => Set::of_files([], [package]),
        };
        let chains = chained.view.chains(&from, &to, &chained.avoided);
        chains.into_iter().next().map(Proof::Chain)
    }

    /// Returns the tally of the two readings' breaches, joined as a
    /// judgment joins them (5.2, 5.3).
    fn of(strict: Read<'a, R>, lenient: Read<'a, R>) -> Self {
        let verdict = if !lenient.found.is_empty() {
            Verdict::Broken
        } else if !strict.found.is_empty() {
            Verdict::PossiblyBroken
        } else {
            Verdict::Kept
        };
        let mut breaches: BTreeMap<Identity, (Certainty, Proved<R>)> = strict
            .found
            .into_iter()
            .map(|(identity, proved)| (identity, (Certainty::Possible, proved)))
            .collect();
        for (identity, proved) in lenient.found {
            breaches.insert(identity, (Certainty::Certain, proved));
        }
        let breaches = breaches
            .into_iter()
            .map(|(identity, (certainty, proved))| Counted {
                identity,
                certainty,
                proved,
            })
            .collect();
        Self {
            verdict,
            breaches,
            chained: [strict.chained, lenient.chained],
        }
    }
}

/// Returns each rule of `rules` judged on `graph` as a check counts it, in
/// their order, or [`Unbound`] for a rule whose subject, or set to avoid,
/// names the member in hand: what [`judge_all`](super::judge_all) finds of
/// it, each breach by its identity and its certainty, the strict reading
/// first and the lenient one only for the rules that it finds broken. A
/// forbid on reaching is counted from one closure of its view, split at its
/// set to avoid where it has one, whose columns are the nodes of the second
/// sets of every such forbid that follows that view and avoids that set, so
/// that a form that many units share costs one closure and not one for each
/// unit; its breaches' chains are found only where [`Tally::proof`] asks
/// for one. Every other rule is judged as `judge_all` judges it, and so is
/// a group of forbids whose closure would take more than `UNIT_GRAPH_PAYS`
/// words, each breach with its proof.
pub(crate) fn tallied<'a, R: Role>(
    graph: &Graph<'a, R>,
    rules: &[Rule],
) -> Vec<Result<Tally<'a, R>, Unbound>> {
    let mut asked = Asked::new(graph);
    let every = vec![true; rules.len()];
    let strict = read(&mut asked, rules, Reading::Strict, &every);
    let broken: Vec<bool> = strict
        .iter()
        .map(|read| read.as_ref().is_ok_and(|read| !read.found.is_empty()))
        .collect();
    let lenient = if one_graph(graph) {
        None
    } else {
        Some(read(&mut asked, rules, Reading::Lenient, &broken))
    };
    let mut lenient = lenient.map(Vec::into_iter);
    strict
        .into_iter()
        .map(|strict| {
            let strict = strict?;
            let lenient = match lenient.as_mut() {
                Some(each) => each.next().unwrap_or_else(|| Ok(Read::default()))?,
                None => Read {
                    found: strict
                        .found
                        .iter()
                        .map(|(identity, proved)| (identity.clone(), proved.again()))
                        .collect(),
                    chained: strict.chained.clone(),
                },
            };
            Ok(Tally::of(strict, lenient))
        })
        .collect()
}

impl<R: Role> Proved<R> {
    /// Returns the same.
    fn again(&self) -> Self {
        match self {
            Self::Built(proof) => Self::Built(proof.clone()),
            Self::Unbuilt { member, node } => Self::Unbuilt {
                member: *member,
                node: *node,
            },
        }
    }
}

/// What a group of forbids on reaching shares: its universe's number, its
/// point, its labels, and the number of the set that it avoids.
type Shared = (usize, Point, Vec<String>, Option<usize>);

/// Returns what `reading` finds of each rule of `rules` that `which`
/// names, in their order: nothing of a rule that it does not name.
fn read<'a, R: Role>(
    asked: &mut Asked<'a, R>,
    rules: &[Rule],
    reading: Reading,
    which: &[bool],
) -> Vec<Result<Read<'a, R>, Unbound>> {
    let mut found: Vec<Result<Read<'a, R>, Unbound>> =
        rules.iter().map(|_| Ok(Read::default())).collect();
    let mut groups: BTreeMap<Shared, Vec<Ask<R>>> = BTreeMap::new();
    let mut listed = vec![false; rules.len()];
    for (at, rule) in rules.iter().enumerate() {
        if !which.get(at).copied().unwrap_or(false) {
            continue;
        }
        let Form::Forbid {
            forbids: Forbids::Reaching,
            avoiding,
            ..
        } = &rule.form
        else {
            set(&mut listed, at);
            continue;
        };
        let grouped = grouped(asked, rule, at, reading, avoiding.as_ref());
        match grouped {
            Ok((shared, ask)) => groups.entry(shared).or_default().push(ask),
            Err(unbound) => put(&mut found, at, Err(unbound)),
        }
    }
    let files = asked.graph().files().len();
    for ((universe, point, labels, avoided), asks) in groups {
        let named: Vec<&str> = labels.iter().map(String::as_str).collect();
        let view = asked.view(
            universe,
            reading.positive(),
            &Followed::naming(point, &named),
        );
        let avoided = avoided
            .and_then(|at| asked.get(at).cloned())
            .unwrap_or_else(|| Set::of_files([], []));
        let nodes = nodes(asked, &asks);
        if nodes.len().div_ceil(64).saturating_mul(files) > UNIT_GRAPH_PAYS {
            for ask in &asks {
                set(&mut listed, ask.rule);
            }
            continue;
        }
        let chained = Chained {
            view,
            members: Rc::from(Vec::new()),
            avoided,
        };
        for (at, one) in counted(asked, rules, &chained, (asks, &nodes)) {
            put(&mut found, at, Ok(one));
        }
    }
    let pays = match reading {
        Reading::Strict => UNIT_GRAPH_PAYS,
        Reading::Lenient => usize::MAX,
    };
    let judged = plan::found(asked, rules, reading, (&listed, &[]), pays);
    for (at, one) in judged.into_iter().enumerate() {
        if listed.get(at).copied().unwrap_or(false) {
            put(&mut found, at, one.map(built));
        }
    }
    found
}

/// Returns `found`, each breach with its proof, as what a reading finds.
fn built<'a, R: Role>(found: Found<R>) -> Read<'a, R> {
    Read {
        found: found
            .into_iter()
            .map(|(identity, proof)| (identity, Proved::Built(proof)))
            .collect(),
        chained: None,
    }
}

/// Returns what `rule`, a forbid on reaching at `at` of its rule set, asks
/// on `reading`, with what it shares with the forbids judged on one
/// closure with it: its universe, what it follows and the set that it
/// avoids, `avoiding`.
///
/// # Errors
///
/// Returns [`Unbound`] where its subject, or its set to avoid, names the
/// member in hand (1.33).
fn grouped<R: Role>(
    asked: &mut Asked<'_, R>,
    rule: &Rule,
    at: usize,
    reading: Reading,
    avoiding: Option<&graph::Selector>,
) -> Result<(Shared, Ask<R>), Unbound> {
    if avoiding.is_some_and(graph::Selector::names_a_member) {
        return Err(Unbound);
    }
    let ask = plan::ask(asked, rule, at, reading)?;
    let avoided = avoiding
        .map(|avoiding| asked.set(avoiding, ask.universe, reading.flipped(), &rule.followed))
        .transpose()?;
    let labels = rule.followed.labels().map(str::to_owned).collect();
    let shared = (ask.universe, rule.followed.point(), labels, avoided);
    Ok((shared, ask))
}

/// Returns the nodes of the second sets that `asks` ask, each once, in
/// their order: a file before an external package, each by its id.
fn nodes<R: Role>(asked: &Asked<'_, R>, asks: &[Ask<R>]) -> Vec<Node<R>> {
    let graph = asked.graph();
    let mut nodes: BTreeSet<Node<R>> = BTreeSet::new();
    let mut add = |set: &Set<R>| {
        nodes.extend(set.files(graph).map(Node::File));
        nodes.extend(set.externals().map(Node::External));
    };
    for ask in asks {
        match &ask.target {
            Target::Static(at) => asked.get(*at).into_iter().for_each(&mut add),
            Target::PerMember(sets) => sets.iter().for_each(&mut add),
            Target::Members => {}
        }
    }
    nodes.into_iter().collect()
}

/// Returns the breaches of each forbid of `asks`, which follow the view of
/// `chained` and avoid its set, by its place in `rules`: each member and
/// node of its second set that a file of the member reaches by a route
/// that takes no step in the set, read from one closure of the view split
/// at the set, a column for each of `nodes`. Each file of the set stands
/// as two there (1.32): the file of the split view, which ends routes and
/// follows no edge out; and, where it is a member's, one that starts them,
/// read from what its own edges reach.
fn counted<'a, R: Role>(
    asked: &Asked<'a, R>,
    rules: &[Rule],
    chained: &Chained<'a, R>,
    (asks, nodes): (Vec<Ask<R>>, &[Node<R>]),
) -> Vec<(usize, Read<'a, R>)> {
    let graph = asked.graph();
    let (view, avoided) = (&chained.view, &chained.avoided);
    let split = split(view, avoided);
    let closure = split.closure_on(nodes);
    let column = |node: Node<R>| nodes.binary_search(&node).ok();
    let mut found = Vec::new();
    for ask in asks {
        let Some(rule) = rules.get(ask.rule) else {
            continue;
        };
        let mut breaches: BTreeMap<Identity, Proved<R>> = BTreeMap::new();
        for (member, held) in ask.members.iter().enumerate() {
            let to = match &ask.target {
                Target::Static(at) => asked.get(*at),
                Target::PerMember(sets) => sets.get(member),
                Target::Members => None,
            };
            let Some(to) = to else {
                continue;
            };
            let mut reached: BTreeSet<usize> = BTreeSet::new();
            for file in &held.files {
                reached.extend(closure.reached(*file));
                if avoided.holds_file(graph, *file) {
                    for edge in view.edges_from(*file) {
                        reached.extend(closure.reached(edge.to));
                    }
                    let out = view.externals_from(*file);
                    reached.extend(out.filter_map(|edge| column(Node::External(edge.package))));
                }
            }
            for node in reached.into_iter().filter_map(|at| nodes.get(at).copied()) {
                let Some(forbidden) = forbidden(graph, to, node) else {
                    continue;
                };
                let identity = Identity::Forbid {
                    rule: rule.id.clone(),
                    member: held.member.clone(),
                    reached: forbidden,
                };
                breaches.insert(identity, Proved::Unbuilt { member, node });
            }
        }
        let read = Read {
            found: breaches,
            chained: Some(Chained {
                members: Rc::clone(&ask.members),
                ..chained.clone()
            }),
        };
        found.push((ask.rule, read));
    }
    found
}

/// Returns `view` split at `avoided`, as [`counted`] reads it: with no
/// edge out of a file of the set, into a file or an external package.
fn split<'a, R: Role>(view: &View<'a, R>, avoided: &Set<R>) -> View<'a, R> {
    let graph = view.graph();
    let mut out = Vec::new();
    for file in avoided.files(&graph) {
        out.extend(
            view.edges_from(file)
                .map(|edge| (file, Node::File(edge.to))),
        );
        let packages = view.externals_from(file);
        out.extend(packages.map(|edge| (file, Node::External(edge.package))));
    }
    if out.is_empty() {
        return view.clone();
    }
    view.clone().without(&Cut::of(out))
}

/// Returns what of the second set `to` the node `node` is, where it is one
/// of its files or its external packages.
fn forbidden<R: Role>(graph: &Graph<'_, R>, to: &Set<R>, node: Node<R>) -> Option<Forbidden> {
    match node {
        Node::File(file) if to.holds_file(graph, file) => {
            Some(Forbidden::File(graph.path(file)?.to_owned()))
        }
        Node::External(package) if to.externals().any(|held| held == package) => {
            Some(Forbidden::Package(graph.external_name(package)?.to_owned()))
        }
        Node::File(_) | Node::External(_) => None,
    }
}

/// Marks `at` of `listed`.
fn set(listed: &mut [bool], at: usize) {
    if let Some(slot) = listed.get_mut(at) {
        *slot = true;
    }
}

/// Puts `one` at `at` of `found`.
fn put<'a, R: Role>(
    found: &mut [Result<Read<'a, R>, Unbound>],
    at: usize,
    one: Result<Read<'a, R>, Unbound>,
) {
    if let Some(slot) = found.get_mut(at) {
        *slot = one;
    }
}
