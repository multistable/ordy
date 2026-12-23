// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations wrong on purpose, each in one place that the laws once let pass.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{Certainty, Edge, External, File, Files, Graph, Point, chain, unit_graph};
use crate::laws::{Implementation, Model};
use crate::rules::{
    self, Breach, Declared, Form, Grain, Holds, Identity, Judgment, Member, OnUnits, Proof, Rule,
    Side, Sign, State, Subject, Verdict,
};
use crate::selector::{Binding, Node, Reading, Selector, Unbound, evaluate, set};

/// The place where each planted implementation is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Plant {
    /// `self` and `siblings(self)` are never flipped: rules 4.7 dropped.
    SelfUnflipped,
    /// The sign ignores `self`, and the unit graph is asked by that sign.
    SignIgnoresSelf,
    /// The sign alone ignores `self`.
    SignOnlyIgnoresSelf,
    /// The unit graph drops an edge between two files in no unit.
    HoleyUnitGraph,
    /// A certain breach of an acyclic rule, or of a forbid at the grain of
    /// units, carries the strict reading's proof.
    ViewBlindProofs,
    /// A certain breach of a bound carries the strict reading's count.
    BoundProofStrict,
    /// A head's breach is compared with the base's strict reading whatever
    /// its certainty.
    CertaintyBlindOwing,
    /// A broken rule's judgment lists its certain breaches alone.
    DropsPossibleWhenBroken,
    /// An acyclic breach names its later member first.
    SwapsAcyclicMembers,
    /// An acyclic breach names its later member first, on a graph of six
    /// files alone.
    SwapsAcyclicMembersOnSixFiles,
}

/// An implementation that answers as the model does but in the one place
/// that its plant makes wrong.
pub(super) struct Planted(pub(super) Plant);

/// A reading's findings: each breach by its identity, with its proof.
type Found = BTreeMap<Identity, Proof>;

/// Returns the members of `subject` on `reading`, each with its files.
fn members(
    subject: &Subject,
    graph: &Graph,
    reading: Reading<'_>,
) -> Result<Vec<(Member, Files)>, Unbound> {
    let set = evaluate(&subject.set, graph, reading, None)?;
    Ok(match subject.grain {
        Grain::Files => set
            .iter()
            .map(|file| (Member::File(file.clone()), Files::from([file.clone()])))
            .collect(),
        Grain::Units => graph
            .units()
            .iter()
            .map(|unit| {
                (
                    Member::Unit(unit.name.clone()),
                    unit.files
                        .iter()
                        .filter(|file| set.contains(*file))
                        .cloned()
                        .collect::<Files>(),
                )
            })
            .filter(|(_, files)| !files.is_empty())
            .collect(),
    })
}

/// Returns the chain of one hop by which the first file of `files` by its
/// path that writes the missing name `name` up to `point` writes it.
fn written_by(graph: &Graph, files: &Files, name: &str, point: Point) -> Option<Vec<File>> {
    let writes = |file: &&File| {
        graph.writing_names().any(|import| {
            import.file == **file && import.name == name && point.includes(import.loads)
        })
    };
    let file = files.iter().find(writes)?;
    Some(vec![file.clone(), name.to_owned()])
}

/// Returns the files of every member of `members` but `member`.
fn siblings(members: &[(Member, Files)], member: &Member) -> Files {
    members
        .iter()
        .filter(|(other, _)| other != member)
        .flat_map(|(_, files)| files.iter().cloned())
        .collect()
}

/// The model's reading of `rule`, but with `self` and `siblings(self)`
/// named on the reading at every place.
fn read_unflipped(rule: &Rule, graph: &Graph, reading: Reading<'_>) -> Result<Found, Unbound> {
    let reading = reading.following(&rule.followed);
    let mut found = Found::new();
    match &rule.form {
        Form::Acyclic { .. } => return rules::read(rule, graph, reading),
        Form::Forbid { subject, to, .. } => {
            let given = members(subject, graph, reading)?;
            for (member, files) in &given {
                let others = siblings(&given, member);
                let binding = Binding {
                    member: files,
                    siblings: &others,
                    member_flipped: files,
                    siblings_flipped: &others,
                };
                let routes = graph.followed(reading.positive, &rule.followed);
                let follows = |edge: &External| rule.followed.follows_out(edge, reading.positive);
                for reached in set(to, graph, reading, Some(binding))?.nodes(graph) {
                    let route = match &reached {
                        Node::File(file) => chain(files, &Files::from([file.clone()]), &routes),
                        Node::External(package) => {
                            let entering: Files = graph
                                .externals()
                                .iter()
                                .filter(|edge| edge.package == *package && follows(edge))
                                .map(|edge| edge.file.clone())
                                .collect();
                            chain(files, &entering, &routes).map(|mut route| {
                                route.push(package.clone());
                                route
                            })
                        }
                        Node::Missing(name) => written_by(graph, files, name, rule.followed.up_to),
                    };
                    if let Some(route) = route {
                        found.insert(
                            Identity::Forbid {
                                rule: rule.id.clone(),
                                member: member.clone(),
                                reached,
                            },
                            Proof::Chain(route),
                        );
                    }
                }
            }
        }
        Form::Bound {
            subject,
            count,
            side,
            limit,
        } => {
            for (member, set) in counted_unflipped(subject.as_ref(), count, *side, graph, reading)?
            {
                let number = set.len();
                let proof = match side {
                    Side::Upper => (number > *limit).then(|| Proof::Over {
                        count: number,
                        counted: set.into_iter().collect(),
                    }),
                    Side::Lower => (number < *limit).then(|| Proof::Under {
                        count: number,
                        lacks: limit - number,
                    }),
                };
                if let Some(proof) = proof {
                    found.insert(
                        Identity::Bound {
                            rule: rule.id.clone(),
                            side: *side,
                            member,
                        },
                        proof,
                    );
                }
            }
        }
    }
    Ok(found)
}

/// Returns what a bound counts for each member, or once, `self` and
/// `siblings(self)` named on the reading at every place.
fn counted_unflipped(
    subject: Option<&Subject>,
    count: &Selector,
    side: Side,
    graph: &Graph,
    reading: Reading<'_>,
) -> Result<Vec<(Option<Member>, Files)>, Unbound> {
    let at = if side == Side::Upper {
        reading
    } else {
        reading.flipped()
    };
    let Some(subject) = subject else {
        return Ok(vec![(None, evaluate(count, graph, at, None)?)]);
    };
    let given = members(subject, graph, reading)?;
    let mut counted = Vec::new();
    for (member, files) in &given {
        let others = siblings(&given, member);
        let binding = Binding {
            member: files,
            siblings: &others,
            member_flipped: files,
            siblings_flipped: &others,
        };
        counted.push((
            Some(member.clone()),
            evaluate(count, graph, at, Some(binding))?,
        ));
    }
    Ok(counted)
}

/// Returns the strict and the lenient reading's findings of `rule` by `read`.
fn readings(
    read: fn(&Rule, &Graph, Reading<'_>) -> Result<Found, Unbound>,
    rule: &Rule,
    graph: &Graph,
) -> Result<(Found, Found), Unbound> {
    Ok((
        read(rule, graph, rules::strict())?,
        read(rule, graph, rules::lenient())?,
    ))
}

/// Returns the judgment in which a certain breach of a rule that `picks`
/// picks carries the strict reading's proof.
fn view_blind(rule: &Rule, graph: &Graph, picks: fn(&Rule) -> bool) -> Result<Judgment, Unbound> {
    let (strict, mut lenient) = readings(rules::read, rule, graph)?;
    if picks(rule) {
        for (identity, proof) in &mut lenient {
            if let Some(other) = strict.get(identity) {
                proof.clone_from(other);
            }
        }
    }
    Ok(rules::judgment(strict, &lenient))
}

/// Adds the signs at which `selector`, standing at `sign`, reads the graph,
/// `self` and `siblings(self)` reading none.
fn reads(selector: &Selector, sign: Sign, signs: &mut BTreeSet<Sign>) {
    match selector {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => {}
        Selector::Union(one, other) | Selector::Intersection(one, other) => {
            reads(one, sign, signs);
            reads(other, sign, signs);
        }
        Selector::Difference(one, other) => {
            reads(one, sign, signs);
            reads(other, sign.flipped(), signs);
        }
        Selector::Reach(set, _)
        | Selector::Dependents(set, _)
        | Selector::Imports(set, _)
        | Selector::Importers(set, _) => {
            signs.insert(sign);
            reads(set, sign, signs);
        }
        Selector::Units(set) | Selector::Files(set) => reads(set, sign, signs),
    }
}

/// The model's sign, but `self` and `siblings(self)` read no graph.
fn holds_ignoring_self(rule: &Rule) -> Holds {
    let mut signs = BTreeSet::new();
    match &rule.form {
        Form::Forbid { subject, to, .. } => {
            signs.insert(Sign::Positive);
            reads(&subject.set, Sign::Positive, &mut signs);
            reads(to, Sign::Positive, &mut signs);
        }
        Form::Acyclic { subject, .. } => {
            signs.insert(Sign::Positive);
            reads(&subject.set, Sign::Positive, &mut signs);
        }
        Form::Bound {
            subject,
            count,
            side,
            ..
        } => {
            if let Some(subject) = subject {
                reads(&subject.set, Sign::Positive, &mut signs);
            }
            reads(
                count,
                if *side == Side::Upper {
                    Sign::Positive
                } else {
                    Sign::Negative
                },
                &mut signs,
            );
        }
    }
    match (
        signs.contains(&Sign::Positive),
        signs.contains(&Sign::Negative),
    ) {
        (true, false) => Holds::OnSmaller,
        (false, true) => Holds::OnLarger,
        (false, false) => Holds::OnBoth,
        (true, true) => Holds::Unknown,
    }
}

/// The unit graph, but an edge between two files in no unit is dropped.
fn holey_unit_graph(graph: &Graph) -> Graph {
    let in_unit = |file: &String| graph.units().iter().any(|unit| unit.files.contains(file));
    let node = |file: &String| {
        graph
            .units()
            .iter()
            .find(|unit| unit.files.contains(file))
            .map_or_else(|| vec![file.clone()], |unit| unit.files.clone())
    };
    let mut edges = Vec::new();
    for unit in graph.units() {
        for from in &unit.files {
            for to in &unit.files {
                edges.push(Edge::new(from, to, Certainty::Certain));
            }
        }
    }
    for edge in graph
        .edges()
        .iter()
        .filter(|edge| in_unit(&edge.from) || in_unit(&edge.to))
    {
        for from in node(&edge.from) {
            for to in node(&edge.to) {
                edges.push(Edge::new(&from, &to, edge.certainty));
            }
        }
    }
    Graph::unchecked(graph.files().to_vec(), edges, graph.units().to_vec())
        .tested(graph.tests().to_vec())
}

/// Returns what `units`, a unit graph, shows of `rule` under the sign `holds`.
fn shown_on(rule: &Rule, units: &Graph, holds: Holds) -> Result<OnUnits, Unbound> {
    match holds {
        Holds::OnSmaller | Holds::OnBoth => {
            let found = rules::read(rule, units, rules::strict())?;
            Ok(if found.is_empty() {
                OnUnits::Kept
            } else {
                OnUnits::NotShown
            })
        }
        Holds::OnLarger | Holds::Unknown => Ok(OnUnits::FilesAlone),
    }
}

impl Implementation for Planted {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }

    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        match self.0 {
            Plant::SelfUnflipped => readings(read_unflipped, rule, graph)
                .map(|(strict, lenient)| rules::judgment(strict, &lenient)),
            Plant::ViewBlindProofs => view_blind(rule, graph, |rule| match &rule.form {
                Form::Acyclic { .. } => true,
                Form::Forbid { subject, .. } => subject.grain == Grain::Units,
                Form::Bound { .. } => false,
            }),
            Plant::BoundProofStrict => {
                view_blind(rule, graph, |rule| matches!(rule.form, Form::Bound { .. }))
            }
            Plant::DropsPossibleWhenBroken => {
                let mut judgment = Model.judge(graph, rule)?;
                if judgment.verdict == Verdict::Broken {
                    judgment
                        .breaches
                        .retain(|breach| breach.certainty == Certainty::Certain);
                }
                Ok(judgment)
            }
            Plant::SwapsAcyclicMembers => Ok(swapped(Model.judge(graph, rule)?)),
            Plant::SwapsAcyclicMembersOnSixFiles => {
                let judgment = Model.judge(graph, rule)?;
                Ok(if graph.files().len() == 6 {
                    swapped(judgment)
                } else {
                    judgment
                })
            }
            Plant::SignIgnoresSelf
            | Plant::SignOnlyIgnoresSelf
            | Plant::HoleyUnitGraph
            | Plant::CertaintyBlindOwing => Model.judge(graph, rule),
        }
    }

    fn holds(&self, rule: &Rule) -> Holds {
        match self.0 {
            Plant::SignIgnoresSelf | Plant::SignOnlyIgnoresSelf => holds_ignoring_self(rule),
            Plant::SelfUnflipped
            | Plant::HoleyUnitGraph
            | Plant::ViewBlindProofs
            | Plant::BoundProofStrict
            | Plant::CertaintyBlindOwing
            | Plant::DropsPossibleWhenBroken
            | Plant::SwapsAcyclicMembers
            | Plant::SwapsAcyclicMembersOnSixFiles => Model.holds(rule),
        }
    }

    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        match self.0 {
            Plant::HoleyUnitGraph => shown_on(rule, &holey_unit_graph(graph), Model.holds(rule)),
            Plant::SignIgnoresSelf => shown_on(rule, &unit_graph(graph), holds_ignoring_self(rule)),
            Plant::SelfUnflipped
            | Plant::SignOnlyIgnoresSelf
            | Plant::ViewBlindProofs
            | Plant::BoundProofStrict
            | Plant::CertaintyBlindOwing
            | Plant::DropsPossibleWhenBroken
            | Plant::SwapsAcyclicMembers
            | Plant::SwapsAcyclicMembersOnSixFiles => Model.on_units(graph, rule),
        }
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        let (strict, lenient) = readings(rules::read, rule, base)?;
        let packages = rules::paired(base, head);
        let model: BTreeMap<Identity, State> = Model
            .compare(rule, base, head)?
            .into_iter()
            .map(|(breach, state)| (breach.identity, state))
            .collect();
        Ok(self
            .judge(head, rule)?
            .breaches
            .into_iter()
            .map(|breach| {
                let state = model.get(&breach.identity).copied().unwrap_or(State::New);
                let blind = self.0 == Plant::CertaintyBlindOwing
                    && rules::state(&breach, &strict, &lenient, &packages) == State::New
                    && rules::state(&breach, &strict, &strict, &packages) == State::Owed;
                (breach, if blind { State::Owed } else { state })
            })
            .collect())
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}

/// Returns `judgment` with each acyclic breach naming its later member first.
fn swapped(mut judgment: Judgment) -> Judgment {
    for breach in &mut judgment.breaches {
        if let Identity::Acyclic { first, second, .. } = &mut breach.identity {
            std::mem::swap(first, second);
        }
    }
    judgment
}
