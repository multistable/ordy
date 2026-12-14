// SPDX-License-Identifier: MIT OR Apache-2.0
//! The strategies: random graphs, selectors and rules of a few files, the edges that each follows, the universe of each rule, and the rules that a law compares with a given one.

use std::collections::BTreeSet;

use crate::graph::{
    Certainty, Edge, External, Followed, Graph, IMPORT_STATEMENT, Kind, Loads, Mechanism, Missing,
    Point, Unit,
};
use crate::rules::{Forbids, Form, Grain, Grant, Rule, Side, Subject, Universe};
use crate::selector::{Own, Selector};

use super::random::Random;

mod change;
mod derived;
mod documents;
mod judged;
mod matched;
mod missing;
mod moving;
mod outside;
mod sets;
mod spelled;
mod universes;

pub use change::change;
pub use derived::{between, changed, lacking, larger, learnt, renamed, rewired, shuffled, smaller};
pub use documents::{document, lined, misdeclared, reordered};
pub use judged::{judged, until};
pub use matched::{paths, units_document};
pub use moving::moved;
pub use outside::beside_outside;
pub use sets::{grown, set, tree, wide_rule};
pub use spelled::{broken, spelled};
pub use universes::{named, nested, universe};

/// Whether a selector may name a member in hand: `self` and `siblings(self)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    /// A member is in hand, and the selector may name it.
    Member,
    /// No member is in hand.
    Nothing,
}

/// The certainty of the edges that a strategy gives a graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    /// Every edge certain: the certain and the possible graph are one.
    AllCertain,
    /// About half the edges possible.
    Mixed,
}

/// The labels of the mechanisms that the strategies give edges and name in
/// the edges that a rule or a selector follows.
pub const MECHANISMS: [&str; 3] = [IMPORT_STATEMENT, "parent package", "folded string"];

/// The external packages that the files of [`graph`] may name, each by
/// its import root alone, since a dotted name needs a namespace package of
/// the codebase and the drawn files stand in none (2.26 of
/// `docs/spec/graph.md`): two, of which one's name begins with the other's
/// and is not under it, and one apart (1.14 of `docs/spec/selector.md`).
const PACKAGES: [&str; 3] = ["google", "googleapis", "httpx"];

/// The names that [`outside`] gives an external package by: those of
/// [`PACKAGES`], and one that no file names.
const OUTSIDE: [&str; 4] = ["google", "googleapis", "httpx", "absent"];

/// Returns a graph of two to six files, `m0.py` to `m5.py`, an edge between
/// two distinct files once in three, and each file in one of three units or
/// in none, each case as likely; each edge's certainty, hop word and mechanism
/// are drawn as [`edge`] draws them, its hop word and mechanism after the
/// units; then each file a test file once in four; and last, from each file
/// once in four, an edge into one of the external packages `google`,
/// `googleapis` and `httpx`, each as likely, with a hop word drawn as
/// [`edge`] draws one; then its missing imports, as `missing.rs` draws them.
#[must_use]
pub fn graph(random: &mut Random, mix: Mix) -> Graph {
    let files: Vec<String> = (0..2 + random.below(5))
        .map(|at| format!("m{at}.py"))
        .collect();
    let mut given = Vec::new();
    for from in &files {
        for to in &files {
            if from != to && random.one_in(3) {
                given.push(Edge::new(from, to, certainty(random, mix)));
            }
        }
    }
    let mut units: Vec<Unit> = (1..=3)
        .map(|at| Unit {
            name: format!("u{at}"),
            files: Vec::new(),
        })
        .collect();
    for file in &files {
        let at = random.below(4);
        if let Some(unit) = at.checked_sub(1).and_then(|at| units.get_mut(at)) {
            unit.files.push(file.clone());
        }
    }
    units.retain(|unit| !unit.files.is_empty());
    for edge in &mut given {
        (edge.loads, edge.mechanism) = facts(random);
    }
    let tests = files.iter().filter(|_| random.one_in(4)).cloned().collect();
    let mut externals = Vec::new();
    for file in &files {
        if random.one_in(4) {
            let package = random.pick(&PACKAGES).copied().unwrap_or_default();
            externals.push(External {
                file: file.clone(),
                package: package.to_owned(),
                loads: facts(random).0,
            });
        }
    }
    let graph = Graph::unchecked(files, given, units)
        .tested(tests)
        .leading_out(externals);
    missing::missing(graph)
}

/// Returns an edge from `from` to `to`: of a certainty that is always
/// certain for [`Mix::AllCertain`] and possible once in two for
/// [`Mix::Mixed`]; loading at import once in two, later once in four and for
/// types only once in four; and known by an import statement once in two,
/// and otherwise by either other label of [`MECHANISMS`], as likely.
#[must_use]
pub fn edge(random: &mut Random, from: &str, to: &str, mix: Mix) -> Edge {
    let certainty = certainty(random, mix);
    let (when, mechanism) = facts(random);
    Edge::known(from, to, certainty, when, &mechanism)
}

/// Returns a certainty, as [`edge`] draws one.
fn certainty(random: &mut Random, mix: Mix) -> Certainty {
    if mix == Mix::Mixed && random.one_in(2) {
        Certainty::Possible
    } else {
        Certainty::Certain
    }
}

/// Returns a hop word and a mechanism, as [`edge`] draws them.
fn facts(random: &mut Random) -> (Loads, String) {
    let when = match random.below(4) {
        0 => Loads::Later,
        1 => Loads::ForTypes,
        _ => Loads::AtImport,
    };
    let mechanism = match random.below(4) {
        0 => MECHANISMS[1],
        1 => MECHANISMS[2],
        _ => MECHANISMS[0],
    };
    (when, mechanism.to_owned())
}

/// Returns the edges that a rule follows: up to `mentioned` once in two,
/// and up to `loaded` and up to `at-import` once in four each; of every
/// mechanism three times in four, and otherwise of a set of [`MECHANISMS`]
/// drawn from seven as likely: each label alone, each pair of labels, and a
/// set of none, which names none and so follows every mechanism.
#[must_use]
pub fn followed(random: &mut Random) -> Followed {
    let up_to = match random.below(4) {
        0 => Point::AtImport,
        1 => Point::Loaded,
        _ => Point::Mentioned,
    };
    if random.one_in(4) {
        Followed {
            up_to,
            mechanisms: Some(mechanisms(random)),
        }
    } else {
        Followed::up_to(up_to)
    }
}

/// Returns one of seven sets of [`MECHANISMS`], as likely: each label
/// alone, each pair of labels, and the set of none.
fn mechanisms(random: &mut Random) -> BTreeSet<Mechanism> {
    let [first, second, third] = MECHANISMS;
    let named: &[&str] = match random.below(7) {
        0 => &[first],
        1 => &[second],
        2 => &[third],
        3 => &[first, second],
        4 => &[first, third],
        5 => &[second, third],
        _ => &[],
    };
    named.iter().map(|&label| label.to_owned()).collect()
}

/// Returns a selector of at most `depth` operators over atoms of `graph`: a
/// list of some of its paths, now and then with a path that it lacks; a
/// unit, now and then one that it lacks; a kind; and, where `in_hand`, `self` and
/// `siblings(self)`. A difference is twice as likely as each other operator
/// of union, intersection, reach, dependents, imports and importers; a
/// reach or a dependents is given what `own` draws, and an imports or an
/// importers what `named_up_to` draws.
#[must_use]
pub fn selector(random: &mut Random, graph: &Graph, depth: usize, in_hand: Hand) -> Selector {
    if depth == 0 || random.one_in(3) {
        return atom(random, graph, in_hand);
    }
    let choice = random.below(8);
    let mut part = || selector(random, graph, depth - 1, in_hand);
    match choice {
        0 => Selector::union(part(), part()),
        1 => Selector::intersection(part(), part()),
        2 | 3 => Selector::difference(part(), part()),
        4 => {
            let set = part();
            Selector::Reach(Box::new(set), own(random))
        }
        5 => {
            let set = part();
            Selector::Dependents(Box::new(set), own(random))
        }
        6 => {
            let set = part();
            Selector::Imports(Box::new(set), named_up_to(random))
        }
        _ => {
            let set = part();
            Selector::Importers(Box::new(set), named_up_to(random))
        }
    }
}

/// Returns the point that an imports or an importers is given of its own:
/// a point of [`followed`] once in four, and none otherwise.
fn named_up_to(random: &mut Random) -> Option<Point> {
    random.one_in(4).then(|| followed(random).up_to)
}

/// Returns what a reach or a dependents is given of its own, from eight as
/// likely: a point and a set of mechanisms of [`followed`], once; a point
/// alone, once; a set of mechanisms alone, once; and nothing otherwise.
fn own(random: &mut Random) -> Own {
    match random.below(8) {
        0 => Own::of(followed(random)),
        1 => Own {
            when: Some(followed(random).up_to),
            ..Own::default()
        },
        2 => Own {
            mechanisms: Some(mechanisms(random)),
            ..Own::default()
        },
        _ => Own::default(),
    }
}

/// Returns an atom of `graph`, as [`selector`] gives one.
fn atom(random: &mut Random, graph: &Graph, in_hand: Hand) -> Selector {
    match random.below(if in_hand == Hand::Member { 7 } else { 5 }) {
        0 | 1 => {
            let mut paths: Vec<String> = graph
                .files()
                .iter()
                .filter(|_| random.one_in(2))
                .cloned()
                .collect();
            if random.one_in(6) {
                paths.push("absent.py".to_owned());
            }
            Selector::Paths(paths)
        }
        2 | 3 => {
            let names: Vec<String> = graph.units().iter().map(|unit| unit.name.clone()).collect();
            let name = if random.one_in(5) {
                None
            } else {
                random.pick(&names).cloned()
            };
            Selector::Unit(name.unwrap_or_else(|| "absent".to_owned()))
        }
        4 => Selector::kind(if random.one_in(2) {
            Kind::Source
        } else {
            Kind::Test
        }),
        5 => Selector::Member,
        _ => Selector::Siblings,
    }
}

/// Returns a subject: a selector of [`selector`] with no member in hand,
/// given whole to reach or to dependents once in two, so that a subject that
/// reads the graph is as likely as one that does not; at either grain.
#[must_use]
pub fn subject(random: &mut Random, graph: &Graph) -> Subject {
    let set = selector(random, graph, 2, Hand::Nothing);
    let set = match random.below(4) {
        0 => Selector::reach(set),
        1 => Selector::dependents(set),
        _ => set,
    };
    let grain = if random.one_in(2) {
        Grain::Files
    } else {
        Grain::Units
    };
    Subject { set, grain }
}

/// Returns the grants of `form` judged on `universe` of `graph`, drawn
/// from a stream of their own: of a forbid with `direct = true`, once in
/// two, one or two, each a path and a `to` that name no member; of another
/// rule, none.
fn grants(form: &Form, universe: &Universe, graph: &Graph) -> Vec<Grant> {
    let Form::Forbid {
        forbids: Forbids::Naming,
        ..
    } = form
    else {
        return Vec::new();
    };
    let random = &mut missing::stream_of(&(form, universe, graph, "granted"));
    let many = if random.one_in(2) {
        0
    } else {
        1 + random.below(2)
    };
    (0..many)
        .map(|_| Grant {
            path: selector(random, graph, 1, Hand::Nothing),
            to: selector(random, graph, 1, Hand::Nothing),
        })
        .collect()
}

/// Returns a rule named `rule`: once in three a rule whose member in hand
/// stands at a negative place, of [`at_a_negative_place`]; otherwise a
/// forbid, an acyclic rule or one side of a bound, each as likely. A bound
/// has a subject twice in three times, either side, and a limit of zero to
/// three files. A forbid's second set is given, once in two, an external
/// package that [`graph`] draws, or one that no file names, at either sign.
/// The rule follows the edges that [`followed`] draws; a forbid then says
/// `direct = true` once in three; the rule's universe is that of
/// [`universe`]; and a forbid has, once in three, a set to avoid that names
/// no member, and so has an acyclic rule, drawn from a stream of its own,
/// as are a forbid's grants where it says `direct = true`.
#[must_use]
pub fn rule(random: &mut Random, graph: &Graph) -> Rule {
    let mut form = if random.one_in(3) {
        at_a_negative_place(random, graph)
    } else {
        match random.below(3) {
            0 => Form::Forbid {
                subject: subject(random, graph),
                to: {
                    let to = selector(random, graph, 2, Hand::Member);
                    outside(random, to)
                },
                forbids: Forbids::Reaching,
                avoiding: None,
                granted: Vec::new(),
            },
            1 => Form::Acyclic {
                subject: subject(random, graph),
                avoiding: None,
            },
            _ => {
                let subject = (!random.one_in(3)).then(|| subject(random, graph));
                let hand = if subject.is_some() {
                    Hand::Member
                } else {
                    Hand::Nothing
                };
                let count = selector(random, graph, 2, hand);
                let side = if random.one_in(2) {
                    Side::Upper
                } else {
                    Side::Lower
                };
                Form::Bound {
                    subject,
                    count,
                    side,
                    limit: random.below(4),
                }
            }
        }
    };
    let followed = followed(random);
    if let Form::Forbid { forbids, to, .. } = &mut form
        && random.one_in(3)
    {
        *forbids = Forbids::Naming;
        let random = &mut missing::stream_of(&(&*to, graph));
        if random.one_in(2) {
            let names =
                Selector::missing(random.pick(&[None, Some("pkg.gone")]).copied().flatten());
            *to = Selector::union(to.clone(), names);
        }
    }
    let universe = universe(random, graph);
    if let Form::Forbid { avoiding, .. } = &mut form
        && random.one_in(3)
    {
        *avoiding = Some(selector(random, graph, 1, Hand::Nothing));
    }
    // A forbid with `direct = true` draws its grants from a stream of its
    // own, so that every other draw stays as it was.
    let drawn = grants(&form, &universe, graph);
    if let Form::Forbid { granted, .. } = &mut form {
        *granted = drawn;
    }
    // An acyclic rule draws its set to avoid from a stream of its own, so
    // that every other draw stays as it was.
    if matches!(form, Form::Acyclic { .. }) {
        let random = &mut missing::stream_of(&(&form, &universe, graph));
        if let (Form::Acyclic { avoiding, .. }, true) = (&mut form, random.one_in(3)) {
            *avoiding = Some(selector(random, graph, 1, Hand::Nothing));
        }
    }
    Rule {
        id: "rule".to_owned(),
        form,
        followed,
        universe,
    }
}

/// Returns `to`, a forbid's second set, as it is once in two, and otherwise
/// with an external package of [`PACKAGES`], or `ext:absent`, each as
/// likely, at either sign: the package alone, joined to it, the
/// intersection of its reach with the package, its reach less the package,
/// or the package less it, each as likely.
fn outside(random: &mut Random, to: Selector) -> Selector {
    if random.one_in(2) {
        return to;
    }
    let package = Selector::external(random.pick(&OUTSIDE).copied().unwrap_or_default());
    match random.below(5) {
        0 => package,
        1 => Selector::union(to, package),
        2 => Selector::intersection(Selector::reach(to), package),
        3 => Selector::difference(Selector::reach(to), package),
        _ => Selector::difference(package, to),
    }
}

/// Returns `rule` following the edges up to a point no earlier than its
/// own, and of the same mechanisms: up to `mentioned` once in two, and otherwise up to the
/// point after its own where there is one.
#[must_use]
pub fn later(random: &mut Random, rule: &Rule) -> Rule {
    let up_to = match (random.one_in(2), rule.followed.up_to) {
        (true, _) | (false, Point::Loaded | Point::Mentioned) => Point::Mentioned,
        (false, Point::AtImport) => Point::Loaded,
    };
    Rule {
        followed: Followed {
            up_to,
            mechanisms: rule.followed.mechanisms.clone(),
        },
        ..rule.clone()
    }
}

/// Returns a forbid or a bound, as likely, whose subject reads the graph at
/// the grain of units, and whose second set or count names `self` or
/// `siblings(self)` at a negative place after every flip: less the name in
/// a forbid's second set and in an upper side's count, and joined to it in
/// a lower side's count, whose own place is negative. There the name stands
/// for the member as the other reading gives the subject (4.7 of
/// `docs/spec/rules.md`).
pub fn at_a_negative_place(random: &mut Random, graph: &Graph) -> Form {
    let set = selector(random, graph, 1, Hand::Nothing);
    let set = if random.one_in(2) {
        Selector::reach(set)
    } else {
        Selector::dependents(set)
    };
    let subject = Subject {
        set,
        grain: Grain::Units,
    };
    let named = if random.one_in(2) {
        Selector::Member
    } else {
        Selector::Siblings
    };
    let other = selector(random, graph, 1, Hand::Nothing);
    match random.below(3) {
        0 => Form::Forbid {
            subject,
            to: Selector::difference(other, named),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        1 => Form::Bound {
            subject: Some(subject),
            count: Selector::difference(other, named),
            side: Side::Upper,
            limit: random.below(4),
        },
        _ => Form::Bound {
            subject: Some(subject),
            count: Selector::union(other, named),
            side: Side::Lower,
            limit: random.below(4),
        },
    }
}
