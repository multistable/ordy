// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the exceptions and the accepts of a check set aside of its rules, read on its graphs: the imports that each exception masks on the head and on each graph of the base, those that are breaches or steps of one counted by mark on the head, the ends of each accept, and what of them sets nothing aside (section 16 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use declarations::{Mark, Placed, Taken};
use graph::{
    Alignment, Base, Certainty, Cut, FileId, Followed, Graph, Head, IMPORT_STATEMENT, Node,
    Packages, Role, Selector, Set, Signs,
};
use rules::{Accept, Aside, Changes, Forbids, Form, Grain, Imports, Rule, Universe, steps};

use super::answer::{Accepting, Masked, Misdeclared, Unset, Wrong};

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
    /// The findings of what sets nothing aside, each with the place of the
    /// rule that it names, where it names one judged.
    pub(crate) found: Vec<(Option<usize>, Misdeclared)>,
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
/// a file or an external package of its second, and each missing import by
/// which a file of its first end writes a missing name of its second, with
/// one end in the files of the unit whose own file
/// holds it, where one does, an edge into a package or a missing import by
/// its file (16.2, 16.4 of `docs/spec/rules.md`).
fn masks<R: Role>(graph: &Graph<'_, R>, rule: &Rule, placed: &Placed) -> Imports<R> {
    let (Some(from), Some(to)) = (set(graph, &placed.aside.from), set(graph, &placed.aside.to))
    else {
        return Imports::default();
    };
    let unit: Option<BTreeSet<FileId<R>>> = placed.unit.as_ref().map(|name| {
        graph
            .unit(name)
            .map_or_else(BTreeSet::new, |unit| graph.unit_files(unit).collect())
    });
    let within = |file: FileId<R>| unit.as_ref().is_none_or(|unit| unit.contains(&file));
    let to_files: BTreeSet<FileId<R>> = to.files(graph).collect();
    let to_packages: BTreeSet<graph::ExternalId<R>> = to.externals().collect();
    let missing: BTreeSet<&str> = to.missing().collect();
    let view = view(graph, rule);
    let mut masked = Imports::default();
    for file in from.files(graph) {
        for edge in view.edges_from(file) {
            if to_files.contains(&edge.to) && (within(file) || within(edge.to)) {
                masked.edges.insert((file, Node::File(edge.to)));
            }
        }
        if !within(file) {
            continue;
        }
        for external in view.externals_from(file) {
            if to_packages.contains(&external.package) {
                masked
                    .edges
                    .insert((file, Node::External(external.package)));
            }
        }
        // A missing import past the rule's point is masked too: the rule
        // judges none (1.37), so a cut that holds one changes nothing that
        // it finds, and `steps`, which reads the point, matches none.
        for import in graph.writing_from(file) {
            if let Some(name) = graph.written(import).filter(|name| missing.contains(name)) {
                masked.missing.insert((file, name.to_owned()));
            }
        }
    }
    masked
}

/// Returns the surest certainty of the edges from `from` to the file
/// `to` that `view` follows, where it follows one.
fn surest<R: Role>(
    view: &graph::View<'_, R>,
    (from, to): (FileId<R>, FileId<R>),
) -> Option<Certainty> {
    let edges = view.edges_from(from).filter(|edge| edge.to == to);
    edges.map(|edge| edge.certainty).min()
}

/// Returns the surest certainty of the missing imports by which `from`
/// writes `name` on `graph`, where it writes one.
fn surest_written<R: Role>(
    graph: &Graph<'_, R>,
    (from, name): (FileId<R>, &str),
) -> Option<Certainty> {
    let written = graph.writing_from(from);
    let written = written.filter(|import| graph.written(*import) == Some(name));
    written.map(|import| import.certainty).min()
}

/// Returns the imports of the base, `aligned`'s, that `masked`, imports of
/// the head, pair with by `aligned` and `packages` (7.11 of
/// `docs/spec/rules.md`), and those of `masked` that the base holds so, on
/// the view of `rule`, each at its certainty on the head or a surer one: a
/// certain import of the head is held where the base holds it certain.
fn paired(
    (aligned, packages): (&Alignment<'_, '_>, &Packages),
    rule: &Rule,
    masked: &Imports<Head>,
) -> (Imports<Base>, Imports<Head>) {
    let base = aligned.base();
    let head = aligned.head();
    let (view, on_head) = (view(&base, rule), view(&head, rule));
    let (mut imports, mut kept) = (Imports::default(), Imports::default());
    for (from, to) in &masked.edges {
        let Some(at) = aligned.base_file(*from) else {
            continue;
        };
        let paired: Vec<Node<Base>> = match to {
            Node::File(file) => aligned
                .base_file(*file)
                .map(Node::File)
                .into_iter()
                .collect(),
            Node::External(package) => packages.bases(*package).map(Node::External).collect(),
        };
        let wanted = match to {
            Node::File(file) => surest(&on_head, (*from, *file)),
            Node::External(_) => Some(Certainty::Certain),
        };
        let on_base = paired.iter().any(|paired| match paired {
            Node::File(file) => {
                let there = surest(&view, (at, *file));
                there.is_some() && there <= wanted
            }
            Node::External(package) => view
                .externals_from(at)
                .any(|external| external.package == *package),
        });
        if on_base {
            kept.edges.insert((*from, *to));
        }
        imports
            .edges
            .extend(paired.into_iter().map(|paired| (at, paired)));
    }
    for (from, name) in &masked.missing {
        let Some(at) = aligned.base_file(*from) else {
            continue;
        };
        let there = surest_written(&base, (at, name));
        if there.is_some() && there <= surest_written(&head, (*from, name)) {
            kept.missing.insert((*from, name.clone()));
        }
        imports.missing.insert((at, name.clone()));
    }
    (imports, kept)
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
/// identity names them on the head `graph`, as a new accept (16.5 of
/// `docs/spec/rules.md`).
fn accept<R: Role>(graph: &Graph<'_, R>, rule: &Rule, placed: &Placed) -> Accept {
    let units = rule.form.subject().grain == Grain::Units;
    let forbid = matches!(rule.form, Form::Forbid { .. });
    Accept {
        members: named(graph, &placed.aside.from, (units, false)),
        seconds: named(graph, &placed.aside.to, (units && !forbid, forbid)),
        standing: false,
    }
}

/// The head, and each graph of the base that an alignment pairs with it,
/// with the packages that each pairs, where they are found.
type Graphs<'h, 'a, 'g> = (
    &'h Graph<'g, Head>,
    (&'a [Alignment<'g, 'g>], &'a mut [Option<Packages>]),
);

/// Returns the folder of the file at `file`, from the top with `//`: the
/// code of a finding about what a file sets aside of no rule.
fn folder(file: &str) -> String {
    Selector::written_path(declarations::folder_of(file))
}

/// Returns what `placed`, the exceptions and the accepts of a check, set
/// aside of `judged`, the rules judged, each by its id, on `head` and on
/// each graph of the base that `aligned` pairs with it, where `standing`
/// says of each whether the base declares it too; an exception or an
/// accept of a rule that is not judged sets nothing aside and is told
/// nothing, and one that names no rule that its file may set aside is told
/// so, at its own line (16.1, 16.7 of `docs/spec/rules.md`).
pub(crate) fn set_aside(
    head: &Graph<'_, Head>,
    aligned: &[Alignment<'_, '_>],
    judged: &[Rule],
    (placed, standing): (&[Placed], &[bool]),
) -> SetAside {
    let at: BTreeMap<&str, usize> = judged
        .iter()
        .enumerate()
        .map(|(at, rule)| (rule.id.as_str(), at))
        .collect();
    let mut gathered: Vec<Gathered> = judged.iter().map(|_| Gathered::default()).collect();
    let mut found = Vec::new();
    let mut packages: Vec<Option<Packages>> = aligned.iter().map(|_| None).collect();
    for (at_placed, each) in placed.iter().enumerate() {
        let Some(id) = &each.rule else {
            found.push((
                None,
                unset(each, None, Unset::NamesNoRule(each.named.clone())),
            ));
            continue;
        };
        let place = at.get(id.as_str()).copied();
        let ruled = place.and_then(|place| Some((judged.get(place)?, place)));
        let Some((rule, of)) =
            ruled.and_then(|(rule, place)| Some((rule, gathered.get_mut(place)?)))
        else {
            continue;
        };
        let standing = standing.get(at_placed).copied().unwrap_or(false);
        match &each.aside.taken {
            Taken::Exception(mark) => {
                let bases = (aligned, &mut packages[..]);
                of.mask((head, bases), (rule, each), (*mark, standing));
            }
            Taken::Accept { owner } => of.accept(head, (rule, each), (owner, standing)),
        }
    }
    for (rule, of) in judged.iter().zip(&mut gathered) {
        for each in of.matched(head, rule) {
            let id = Some(&rule.id);
            let place = at.get(rule.id.as_str()).copied();
            found.push((place, unset(each, id, Unset::MasksNothing)));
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
        let (free_head, free_bases) = of.free;
        let free = of
            .debt
            .then(|| (cut(free_head), free_bases.into_iter().map(cut).collect()));
        set.asides.push(Aside {
            head: cut(of.head),
            bases: of.bases.into_iter().map(cut).collect(),
            accepts: of.accepts,
            free,
        });
        set.accepts.push(of.accepting);
    }
    set
}

/// Returns the cut of `imports`.
fn cut<R: Role>(imports: Imports<R>) -> Cut<R> {
    Cut::of(imports.edges).with_missing(imports.missing)
}

/// What is set aside of one rule, gathered: the imports that its
/// exceptions mask on the head and on each graph of the base, each
/// exception with its mark and what it masks on the head, those on the head
/// of each mark that are breaches or steps of one, and the ends and the
/// words of each accept.
#[derive(Default)]
struct Gathered<'p> {
    /// Each exception, with its mark and the imports that it masks on the
    /// head.
    exceptions: Vec<(&'p Placed, Mark, Imports<Head>)>,
    /// The imports masked on the head.
    head: Imports<Head>,
    /// The imports masked on each graph of the base.
    bases: Vec<Imports<Base>>,
    /// The imports that its exceptions but its standing `debt` ones mask
    /// on the head and on each graph of the base.
    free: (Imports<Head>, Vec<Imports<Base>>),
    /// Whether a standing `debt` exception masks an import of it on some
    /// graph.
    debt: bool,
    /// The imports masked on the head by the exceptions of each mark,
    /// `design` and then `debt`, that are breaches or steps of one, where
    /// an exception names the rule.
    marks: Option<[Imports<Head>; 2]>,
    /// The ends of each accept.
    accepts: Vec<Accept>,
    /// Where each accept stands, why, and its owner.
    accepting: Vec<Accepting>,
}

impl<'p> Gathered<'p> {
    /// Adds what `placed`, an exception of `rule` marked `mark`, masks on
    /// `head` and on each graph of the base that `aligned` pairs with it,
    /// with the packages that each pairs, found where they are not yet: on
    /// the base, what its ends name there and the imports that those it
    /// masks on the head pair with; on the head, of a `debt` exception that
    /// the base declares too, as `standing` says, only the imports that the
    /// base holds (16.2 of `docs/spec/rules.md`).
    fn mask(
        &mut self,
        (head, (aligned, packages)): Graphs<'_, '_, '_>,
        (rule, placed): (&Rule, &'p Placed),
        (mark, standing): (Mark, bool),
    ) {
        let mut masked = masks(head, rule, placed);
        let mut kept = Imports::default();
        let mut on_bases: Vec<Imports<Base>> = Vec::new();
        for (aligned, packages) in aligned.iter().zip(packages) {
            let packages = packages.get_or_insert_with(|| aligned.packages());
            let (paired, on_base) = paired((aligned, packages), rule, &masked);
            kept.extend(on_base);
            let mut cut = masks(&aligned.base(), rule, placed);
            cut.extend(paired);
            on_bases.push(cut);
        }
        let standing_debt = standing && mark == Mark::Debt;
        if standing_debt {
            masked = kept;
        }
        let empty = || Imports::default();
        self.bases.resize_with(on_bases.len(), empty);
        self.free.1.resize_with(on_bases.len(), empty);
        let masks_any = !masked.is_empty() || on_bases.iter().any(|cut| !cut.is_empty());
        self.debt |= standing_debt && masks_any;
        for ((cut, free), on_base) in self.bases.iter_mut().zip(&mut self.free.1).zip(on_bases) {
            if !standing_debt {
                free.extend(on_base.clone());
            }
            cut.extend(on_base);
        }
        if !standing_debt {
            self.free.0.extend(masked.clone());
        }
        self.head.extend(masked.clone());
        self.exceptions.push((placed, mark, masked));
    }

    /// Counts by mark the imports that the exceptions of `rule` mask on
    /// `head` that are breaches of the rule or steps of one, all asked at
    /// once, and returns each exception that masks none: one that matches
    /// nothing (16.7 of `docs/spec/rules.md`).
    fn matched(&mut self, head: &Graph<'_, Head>, rule: &Rule) -> Vec<&'p Placed> {
        if self.exceptions.is_empty() {
            return Vec::new();
        }
        let stepped = steps(head, rule, &self.head);
        let [design, debt] = self
            .marks
            .get_or_insert_with(|| [Imports::default(), Imports::default()]);
        let mut unmatched = Vec::new();
        for (placed, mark, masked) in &self.exceptions {
            let matched = Imports {
                edges: masked.edges.intersection(&stepped.edges).copied().collect(),
                missing: masked
                    .missing
                    .intersection(&stepped.missing)
                    .cloned()
                    .collect(),
            };
            if matched.is_empty() {
                unmatched.push(*placed);
            }
            match mark {
                Mark::Design => design.extend(matched),
                Mark::Debt => debt.extend(matched),
            }
        }
        unmatched
    }

    /// Adds `placed`, an accept of `rule` owed by `owner`, with its ends on
    /// `head`, which the base declares too where `standing` says so.
    fn accept(
        &mut self,
        head: &Graph<'_, Head>,
        (rule, placed): (&Rule, &Placed),
        (owner, standing): (&str, bool),
    ) {
        let mut accept = accept(head, rule, placed);
        accept.standing = standing;
        self.accepts.push(accept);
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
