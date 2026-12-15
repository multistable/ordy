// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule set judged as a check counts it: each breach by its identity and its certainty, those of a forbid on reaching read from one closure of each view, split at the set to avoid, whose columns are the nodes of the second sets that its forbids ask, so that the forbids that a template gives each of many units share it; and a breach's chain found only where it is asked for (1.5, 1.32 and 7.14 of `docs/spec/rules.md`, 4.6 of `docs/spec/check.md`).

use std::collections::BTreeMap;
use std::rc::Rc;

use graph::{Certainty, Cut, Followed, Graph, Node, Role, Set, Unbound, View};

use super::Reading;
use super::alone;
use super::asked::{Asked, Held};
use super::columns::{Shared, counted, distinct, nodes, sifted, union};
use super::plan::{self, Ask};
use super::whole::{UNIT_GRAPH_PAYS, one_graph};
use crate::breach::{Identity, Proof};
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

impl<R: Role> Counted<R> {
    /// Returns its proof, where it was built as its rule was judged.
    pub(crate) const fn built(&self) -> Option<&Proof<R>> {
        match &self.proved {
            Proved::Built(proof) => Some(proof),
            Proved::Unbuilt { .. } => None,
        }
    }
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

/// The breaches to prove of each member on each reading, by the reading's
/// place, the strict first, and the member's: each by its place among those
/// asked, with the node that it reaches.
type Wanted<R> = BTreeMap<(usize, usize), Vec<(usize, Node<R>)>>;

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
    /// Returns the proof of `breach`, a breach of this rule: as the rule was
    /// judged, or as [`Tally::chains`] finds it.
    pub(crate) fn proof(&self, breach: &Counted<R>) -> Option<Proof<R>> {
        match breach.built() {
            Some(proof) => Some(proof.clone()),
            None => self.chains(&[breach]).pop().flatten(),
        }
    }

    /// Returns the chain of each of `breaches`, breaches of this rule, in
    /// their order, of each that was counted with none: from its member's
    /// files to what it reaches, found now on the view of the reading that
    /// found it, as the judgment of [`judge_all`](super::judge_all) proves
    /// it (3.1, 3.2); none of a breach proved as the rule was judged. The
    /// chains of one member on one reading are read from one search from
    /// its files, each the chain of a search for its end alone, so that
    /// proving many breaches costs a search for each member and not one
    /// for each breach.
    pub(crate) fn chains(&self, breaches: &[&Counted<R>]) -> Vec<Option<Proof<R>>> {
        let mut proofs: Vec<Option<Proof<R>>> = breaches.iter().map(|_| None).collect();
        let mut wanted: Wanted<R> = BTreeMap::new();
        for (place, breach) in breaches.iter().enumerate() {
            match &breach.proved {
                Proved::Built(_) => {}
                Proved::Unbuilt { member, node } => {
                    let reading = match breach.certainty {
                        Certainty::Certain => 1,
                        Certainty::Possible => 0,
                    };
                    let ends = wanted.entry((reading, *member)).or_default();
                    ends.push((place, *node));
                }
            }
        }
        for ((reading, member), ends) in wanted {
            let chained = self.chained.get(reading).and_then(Option::as_ref);
            let Some((chained, held)) =
                chained.and_then(|chained| Some((chained, chained.members.get(member)?)))
            else {
                continue;
            };
            let from = Set::of_files(held.files.iter().copied(), []);
            let to = Set::of_files(
                ends.iter().filter_map(|(_, node)| match node {
                    Node::File(file) => Some(*file),
                    Node::External(_) => None,
                }),
                ends.iter().filter_map(|(_, node)| match node {
                    Node::External(package) => Some(*package),
                    Node::File(_) => None,
                }),
            );
            let chains = chained.view.chains(&from, &to, &chained.avoided);
            for (place, node) in ends {
                let at = chains.binary_search_by_key(&node, graph::Witness::end);
                let chain = at.ok().and_then(|at| chains.get(at)).cloned();
                if let Some(slot) = proofs.get_mut(place) {
                    *slot = chain.map(Proof::Chain);
                }
            }
        }
        proofs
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
/// unit, a set to avoid split only where one closure of the view without it
/// shows a forbid that avoids it reaching its second set; its breaches'
/// chains are found only where [`Tally::chains`] asks for them. Every other
/// rule is judged as `judge_all` judges it, and so is a group of forbids
/// whose closure would cost more than walking the view for each of them,
/// or take more than `UNIT_GRAPH_PAYS` words, each breach with its proof.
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
    let lenient: Vec<Option<Result<Read<'a, R>, Unbound>>> = if one_graph(graph) {
        rules.iter().map(|_| None).collect()
    } else {
        let read = read(&mut asked, rules, Reading::Lenient, &broken);
        read.into_iter().map(Some).collect()
    };
    // Each rule's two readings are joined by its place, so that a rule
    // judged on no graph leaves every other rule's readings its own.
    strict
        .into_iter()
        .zip(lenient)
        .map(|(strict, lenient)| {
            let strict = strict?;
            let lenient = match lenient {
                Some(lenient) => lenient?,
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
    let pays = match reading {
        Reading::Strict => UNIT_GRAPH_PAYS,
        Reading::Lenient => usize::MAX,
    };
    for (shared, asks) in sifted(asked, groups, (reading, pays)) {
        grouped_found(
            asked,
            (rules, reading, pays),
            (shared, asks),
            (&mut found, &mut listed),
        );
    }
    let judged = plan::found(asked, rules, reading, (&listed, &[]), pays);
    for (at, one) in judged.into_iter().enumerate() {
        if listed.get(at).copied().unwrap_or(false) {
            put(&mut found, at, one.map(built));
        }
    }
    found
}

/// Puts in `found` what `reading` finds of each forbid of `asks`, which
/// share `shared`, a view and a set to avoid: from one closure of the view
/// split at the set, with a column for each node of their second sets,
/// where [`Costed`] says that it costs no more; and otherwise as a rule set
/// judged alone finds them, each that avoids a set judged alone, and each
/// other marked in `listed` to be judged so with the rest. Where their
/// second sets hold no node, none of them has a breach.
fn grouped_found<'a, R: Role>(
    asked: &mut Asked<'a, R>,
    (rules, reading, pays): (&[Rule], Reading, usize),
    ((universe, point, labels, avoided), asks): (Shared, Vec<Ask<R>>),
    (found, listed): (&mut [Result<Read<'a, R>, Unbound>], &mut [bool]),
) {
    let union = union(asked, &asks);
    let columns = union.file_count(asked.graph()) + union.externals().count();
    if columns == 0 {
        return;
    }
    let costed = Costed {
        files: asked.graph().files().len(),
        each: columns.div_ceil(64),
        distinct: distinct(&asks).div_ceil(64),
        forbids: asks.len(),
    };
    if !costed.pays(avoided) {
        match avoided {
            Some(_) => {
                for ask in asks {
                    let at = ask.rule;
                    let one = alone::found(asked, rules, reading, ask, (&Cut::of([]), pays));
                    put(found, at, one.map(built));
                }
            }
            None => {
                for ask in &asks {
                    set(listed, ask.rule);
                }
            }
        }
        return;
    }
    let named: Vec<&str> = labels.iter().map(String::as_str).collect();
    let view = asked.view(
        universe,
        reading.positive(),
        &Followed::naming(point, &named),
    );
    let avoided = avoided
        .and_then(|at| asked.get(at).cloned())
        .unwrap_or_else(|| Set::of_files([], []));
    let nodes = nodes(asked.graph(), &union);
    for (at, (breaches, members)) in counted(asked, rules, (&view, &avoided), (asks, &nodes)) {
        let found_by = breaches.into_iter();
        let read = Read {
            found: found_by
                .map(|(identity, (member, node))| (identity, Proved::Unbuilt { member, node }))
                .collect(),
            chained: Some(Chained {
                view: view.clone(),
                members,
                avoided: avoided.clone(),
            }),
        };
        put(found, at, Ok(read));
    }
}

/// What the ways of judging a group of forbids of one view and one set to
/// avoid cost, each in words of 64 bits for each file of the view, its
/// time and the memory that it holds counted together (7.16 of
/// `docs/spec/rules.md`): one closure with a column for each node of their
/// second sets takes a pass for its components and one for each word of
/// its columns, and holds those words, `1 + 2 * each`; walking back from
/// the second set of each forbid that avoids a set takes a pass for each
/// and holds one, `forbids + 1`; and one closure with a column for each
/// distinct second set of forbids that avoid none, as a rule set judged
/// alone takes it, `1 + 2 * distinct`. No closure holds more than
/// `UNIT_GRAPH_PAYS` words.
pub(super) struct Costed {
    /// How many files the view's graph holds.
    pub(super) files: usize,
    /// The words of a column for each node of the second sets.
    pub(super) each: usize,
    /// The words of a column for each distinct second set.
    pub(super) distinct: usize,
    /// How many forbids the group holds.
    pub(super) forbids: usize,
}

impl Costed {
    /// Returns whether the closure with a column for each node costs no
    /// more than the other way, for a group whose forbids avoid the set
    /// numbered `avoided`, or none, and holds no more than
    /// `UNIT_GRAPH_PAYS` words: so never for one forbid that avoids a set,
    /// whose one walk costs two where the closure costs three at least.
    pub(super) fn pays(&self, avoided: Option<usize>) -> bool {
        let closure = 1 + 2 * self.each;
        let other = match avoided {
            Some(_) => self.forbids + 1,
            None => 1 + 2 * self.distinct,
        };
        closure <= other && self.each.saturating_mul(self.files) <= UNIT_GRAPH_PAYS
    }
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
