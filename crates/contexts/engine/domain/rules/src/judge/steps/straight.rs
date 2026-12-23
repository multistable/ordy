// SPDX-License-Identifier: MIT OR Apache-2.0
//! The straight hops of a forbid's breach on the head: each edge from a file of its member into what it reaches that is alone a route of the breach, as the rule follows the head within its universe, through no grant and no import that its exceptions mask (7.17 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, HashMap};

use graph::{
    Certainty, Cut, Edge, External, ExternalId, FileId, Followed, Graph, Head, Hop,
    IMPORT_STATEMENT, Loads, MissingAt, Node, Point, View, Witness,
};

use super::super::Reading;
use super::super::asked::Asked;
use super::super::naming::Granted;
use super::super::plan::{Ask, ask};
use crate::breach::{Forbidden, Identity, Member, Proof};
use crate::rule::{Forbids, Form, Grain, Rule};

/// The hops from the files of one member, each the one that its file shows
/// into one node: into each file, each external package and each missing
/// name, each node's in the order of their files' paths.
#[derive(Default)]
struct Leaving<'bytes> {
    /// Into each file.
    files: HashMap<FileId<Head>, Vec<Hop<Head>>>,
    /// Into each external package.
    packages: HashMap<ExternalId<Head>, Vec<Hop<Head>>>,
    /// Into each missing name.
    missing: HashMap<&'bytes str, Vec<Hop<Head>>>,
}

/// What a rule's member is read under: the rule's id, the member and the
/// certainty of its breaches.
type Key = (String, Member, Certainty);

/// What one rule asks on one reading, with the place of each of its
/// members among them.
type Asking = (Ask<Head>, HashMap<Member, usize>);

/// What the straight hops of one comparison read of the head: its sets,
/// each asked once, the cut of each rule that has one there, what each
/// rule asks on each reading, and the hops of the last member read.
pub(crate) struct Straight<'bytes> {
    /// The head's sets asked.
    asked: Asked<'bytes, Head>,
    /// The cut of each rule that has one on the head, by its id: the
    /// imports that its exceptions mask there (16.4 of
    /// `docs/spec/rules.md`).
    cuts: BTreeMap<String, Cut<Head>>,
    /// What each rule asks on each reading, by its id, asked once.
    asks: HashMap<(String, Reading), Asking>,
    /// The hops of the last member read, with what it was read under: a
    /// rule's breaches read member by member read each member's edges once.
    last: Option<(Key, Leaving<'bytes>)>,
}

impl<'bytes> Straight<'bytes> {
    /// Returns what the straight hops read of `head`, nothing asked yet.
    pub(crate) fn new(head: &Graph<'bytes, Head>) -> Self {
        Self {
            asked: Asked::new(head),
            cuts: BTreeMap::new(),
            asks: HashMap::new(),
            last: None,
        }
    }

    /// Returns the same, each rule of `cuts`, by its id, read on the head
    /// without the edges of its cut there.
    #[must_use]
    pub(crate) fn without(self, cuts: Vec<(String, Cut<Head>)>) -> Self {
        Self {
            cuts: cuts.into_iter().collect(),
            ..self
        }
    }

    /// Returns the straight hops of the breach of `rule` of `identity` and
    /// `certainty` on the head, in the order of their files' paths: of a
    /// forbid's breach whose member does not hold the file that it reaches,
    /// each file of the member, on the reading that found the breach, with
    /// an edge that the rule follows into that file or that package, or,
    /// with `direct = true`, an edge by an import statement up to its point
    /// that names it and that no grant lets through, or a missing import
    /// that writes that missing name; each the hop that its file shows
    /// (3.11 of `docs/spec/graph.md`), and none that the rule's cut holds
    /// (7.17, 16.2). A forbid with `direct = true` at the grain of files
    /// has none that its base does not hold where the base owes its breach,
    /// since the base owes it by that hop, so none is read of it.
    pub(crate) fn of(
        &mut self,
        rule: &Rule,
        (identity, certainty): (&Identity, Certainty),
    ) -> Vec<Hop<Head>> {
        let (
            Form::Forbid {
                subject, forbids, ..
            },
            Identity::Forbid {
                member, reached, ..
            },
        ) = (&rule.form, identity)
        else {
            return Vec::new();
        };
        if *forbids == Forbids::Naming && subject.grain == Grain::Files {
            return Vec::new();
        }
        let key = (rule.id.clone(), member.clone(), certainty);
        if self.last.as_ref().is_none_or(|(last, _)| *last != key) {
            let leaving = self.leaving(rule, member, certainty);
            self.last = leaving.map(|leaving| (key, leaving));
        }
        let Some((_, leaving)) = &self.last else {
            return Vec::new();
        };
        let graph = self.asked.graph();
        let hops = match reached {
            Forbidden::File(path) => graph.file(path).and_then(|file| leaving.files.get(&file)),
            Forbidden::Package(name) => graph
                .external(name)
                .and_then(|package| leaving.packages.get(&package)),
            Forbidden::Missing(name) => leaving.missing.get(name.as_str()),
        };
        hops.cloned().unwrap_or_default()
    }

    /// Returns the hops from the files of `member`, a member of `rule` on
    /// the reading whose positive places read the graph of `certainty`, but
    /// none into its own files (1.5); none where it is no member there.
    fn leaving(
        &mut self,
        rule: &Rule,
        member: &Member,
        certainty: Certainty,
    ) -> Option<Leaving<'bytes>> {
        let reading = match certainty {
            Certainty::Certain => Reading::Lenient,
            Certainty::Possible => Reading::Strict,
        };
        let key = (rule.id.clone(), reading);
        if !self.asks.contains_key(&key) {
            let asked = ask(&mut self.asked, rule, 0, reading).ok()?;
            let places = asked.members.iter().enumerate();
            let places = places.map(|(at, held)| (held.member.clone(), at)).collect();
            self.asks.insert(key.clone(), (asked, places));
        }
        let (asked, places) = self.asks.get(&key)?;
        let held = asked.members.get(*places.get(member)?)?;
        let Form::Forbid { forbids, .. } = rule.form else {
            return None;
        };
        let followed = match forbids {
            Forbids::Naming => Followed::naming(rule.followed.point(), &[IMPORT_STATEMENT]),
            Forbids::Reaching => rule.followed.clone(),
        };
        let view = self.asked.view(asked.universe, certainty, &followed);
        let cut = self.cuts.get(&rule.id);
        let view = match cut {
            Some(cut) => view.without(cut),
            None => view,
        };
        let granted = Granted::of(&self.asked, asked);
        let mut leaving = Leaving::default();
        let mut files = held.files.clone();
        files.sort_unstable();
        for file in files {
            let into = into_files(&view, (file, &held.files), forbids, &granted);
            for (to, edge) in into {
                leaving.files.entry(to).or_default().push(Hop::File(edge));
            }
            let mut out: BTreeMap<ExternalId<Head>, External<Head>> = BTreeMap::new();
            for edge in view.externals_from(file) {
                let first = out.entry(edge.package).or_insert(edge);
                if edge.loads < first.loads {
                    *first = edge;
                }
            }
            for (package, edge) in out {
                let hops = leaving.packages.entry(package).or_default();
                hops.push(Hop::External(edge));
            }
            if forbids == Forbids::Naming {
                let point = rule.followed.point();
                let written = writing(self.asked.graph(), (file, cut), (point, certainty));
                for (name, import) in written {
                    let hops = leaving.missing.entry(name).or_default();
                    hops.push(Hop::Missing(import));
                }
            }
        }
        Some(leaving)
    }

    /// Returns the proof that a check gives of a breach of `rule` that 7.17
    /// makes new, whose cause is `hop`: the chain of that hop alone, or of a
    /// forbid with `direct = true`, the hop (4.2 of `docs/spec/record.md`).
    pub(crate) fn proof(rule: &Rule, hop: Hop<Head>) -> Proof<Head> {
        match rule.form {
            Form::Forbid {
                forbids: Forbids::Naming,
                ..
            } => Proof::Hop(hop),
            Form::Forbid {
                forbids: Forbids::Reaching,
                ..
            }
            | Form::Acyclic { .. } => Proof::Chain(Witness {
                start: Node::File(hop.from()),
                hops: vec![hop],
            }),
        }
    }
}

/// Returns the edges of `view` from `file` into each file that the
/// member, whose files are `own`, does not hold, each the one that the hop
/// shows; of a forbid with `direct = true`, none that `granted` lets
/// through.
fn into_files(
    view: &View<'_, Head>,
    (file, own): (FileId<Head>, &[FileId<Head>]),
    forbids: Forbids,
    granted: &Granted<'_, '_, Head>,
) -> BTreeMap<FileId<Head>, Edge<Head>> {
    let graph = view.graph();
    let mut into: BTreeMap<FileId<Head>, Edge<Head>> = BTreeMap::new();
    for edge in view.edges_from(file) {
        let let_through = forbids == Forbids::Naming && granted.lets(&edge);
        if let_through || own.contains(&edge.to) {
            continue;
        }
        let first = into.entry(edge.to).or_insert(edge);
        if shown(&graph, forbids, &edge) < shown(&graph, forbids, first) {
            *first = edge;
        }
    }
    into
}

/// Returns the missing imports by which `file` writes each missing name at
/// a hop word that `point` includes, on the graph of `certainty`, each the
/// first by its certainty and then its hop word (1.37), and none that
/// `cut` holds.
fn writing<'bytes>(
    graph: &Graph<'bytes, Head>,
    (file, cut): (FileId<Head>, Option<&Cut<Head>>),
    (point, certainty): (Point, Certainty),
) -> BTreeMap<&'bytes str, MissingAt<Head>> {
    let mut written: BTreeMap<&'bytes str, MissingAt<Head>> = BTreeMap::new();
    for import in graph.writing_from(file) {
        let Some(name) = graph.written(import) else {
            continue;
        };
        let masked = cut.is_some_and(|cut| cut.cuts_missing(file, name));
        if masked || import.certainty > certainty || !point.includes(import.loads) {
            continue;
        }
        let first = written.entry(name).or_insert(import);
        let order = |at: &MissingAt<Head>| (at.certainty, at.loads);
        if order(&import) < order(first) {
            *first = import;
        }
    }
    written
}

/// Returns what orders the edges from one file to one file, the first the
/// one that the hop shows: of a forbid with `direct = true`, which follows
/// the edges of an import statement alone, by hop word, then a certain one
/// before a possible one, then by the mechanism, as its judgment orders
/// them; else by hop word, a certain one before a possible one, one that
/// keeps a line before one that keeps none, one by an import statement
/// before any other, then by the mechanism's label (3.11 of
/// `docs/spec/graph.md`).
fn shown(
    graph: &Graph<'_, Head>,
    forbids: Forbids,
    edge: &Edge<Head>,
) -> (Loads, Certainty, bool, bool, u32) {
    let label = edge.mechanism.index();
    match forbids {
        Forbids::Naming => (edge.loads, edge.certainty, false, false, label),
        Forbids::Reaching => {
            let lineless = graph.line(*edge).is_none();
            let other = Some(edge.mechanism) != graph.mechanism(IMPORT_STATEMENT);
            (edge.loads, edge.certainty, lineless, other, label)
        }
    }
}
