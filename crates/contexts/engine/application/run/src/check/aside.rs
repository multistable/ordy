// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the exceptions and the accepts of a check set aside of its rules, read on its graphs: the imports that each exception masks on the head and on each graph of the base, counted by mark on the head, the ends of each accept, and what of them sets nothing aside (section 16 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use declarations::{Mark, Placed, Taken};
use graph::{
    Base, Certainty, Cut, FileId, Followed, Graph, Head, IMPORT_STATEMENT, Node, Role, Selector,
    Set, Signs,
};
use rules::{Accept, Aside, Changes, Forbids, Form, Grain, Rule, Universe};

/// The imports that exceptions mask on a graph, each by its two ends.
type Pairs<R> = BTreeSet<(FileId<R>, Node<R>)>;

use super::answer::{Accepting, Masked, Misdeclared, Unset, Wrong};
use super::judging::Moves;

/// What the exceptions and the accepts of a check set aside, by the place of
/// each rule among those judged: what each sets aside of it, the pairs that
/// its exceptions mask on the head by mark, and where each of its accepts
/// stands with its words; and the findings of what sets nothing aside.
pub(crate) struct SetAside {
    /// What is set aside of each rule.
    pub(crate) asides: Vec<Aside>,
    /// The pairs that each rule's exceptions mask on the head, where it has
    /// one.
    pub(crate) masked: Vec<Option<Masked>>,
    /// Each accept of each rule, in the order of its accepts.
    pub(crate) accepts: Vec<Vec<Accepting>>,
    /// The findings of what sets nothing aside.
    pub(crate) found: Vec<Misdeclared>,
}

/// Returns the edges that `rule` follows on `graph`, at either certainty:
/// of a forbid with `direct = true`, those by an import statement up to its
/// point; of every other rule, what it follows; between files of its
/// universe (1.10, 1.13 of `docs/spec/rules.md`).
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

/// Returns the set that `selector`, which follows no edge, names on `graph`.
fn set<R: Role>(graph: &Graph<'_, R>, selector: &Selector) -> Option<Set<R>> {
    let every = Followed::up_to(graph::Point::Mentioned);
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Possible,
        followed: &every,
    };
    selector.set(graph, signs, None).ok()
}

/// Returns the imports that `placed`, an exception of `rule`, masks on
/// `graph`: each edge that the rule follows from a file of its first end to
/// a file or an external package of its second, with one end in the files
/// of the unit whose own file holds it, where one does (16.2, 16.4 of
/// `docs/spec/rules.md`).
fn masks<R: Role>(graph: &Graph<'_, R>, rule: &Rule, placed: &Placed) -> Pairs<R> {
    let (Some(from), Some(to)) = (set(graph, &placed.aside.from), set(graph, &placed.aside.to))
    else {
        return BTreeSet::new();
    };
    let unit: Option<BTreeSet<FileId<R>>> = placed.unit.as_ref().map(|name| {
        graph
            .unit(name)
            .map_or_else(BTreeSet::new, |unit| graph.unit_files(unit).collect())
    });
    let within = |file: FileId<R>| unit.as_ref().is_none_or(|unit| unit.contains(&file));
    let to_files: BTreeSet<FileId<R>> = to.files(graph).collect();
    let to_packages: BTreeSet<graph::ExternalId<R>> = to.externals().collect();
    let view = view(graph, rule);
    let mut masked = BTreeSet::new();
    for file in from.files(graph) {
        for edge in view.edges_from(file) {
            if to_files.contains(&edge.to) && (within(file) || within(edge.to)) {
                masked.insert((file, Node::File(edge.to)));
            }
        }
        for external in view.externals_from(file) {
            if to_packages.contains(&external.package) && within(file) {
                masked.insert((file, Node::External(external.package)));
            }
        }
    }
    masked
}

/// Returns the names of what `selector` names on the head `graph` as a
/// breach's end names it: each file by its path, and each unit all of whose
/// files it holds by its name, where `units` says that the rule's members
/// are units; and, where `seconds` says so, each external package by its
/// dotted name and each missing name.
fn named<R: Role>(
    graph: &Graph<'_, R>,
    selector: &Selector,
    (units, seconds): (bool, bool),
) -> BTreeSet<String> {
    let Some(set) = set(graph, selector) else {
        return BTreeSet::new();
    };
    let files: BTreeSet<FileId<R>> = set.files(graph).collect();
    let mut names: BTreeSet<String> = files
        .iter()
        .filter_map(|file| graph.path(*file).map(str::to_owned))
        .collect();
    if units {
        for unit in graph.units() {
            let mut held = graph.unit_files(unit).peekable();
            let whole = held.peek().is_some() && held.all(|file| files.contains(&file));
            if whole && let Some(name) = graph.unit_name(unit) {
                names.insert(name.to_owned());
            }
        }
    }
    if seconds {
        names.extend(
            set.externals()
                .filter_map(|package| graph.external_name(package).map(str::to_owned)),
        );
        names.extend(set.missing().map(str::to_owned));
    }
    names
}

/// Returns the ends of `placed`, an accept of `rule`, as a breach's
/// identity names them on the head `graph` (16.5 of `docs/spec/rules.md`).
fn accept<R: Role>(graph: &Graph<'_, R>, rule: &Rule, placed: &Placed) -> Accept {
    let units = rule.form.subject().grain == Grain::Units;
    let forbid = matches!(rule.form, Form::Forbid { .. });
    Accept {
        members: named(graph, &placed.aside.from, (units, false)),
        seconds: named(graph, &placed.aside.to, (units && !forbid, forbid)),
    }
}

/// Returns the folder of the file at `file`, from the top with `//`: the
/// code of a finding about what a file sets aside of no rule.
fn folder(file: &str) -> String {
    Selector::written_path(declarations::folder_of(file))
}

/// Returns what `placed`, the exceptions and the accepts of a check, set
/// aside of `judged`, the rules judged, each by its id, on `head` and on
/// each of `bases`; an exception or an accept of a rule that is not judged
/// sets nothing aside and is told nothing, and one that names no rule that
/// its file may set aside is told so, at its own line (16.1, 16.7 of
/// `docs/spec/rules.md`).
pub(crate) fn set_aside(
    head: &Graph<'_, Head>,
    bases: &[(Graph<'_, Base>, &Moves)],
    judged: &[Rule],
    placed: &[Placed],
) -> SetAside {
    let at: BTreeMap<&str, usize> = judged
        .iter()
        .enumerate()
        .map(|(at, rule)| (rule.id.as_str(), at))
        .collect();
    let mut gathered: Vec<Gathered> = judged.iter().map(|_| Gathered::default()).collect();
    let mut found = Vec::new();
    for each in placed {
        let Some(id) = &each.rule else {
            found.push(unset(each, None, Unset::NamesNoRule(each.named.clone())));
            continue;
        };
        let place = at.get(id.as_str()).copied();
        let ruled = place.and_then(|place| Some((judged.get(place)?, place)));
        let Some((rule, of)) =
            ruled.and_then(|(rule, place)| Some((rule, gathered.get_mut(place)?)))
        else {
            continue;
        };
        match &each.aside.taken {
            Taken::Exception(mark) => {
                if !of.mask(head, bases, (rule, each), *mark) {
                    found.push(unset(each, Some(id), Unset::MasksNothing));
                }
            }
            Taken::Accept { owner } => of.accept(head, (rule, each), owner),
        }
    }
    let mut set = SetAside {
        asides: Vec::new(),
        masked: Vec::new(),
        accepts: Vec::new(),
        found,
    };
    for of in gathered {
        set.masked.push(of.marks.map(|[design, debt]| Masked {
            design: design.len(),
            debt: debt.len(),
        }));
        set.asides.push(Aside {
            head: Cut::of(of.head),
            bases: of.bases.into_iter().map(Cut::of).collect(),
            accepts: of.accepts,
        });
        set.accepts.push(of.accepting);
    }
    set
}

/// What is set aside of one rule, gathered: the imports that its
/// exceptions mask on the head and on each graph of the base, those on the
/// head of each mark, and the ends and the words of each accept.
#[derive(Default)]
struct Gathered {
    /// The imports masked on the head.
    head: Pairs<Head>,
    /// The imports masked on each graph of the base.
    bases: Vec<Pairs<Base>>,
    /// The imports masked on the head by the exceptions of each mark,
    /// `design` and then `debt`, where an exception names the rule.
    marks: Option<[Pairs<Head>; 2]>,
    /// The ends of each accept.
    accepts: Vec<Accept>,
    /// Where each accept stands, why, and its owner.
    accepting: Vec<Accepting>,
}

impl Gathered {
    /// Adds what `placed`, an exception of `rule` marked `mark`, masks on
    /// `head` and on each of `bases`; returns whether it masks an import on
    /// the head.
    fn mask(
        &mut self,
        head: &Graph<'_, Head>,
        bases: &[(Graph<'_, Base>, &Moves)],
        (rule, placed): (&Rule, &Placed),
        mark: Mark,
    ) -> bool {
        let masked = masks(head, rule, placed);
        let marks = self
            .marks
            .get_or_insert_with(|| [BTreeSet::new(), BTreeSet::new()]);
        let [design, debt] = marks;
        match mark {
            Mark::Design => design.extend(masked.iter().copied()),
            Mark::Debt => debt.extend(masked.iter().copied()),
        }
        self.bases.resize(bases.len(), BTreeSet::new());
        for ((base, _), cut) in bases.iter().zip(&mut self.bases) {
            cut.extend(masks(base, rule, placed));
        }
        let any = !masked.is_empty();
        self.head.extend(masked);
        any
    }

    /// Adds `placed`, an accept of `rule` owed by `owner`, with its ends on
    /// `head`.
    fn accept(&mut self, head: &Graph<'_, Head>, (rule, placed): (&Rule, &Placed), owner: &str) {
        self.accepts.push(accept(head, rule, placed));
        self.accepting.push(Accepting {
            place: placed.aside.place.clone(),
            why: placed.aside.why.clone(),
            owner: owner.to_owned(),
        });
    }
}

/// Returns the finding of `placed`, an exception or an accept that sets
/// nothing aside of the rule `rule`, or of no rule, as `unset` says: at
/// its own line, of the rule where it names one that the check judges, and
/// else of its file's folder.
fn unset(placed: &Placed, rule: Option<&String>, unset: Unset) -> Misdeclared {
    let what = match placed.aside.taken {
        Taken::Exception(_) => Wrong::ExceptionMatchesNothing(unset),
        Taken::Accept { .. } => Wrong::AcceptMatchesNothing(unset),
    };
    Misdeclared {
        code: rule
            .cloned()
            .unwrap_or_else(|| folder(&placed.aside.place.file)),
        place: placed.aside.place.clone(),
        what,
        related: Vec::new(),
    }
}

/// Returns the finding of each accept of `set`, of a rule at one of
/// `places` among `rules`, that takes on no breach of the head, as
/// `changes` counts what each takes on (16.7 of `docs/spec/rules.md`).
pub(crate) fn taking_nothing(
    set: &SetAside,
    (rules, changes): (&[Rule], &Changes<'_>),
    places: &[usize],
) -> Vec<Misdeclared> {
    let mut found = Vec::new();
    for place in places {
        let id = rules.get(*place).map_or("", |rule| rule.id.as_str());
        let accepts = set.accepts.get(*place).map_or(&[][..], Vec::as_slice);
        let taken = changes.taken(*place);
        let unset = accepts.iter().zip(&taken).filter(|(_, taken)| **taken == 0);
        found.extend(unset.map(|(accept, _)| Misdeclared {
            code: id.to_owned(),
            place: accept.place.clone(),
            what: Wrong::AcceptMatchesNothing(Unset::TakesNothing),
            related: Vec::new(),
        }));
    }
    found
}

impl SetAside {
    /// Returns what the exceptions of the rule at `place` mask on the
    /// head, where it has one, and whether an accept names it.
    pub(crate) fn of(&self, place: usize) -> (Option<Masked>, bool) {
        let masked = self.masked.get(place).copied().flatten();
        let accepted = self
            .accepts
            .get(place)
            .is_some_and(|accepts| !accepts.is_empty());
        (masked, accepted)
    }
}
