// SPDX-License-Identifier: MIT OR Apache-2.0
//! Trees and the selectors of the whole selector page: a graph of nested folders, units and external packages, a selector of every atom and operator, and a rule whose sets hold globs, units, files and sets to avoid.

use crate::graph::{Edge, External, Graph, Kind, Means, Point, Unit};
use crate::rules::{Form, Rule, Side, Subject};
use crate::selector::{Own, Selector};

use super::super::random::Random;
use super::{Hand, Mix, edge, followed, rule, selector};

/// The paths of which [`tree`] takes some.
const FILES: [&str; 9] = [
    "a.py",
    "app/a.py",
    "app/b.py",
    "app/web/a.py",
    "app/web/test_c.py",
    "apple.py",
    "lib/a.py",
    "lib/b.py",
    "lib/b.py/c.py",
];

/// The names of the units of which [`tree`] makes some.
const UNITS: [&str; 3] = ["src/app", "src/app/web", "src/lib"];

/// The external packages that the files of [`tree`] may name.
const PACKAGES: [&str; 5] = [
    "google",
    "google.cloud",
    "google.cloud.storage",
    "googleapis",
    "httpx",
];

/// The paths and globs of which [`set`] takes some, beside a file's own.
const PATHS: [&str; 15] = [
    "",
    "app",
    "lib/b.py",
    "app/*",
    "*.py",
    "*/a.py",
    "**/a.py",
    "app/**/a.py",
    "**/test_*.py",
    "**",
    "**/**",
    "app/**/**",
    "lib/b.py/**/**",
    "a*",
    "absent.py",
];

/// The names and globs of which [`set`] takes some for a unit.
const NAMES: [&str; 6] = [
    "src/app",
    "src/lib",
    "src/*",
    "src/app/**",
    "*/web",
    "absent",
];

/// The names of which [`set`] takes some for an external package.
const OUTSIDE: [&str; 5] = ["google", "google.cloud", "googleapis", "httpx", "absent"];

/// Returns a tree: a graph of each path of `FILES` two times in three, and
/// always of the first two; an edge between two distinct files once in four,
/// drawn as [`edge`] draws one; an edge from a file into a package of
/// `PACKAGES` once in six, with a hop word of [`edge`]'s; each file in one
/// of three units or in none, each as likely, a unit that holds none once in
/// two left out; each file a test file once in four; and its missing
/// imports, as `missing.rs` draws them.
#[must_use]
pub fn tree(random: &mut Random, mix: Mix) -> Graph {
    let files: Vec<String> = FILES
        .iter()
        .enumerate()
        .filter(|(at, _)| *at < 2 || !random.one_in(3))
        .map(|(_, path)| (*path).to_owned())
        .collect();
    let mut edges = Vec::new();
    let mut externals = Vec::new();
    for from in &files {
        for to in files.iter().filter(|to| *to != from) {
            if random.one_in(4) {
                edges.push(edge(random, from, to, mix));
            }
        }
        for package in PACKAGES {
            if random.one_in(6) {
                externals.push(outside(random, from, package));
            }
        }
    }
    let mut units: Vec<Unit> = UNITS.iter().map(|name| Unit::new(name, &[])).collect();
    for file in &files {
        let at = random.below(4);
        if let Some(unit) = at.checked_sub(1).and_then(|at| units.get_mut(at)) {
            unit.files.push(file.clone());
        }
    }
    units.retain(|unit| !unit.files.is_empty() || random.one_in(2));
    let tests = files.iter().filter(|_| random.one_in(4)).cloned().collect();
    let graph = Graph::unchecked(files, edges, units).tested(tests);
    super::missing::meant(super::missing::missing(graph.leading_out(externals)), mix)
}

/// Returns an edge from `file` into `package` by an import statement, its
/// hop word drawn as [`edge`] draws one.
fn outside(random: &mut Random, file: &str, package: &str) -> External {
    let Edge { loads, .. } = edge(random, file, file, Mix::AllCertain);
    External {
        file: file.to_owned(),
        package: package.to_owned(),
        loads,
        means: Means::Statement,
    }
}

/// Returns `graph`, of [`tree`], with a certain edge added between two
/// distinct files once in four, and one into a package of `PACKAGES` once
/// in six.
#[must_use]
pub fn grown(random: &mut Random, graph: &Graph) -> Graph {
    let mut edges = graph.edges().to_vec();
    let mut externals = graph.externals().to_vec();
    for from in graph.files() {
        for to in graph.files().iter().filter(|to| *to != from) {
            if random.one_in(4) {
                edges.push(edge(random, from, to, Mix::AllCertain));
            }
        }
        for package in PACKAGES {
            if random.one_in(6) {
                externals.push(outside(random, from, package));
            }
        }
    }
    graph.with_edges(edges).leading_out(externals)
}

/// Returns a selector of at most `depth` operators over atoms that [`tree`]'s
/// graphs give a meaning: a list of one to three paths and globs, a unit by
/// its name or a glob, a kind, an external package and, where `in_hand`,
/// `self` and `siblings(self)`; and each operator of the page as likely, a
/// reach and a dependents given a set to avoid once in two, and a point of
/// [`followed`] once in three, with no mechanism, and an imports and an
/// importers a point as often.
#[must_use]
pub fn set(random: &mut Random, graph: &Graph, depth: usize, in_hand: Hand) -> Selector {
    if depth == 0 || random.one_in(4) {
        return atom(random, graph, in_hand);
    }
    let choice = random.below(9);
    let part = |random: &mut Random| set(random, graph, depth - 1, in_hand);
    match choice {
        0 => Selector::union(part(random), part(random)),
        1 => Selector::intersection(part(random), part(random)),
        2 => Selector::difference(part(random), part(random)),
        3 => {
            let own = own(random, graph, depth, in_hand);
            Selector::Reach(Box::new(part(random)), own)
        }
        4 => {
            let own = own(random, graph, depth, in_hand);
            Selector::Dependents(Box::new(part(random)), own)
        }
        5 => {
            let point = point(random);
            Selector::Imports(Box::new(part(random)), point)
        }
        6 => {
            let point = point(random);
            Selector::Importers(Box::new(part(random)), point)
        }
        7 => Selector::units_of(part(random)),
        _ => Selector::files_of(part(random)),
    }
}

/// Returns a point of [`followed`] once in three, and none otherwise.
fn point(random: &mut Random) -> Option<Point> {
    random.one_in(3).then(|| followed(random).up_to)
}

/// Returns what a reach or a dependents of [`set`] is given of its own.
fn own(random: &mut Random, graph: &Graph, depth: usize, in_hand: Hand) -> Own {
    let when = point(random);
    let avoiding = random
        .one_in(2)
        .then(|| Box::new(set(random, graph, depth - 1, in_hand)));
    Own {
        when,
        avoiding,
        ..Own::default()
    }
}

/// Returns an atom of [`set`].
fn atom(random: &mut Random, graph: &Graph, in_hand: Hand) -> Selector {
    match random.below(if in_hand == Hand::Member { 8 } else { 6 }) {
        0..=2 => {
            let mut paths = Vec::new();
            for _ in 0..=random.below(3) {
                let path = if random.one_in(2) {
                    random.pick(graph.files()).cloned()
                } else {
                    random.pick(&PATHS).map(|path| (*path).to_owned())
                };
                paths.extend(path);
            }
            Selector::Paths(paths)
        }
        3 => Selector::unit(random.pick(&NAMES).copied().unwrap_or_default()),
        4 => Selector::kind(if random.one_in(2) {
            Kind::Source
        } else {
            Kind::Test
        }),
        5 => Selector::external(random.pick(&OUTSIDE).copied().unwrap_or_default()),
        6 => Selector::Member,
        _ => Selector::Siblings,
    }
}

/// Returns a rule of [`rule`] on a graph of `strategy::graph`, its sets
/// widened: each list of paths once in four a glob of every file or the top
/// itself; each reach and dependents given a set to avoid, a selector of at
/// most one operator with no member in hand or the reach of one, as likely,
/// once in two; and each reach,
/// dependents, imports and importers once in four given the files of the
/// units of its argument in the argument's place. Once in three its form is
/// instead a bound with no subject, on either side with a limit of one to
/// four files, whose count is the reach of one file avoiding the reach of
/// another, so that a rule whose sign hangs on a set to avoid is drawn often.
#[must_use]
pub fn wide_rule(random: &mut Random, graph: &Graph) -> Rule {
    let mut drawn = rule(random, graph);
    if random.one_in(3) {
        let one = |random: &mut Random| {
            Selector::Paths(random.pick(graph.files()).cloned().into_iter().collect())
        };
        let start = one(random);
        let avoided = Selector::reach(one(random));
        drawn.form = Form::Bound {
            subject: None,
            count: Selector::reach_avoiding(start, avoided),
            side: if random.one_in(2) {
                Side::Upper
            } else {
                Side::Lower
            },
            limit: 1 + random.below(4),
        };
        return drawn;
    }
    let mut widen = |set: &mut Selector| *set = widened(random, graph, set);
    match &mut drawn.form {
        Form::Forbid { subject, to, .. } => {
            widen(&mut subject.set);
            widen(to);
        }
        Form::Acyclic { subject, .. } => widen(&mut subject.set),
        Form::Bound { subject, count, .. } => {
            if let Some(Subject { set, .. }) = subject {
                widen(set);
            }
            widen(count);
        }
    }
    drawn
}

/// Returns `set` widened, as [`wide_rule`] says.
fn widened(random: &mut Random, graph: &Graph, set: &Selector) -> Selector {
    let both = |random: &mut Random, one: &Selector, other: &Selector| {
        (widened(random, graph, one), widened(random, graph, other))
    };
    let given = |random: &mut Random, part: &Selector| {
        let part = widened(random, graph, part);
        Box::new(if random.one_in(4) {
            Selector::files_of(Selector::units_of(part))
        } else {
            part
        })
    };
    let avoiding = |random: &mut Random, own: &Own| Own {
        avoiding: random.one_in(2).then(|| {
            let avoided = selector(random, graph, 1, Hand::Nothing);
            Box::new(if random.one_in(2) {
                Selector::reach(avoided)
            } else {
                avoided
            })
        }),
        ..own.clone()
    };
    match set {
        Selector::Paths(_) if random.one_in(4) => {
            Selector::paths(if random.one_in(2) { &["m*.py"] } else { &[""] })
        }
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => set.clone(),
        Selector::Union(one, other) => {
            let (one, other) = both(random, one, other);
            Selector::union(one, other)
        }
        Selector::Intersection(one, other) => {
            let (one, other) = both(random, one, other);
            Selector::intersection(one, other)
        }
        Selector::Difference(one, other) => {
            let (one, other) = both(random, one, other);
            Selector::difference(one, other)
        }
        Selector::Reach(part, own) => {
            let own = avoiding(random, own);
            Selector::Reach(given(random, part), own)
        }
        Selector::Dependents(part, own) => {
            let own = avoiding(random, own);
            Selector::Dependents(given(random, part), own)
        }
        Selector::Imports(part, point) => Selector::Imports(given(random, part), *point),
        Selector::Importers(part, point) => Selector::Importers(given(random, part), *point),
        Selector::Units(part) => Selector::Units(Box::new(widened(random, graph, part))),
        Selector::Files(part) => Selector::Files(Box::new(widened(random, graph, part))),
    }
}
