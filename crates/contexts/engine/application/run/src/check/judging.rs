// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules judged on a head and on each graph of its base: each rule's verdict on the head and its counts, whether the check refuses the change, what of each declaration matches nothing, and the breaches that it names, each of the head's with its state and, where it is new, its cause (section 7 of `docs/spec/rules.md`: 7.11 and 7.12 for the files that a move pairs, 7.13 for several bases). No more than the named ones are built: every other is counted (4.1 of `docs/spec/check.md`).

use graph::{Alignment, Base, Certainty, Graph, Head, Hop as Hopped};
use rules::{
    Built, Changes, Declaration, Handle, Mode, Rule, Split, Standing, State, Verdict as Judged,
    declared, undecided,
};

use super::answer::{
    Finding, IgnoredPath, Judgement, MatchesNothing, Paid, Totals, Undecided, Verdict,
};
use super::message::message;
use crate::build::IgnoredAt;
use crate::question::{Sure, hop, word};

/// Why a rule that names the member in hand where none is given is judged
/// on no graph (1.33 of `docs/spec/rules.md`, 4.3 of
/// `docs/spec/selector.md`).
const UNBOUND: &str = "The rule holds `self` or `siblings(self)` where no member is in hand: in the set that gives its members, or in the set to avoid. Name that set by its paths, units and kinds, and keep the two for the second set.";

/// How many rules, new breaches, owed breaches and paid breaches a check
/// names at most, of each: it counts the rest.
pub(super) const NAMED: usize = 20;

/// What the rules of a check say of its head and its bases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ruled {
    /// Whether the check refuses the change: a rule refuses it as its mode
    /// says, or a declaration matches nothing (5.1 of
    /// `docs/spec/check.md`).
    pub(crate) refuses: bool,
    /// How many rules and breaches there are, named or not.
    pub(crate) totals: Totals,
    /// The judgements of the rules that are named, in the order of their
    /// ids.
    pub(crate) rules: Vec<Judgement>,
    /// The findings of the declarations, in the order of their places, the
    /// file and then the line, and of one rule its patterns before the rule
    /// itself.
    pub(crate) declarations: Vec<MatchesNothing>,
    /// The new breaches that are named, in the order of their codes and
    /// then their fingerprints.
    pub(crate) new: Vec<Finding>,
    /// The owed breaches that are named, the first ones in the same order.
    pub(crate) owed: Vec<Finding>,
    /// The base's breaches that the head pays and that are named, the
    /// first ones in the same order.
    pub(crate) paid: Vec<Paid>,
}

/// The moves that take files of a base to the head's, each from a path of
/// the base to a path of the head (7.11 of `docs/spec/rules.md`).
pub(crate) type Moves = Vec<(String, String)>;

/// One rule of a check: its place among those judged and what it counts,
/// or why it was judged on no graph.
struct Each<'r> {
    /// The rule.
    rule: &'r Declaration,
    /// What it counts, or why it counts nothing.
    stands: Result<(usize, Standing), String>,
}

impl Each<'_> {
    /// Returns whether the rule refuses the change, as its mode says: in
    /// `report`, never; in `hold`, where it was judged on no graph or has a
    /// new certain breach, and, where it holds possible breaches too, a new
    /// possible one (5.1 of `docs/spec/check.md`).
    const fn refuses(&self) -> bool {
        match (self.rule.mode, &self.stands) {
            (Mode::Report, _) => false,
            (Mode::Hold | Mode::HoldPossible, Err(_)) => true,
            (Mode::Hold, Ok((_, standing))) => standing.new.certain > 0,
            (Mode::HoldPossible, Ok((_, standing))) => standing.new.total() > 0,
        }
    }

    /// Returns the place of the rule's group among the rules that are
    /// named, the rules of the first groups first: those with a new
    /// breach, so that the rule of each new breach named is named too;
    /// those that were not judged; those with any other breach; the rest.
    const fn group(&self) -> u8 {
        match &self.stands {
            Ok((_, standing)) if standing.new.total() > 0 => 0,
            Err(_) => 1,
            Ok((_, standing)) if standing.owed.total() + standing.paid.total() > 0 => 2,
            Ok(_) => 3,
        }
    }

    /// Returns the rule's judgement on `head`, whose files that install
    /// names are `installers`.
    fn judgement(&self, head: &Graph<'_, Head>, installers: &[String]) -> Judgement {
        let id = self.rule.rule.id.clone();
        let (mode, place) = (self.rule.mode, self.rule.place.clone());
        match &self.stands {
            Ok((_, standing)) => Judgement {
                id,
                mode,
                place,
                verdict: Some(verdict(standing.verdict)),
                new: standing.new,
                owed: standing.owed,
                paid: standing.paid,
                undecided: undecided(head, &self.rule.rule).map(|counted| Undecided {
                    total: counted.total,
                    installed: counted.installed,
                    caught: counted.caught,
                    in_a_module: counted.in_a_module,
                    no_module_name: counted.no_module_name,
                    installers: installers.to_vec(),
                }),
                refused: None,
            },
            Err(why) => Judgement {
                id,
                mode,
                place,
                verdict: None,
                new: Split::default(),
                owed: Split::default(),
                paid: Split::default(),
                undecided: None,
                refused: Some(why.clone()),
            },
        }
    }
}

/// Returns how surely a breach of `certainty` holds.
const fn sure(certainty: Certainty) -> Sure {
    match certainty {
        Certainty::Certain => Sure::Certain,
        Certainty::Possible => Sure::Possible,
    }
}

/// Returns the verdict of a judgment.
const fn verdict(judged: Judged) -> Verdict {
    match judged {
        Judged::Kept => Verdict::Kept,
        Judged::PossiblyBroken => Verdict::PossiblyBroken,
        Judged::Broken => Verdict::Broken,
    }
}

/// Returns where the author acts on `built`, whose chain on `head` is
/// `chain`: at the import that it is named for; for a new breach named for
/// none, at the first hop of its cause that keeps a line, or else its
/// cause's first; and where it has no cause, at its chain's first (4.2 of
/// `docs/spec/record.md`).
fn span(head: &Graph<'_, Head>, built: &Built, chain: &[Hopped<Head>]) -> (String, Option<u32>) {
    let lined = |each: &&Hopped<Head>| hop(head, each).line.is_some();
    let first = built
        .import
        .as_ref()
        .or_else(|| built.cause.iter().find(lined))
        .or_else(|| built.cause.first())
        .or_else(|| chain.first());
    first.map_or_else(Default::default, |first| {
        let first = hop(head, first);
        (first.file, first.line)
    })
}

/// Returns the finding of `built`, a breach of `rule` on `head` in
/// `state`; none where its chain starts at no file.
fn found(
    head: &Graph<'_, Head>,
    rule: &Declaration,
    (built, state): (&Built, State),
) -> Option<Finding> {
    let finding = rules::finding(head, &built.breach)?;
    let cause = (state == State::New).then(|| {
        let hops = finding.chain.iter().enumerate();
        hops.filter(|(_, hop)| built.cause.contains(hop))
            .map(|(place, _)| place)
            .collect()
    });
    Some(Finding {
        code: rule.rule.id.clone(),
        mode: rule.mode,
        place: rule.place.clone(),
        sure: sure(built.breach.certainty),
        new: state == State::New,
        message: message(rule, &built.breach.identity, state),
        span: span(head, built, &finding.chain),
        chain: finding.chain.iter().map(|each| hop(head, each)).collect(),
        cause,
        why: rule.why.clone(),
        fix: rule.fix.clone(),
        fingerprint: finding.fingerprint.map(str::to_owned),
        ignored: None,
    })
}

/// Returns `finding` with the path at which the file of its missing part
/// would stand and the rule that ignores it, where it is a possible breach
/// of a missing name whose missing import `ignored` holds (2.68 of
/// `docs/spec/graph.md`), and, where its rule is a default rule, with the
/// fix that the program says of such a breach; as it is otherwise.
fn at_an_ignored_path(mut finding: Finding, ignored: &[IgnoredAt]) -> Finding {
    let [hop] = finding.chain.as_slice() else {
        return finding;
    };
    let Some(name) = hop.imports.strip_prefix("missing:") else {
        return finding;
    };
    if finding.sure != Sure::Possible {
        return finding;
    }
    let held = ignored
        .iter()
        .find(|each| each.file == hop.file && each.name == name && word(each.loads) == hop.when);
    if let Some(each) = held {
        if finding.place.is_none() {
            finding.fix = Some(rules::AT_AN_IGNORED_PATH.to_owned());
        }
        finding.ignored = Some(IgnoredPath {
            path: each.at.clone(),
            file: each.by.file.clone(),
            line: each.by.line.get(),
        });
    }
    finding
}

/// Returns the new breaches that a check names of `changes`, whose rules
/// stand at `places`, given in the order of their ids: the first lead of
/// each rule, then the second of each, and so on, until there are
/// [`NAMED`] (4.1 of `docs/spec/check.md`).
fn in_turn(changes: &Changes<'_>, places: &[usize]) -> Vec<Handle> {
    let of = |place: &usize| changes.leads(*place);
    let most = places.iter().map(|place| of(place).len()).max();
    (0..most.unwrap_or(0))
        .flat_map(|turn| places.iter().filter_map(move |place| of(place).get(turn)))
        .take(NAMED)
        .copied()
        .collect()
}

/// Returns the first [`NAMED`] items that `of` gives of the rule at each of
/// `places` in turn, given how many more may be named.
fn first<T>(places: &[usize], of: impl Fn(usize, usize) -> Vec<T>) -> Vec<T> {
    let mut named: Vec<T> = Vec::new();
    for place in places {
        let left = NAMED.saturating_sub(named.len());
        named.extend(of(*place, left));
    }
    named
}

/// Returns the findings of the declaration of `rule` on `head`: each of its
/// patterns that matches nothing, and then the rule, where it does (1.23 to
/// 1.26 of `docs/spec/rules.md`); none of a default rule, which holds no
/// pattern and is declared by no file (11.6 there).
fn nothing(head: &Graph<'_, Head>, rule: &Declaration) -> Vec<MatchesNothing> {
    let (Some(place), Ok(unmatched)) = (&rule.place, declared(&rule.rule, head)) else {
        return Vec::new();
    };
    unmatched
        .into_iter()
        .map(|what| MatchesNothing {
            code: rule.rule.id.clone(),
            place: place.clone(),
            what,
        })
        .collect()
}

/// Returns `found`, the findings of the declarations, in the order of
/// their places, the file and then the line; of one rule, as they come.
fn by_place(found: impl Iterator<Item = MatchesNothing>) -> Vec<MatchesNothing> {
    let mut found: Vec<MatchesNothing> = found.collect();
    found.sort_by(|one, other| one.place.cmp(&other.place));
    found
}

/// Returns what `rules` say of `head` compared with each of `bases`, one
/// at least, each with the moves that take its files to the head's (7.11
/// and 7.12 of `docs/spec/rules.md`): a rule that holds missing names where 1.38 of
/// `docs/spec/rules.md` refuses them is judged on no graph, and says
/// where; each other rule is judged on the head and on each base, as 7.13
/// there joins several bases, its breaches counted new, owed and paid; the
/// breaches that the check names are found, with the cause of each new
/// one; and, of a rule whose second set holds missing names, the missing
/// imports that it leaves undecided, with the first of `outside`, the
/// head's files that install names; each finding of a missing import whose
/// file would stand at an ignored path with the rule that ignores it, as
/// the second of `outside` says; and what of the declaration of each
/// rule judged matches nothing.
pub(crate) fn ruled(
    head: &Graph<'_, Head>,
    bases: &[(Graph<'_, Base>, &Moves)],
    rules: &[Declaration],
    (installers, ignored): (&[String], &[IgnoredAt]),
) -> Ruled {
    let (judged, misplaced): (Vec<&Declaration>, Vec<&Declaration>) = rules
        .iter()
        .partition(|rule| rule.rule.misplaced().is_none());
    let asked: Vec<Rule> = judged.iter().map(|rule| rule.rule.clone()).collect();
    let aligned: Vec<Alignment<'_, '_>> = bases
        .iter()
        .map(|(base, moves)| {
            let pairs = moves.iter().map(|(from, to)| (from.as_str(), to.as_str()));
            Alignment::of(*base, *head).moved(pairs)
        })
        .collect();
    let changes = Changes::of(head, &aligned, &asked);
    let stands = judged.iter().enumerate().map(|(place, rule)| Each {
        rule,
        stands: changes
            .standing(place)
            .map(|standing| (place, standing))
            .ok_or_else(|| UNBOUND.to_owned()),
    });
    let unjudged = misplaced.iter().map(|rule| Each {
        rule,
        stands: Err(rule
            .rule
            .misplaced()
            .map_or_default(|place| place.to_string())),
    });
    let mut each: Vec<Each<'_>> = stands.chain(unjudged).collect();
    each.sort_by(|one, other| one.rule.rule.id.cmp(&other.rule.rule.id));

    let mut totals = Totals {
        rules: each.len(),
        ..Totals::default()
    };
    let mut places: Vec<usize> = Vec::new();
    for (place, standing) in each.iter().filter_map(|each| each.stands.as_ref().ok()) {
        places.push(*place);
        totals.new = totals.new.saturating_add(standing.new.total());
        totals.owed = totals.owed.saturating_add(standing.owed.total());
        totals.paid = totals.paid.saturating_add(standing.paid.total());
    }
    let found = |handles: &[Handle]| -> Vec<Finding> {
        let built = changes.built(handles);
        let found = handles.iter().zip(&built).filter_map(|(handle, built)| {
            let of = |rule: &&&Declaration| rule.rule.id == built.breach.identity.rule();
            let finding = found(head, judged.iter().find(of)?, (built, handle.state))?;
            Some(at_an_ignored_path(finding, ignored))
        });
        let mut found: Vec<Finding> = found.collect();
        found.sort_by(|one, other| {
            (&one.code, &one.fingerprint).cmp(&(&other.code, &other.fingerprint))
        });
        found
    };
    let declarations = by_place(
        each.iter()
            .filter(|each| each.stands.is_ok())
            .flat_map(|each| nothing(head, each.rule)),
    );
    let paid = first(&places, |place, many| changes.paid(place, many));
    let mut named: Vec<&Each<'_>> = each.iter().collect();
    named.sort_by_key(|each| each.group());
    named.truncate(NAMED);
    named.sort_by(|one, other| one.rule.rule.id.cmp(&other.rule.rule.id));
    Ruled {
        refuses: each.iter().any(Each::refuses) || !declarations.is_empty(),
        totals,
        rules: named
            .into_iter()
            .map(|each| each.judgement(head, installers))
            .collect(),
        declarations,
        new: found(&in_turn(&changes, &places)),
        owed: found(&first(&places, |place, many| changes.owed(place, many))),
        paid: paid
            .iter()
            .map(|identity| Paid {
                code: identity.rule().to_owned(),
                fingerprint: identity.fingerprint().map(str::to_owned),
            })
            .collect(),
    }
}
