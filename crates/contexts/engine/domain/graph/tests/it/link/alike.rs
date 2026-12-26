// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking reads no part of a file's header: a codebase whose files' headers say other bytes, another parse and caps links to the same bytes, and `read_alike` holds of a file's facts and those with another header, and of no two facts that differ in any one part that linking reads, at as many items there.

use std::num::NonZeroU32;

use facts::{
    Autouse, Call, Callee, Cap, Catches, Catching, Chain, Change, ContentId, Defined, Definition,
    Enclosure, Extent, Facts, Fixture, FixtureName, Folded, Guard, Literal, Names, ParseStatus,
    Place, Pragma, Request, Requested, Unparsed, Values, Within,
};
use fastrand::Rng;
use ordy_graph::{Codebase, link, read_alike};

use super::relink::{fuller, importing};
use crate::written::{Written, in_projects, written};

/// Returns `facts` with a header that says other bytes, a parse refused
/// at one place and a cap hit: every part of the header but the
/// extractor, which a run's key holds.
fn headed_otherwise(facts: &Facts) -> Facts {
    let mut other = facts.clone();
    other.header.content = ContentId::of(b"other bytes");
    other.header.parse = ParseStatus::Invalid(vec![Unparsed {
        line: NonZeroU32::MIN,
        message: "drawn".to_owned(),
    }]);
    other.header.caps = vec![Cap::Depth {
        bound: 1,
        line: NonZeroU32::MIN,
    }];
    other
}

/// Which of two items a part is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    /// The first.
    A,
    /// The second, which differs from the first.
    B,
}

/// A part of a file's facts, by its name, with what adds one item to it.
type Part = (&'static str, fn(&mut Facts, Item));

/// The parts of a file's facts that linking reads, each by its name, with
/// what adds one item to it, `A` or `B` as asked; so that two facts given
/// one item each in one part hold as many items there and differ in it.
const PARTS: [Part; 18] = [
    ("enclosures", |facts, item| {
        facts.enclosures.push(Enclosure {
            within: Within::Guard(match item {
                Item::A => Guard::If,
                Item::B => Guard::TypeChecking,
            }),
            inside: None,
        });
    }),
    ("definitions", |facts, item| {
        facts.definitions.push(Definition {
            name: named(item).to_owned(),
            defined: Defined::Function,
            place: at(905),
            within: None,
        });
    }),
    ("imports", |facts, item| {
        facts.imports.push(importing(named(item), 905));
    }),
    ("lazy modules", |facts, item| {
        facts.lazy_modules.push(listing(item));
    }),
    ("all", |facts, item| {
        facts.all.push(listing(item));
    }),
    ("strings", |facts, item| {
        facts.strings.push(Literal {
            text: named(item).to_owned(),
            place: at(905),
            within: None,
        });
    }),
    ("chains", |facts, item| {
        facts.chains.push(Chain {
            text: named(item).to_owned(),
            place: at(905),
            within: None,
        });
    }),
    ("fixtures", |facts, item| {
        facts.fixtures.push(Fixture {
            function: named(item).to_owned(),
            decorator: None,
            name: FixtureName::Function,
            autouse: Autouse::Absent,
            options: Extent::Whole,
            body: 0,
            place: at(905),
            within: None,
        });
    }),
    ("requests", |facts, item| {
        facts.requests.push(Request {
            requested: Requested::Parameter {
                name: named(item).to_owned(),
                defaulted: false,
            },
            place: at(905),
            within: None,
        });
    }),
    ("pytest plugins", |facts, item| {
        facts.pytest_plugins.push(listing(item));
    }),
    ("pragmas", |facts, item| {
        facts.pragmas.push(Pragma {
            tool: "ordy".to_owned(),
            verb: "loads".to_owned(),
            arguments: vec![named(item).to_owned()],
            place: at(905),
        });
    }),
    ("folded", |facts, item| {
        facts.folded.push(Folded {
            start: None,
            value: Values::Known(vec![named(item).to_owned()]),
            place: at(905),
            within: None,
        });
    }),
    ("catching", |facts, item| {
        facts.catching.push(Catching {
            clause: 0,
            catches: match item {
                Item::A => Catches::ImportError,
                Item::B => Catches::ModuleNotFoundError,
            },
        });
    }),
    ("installs", |facts, item| {
        facts.installs = item == Item::A;
    }),
    ("main guards", |facts, item| {
        facts.main_guards.push(u32::from(item == Item::A));
    }),
    ("calls", |facts, item| {
        facts.calls.push(Call {
            callee: Callee::ImportModule,
            called: None,
            start: None,
            value: Values::Known(vec![named(item).to_owned()]),
            place: at(905),
            last: at(905).line,
            within: None,
        });
    }),
    ("places of pragmas", |facts, item| {
        facts.pragmas_within.push(match item {
            Item::A => None,
            Item::B => Some(0),
        });
    }),
    ("named guards", |facts, item| {
        facts.named_guards.push(u32::from(item == Item::A));
    }),
];

/// Returns the name that `item` names.
const fn named(item: Item) -> &'static str {
    match item {
        Item::A => "drawn.a",
        Item::B => "drawn.b",
    }
}

/// Returns the place at the start of line `line`.
fn at(line: u32) -> Place {
    Place {
        line: NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN),
        column: NonZeroU32::MIN,
    }
}

/// Returns a statement that sets a list of names to the one that `item`
/// names.
fn listing(item: Item) -> Names {
    Names {
        place: at(905),
        guards: Vec::new(),
        change: Change::Sets,
        names: vec![named(item).to_owned()],
        extent: Extent::Whole,
    }
}

/// Returns `facts` given `item` in the part `part`.
fn given(facts: &Facts, part: fn(&mut Facts, Item), item: Item) -> Facts {
    let mut given = facts.clone();
    part(&mut given, item);
    given
}

/// Returns the bytes that `files` freeze to, linked under the roots of
/// `drawn`; none where they make no graph.
fn frozen(drawn: &Written, files: &[(String, Facts)]) -> Option<Vec<u8>> {
    let found = drawn.found_to_link();
    let written = files.iter().map(|(path, facts)| ordy_graph::Written {
        path,
        kind: Written::kind(path),
        facts,
    });
    let codebase = Codebase {
        files: written.collect(),
        found: &found,
        lazy: drawn.lazy,
    };
    let snapshot = link(&codebase).ok()?.freeze().ok()?;
    Some(snapshot.as_bytes().to_vec())
}

/// Linking reads no part of a file's header, and `read_alike` says which facts link alike.
///
/// Scenario: 200 codebases are drawn from the seeds 0 to 199, the even seeds by `written`, under given roots, and the odd ones by `in_projects`, each with conftests, test modules, strings, declarations and calls drawn from the seed, and linked and frozen. Then every file's header is made to say other bytes, a parse refused at one place and a cap hit, and the codebase is linked and frozen again. Then each file's facts are given one item in each part that linking reads, one part at a time, once an item `A` and once an item `B` that differs from it, so that the two hold as many items in that part.
///
/// Expected behavior:
/// - the codebase with every header changed freezes to the bytes that it froze to before;
/// - `read_alike` holds of each file's facts and those with the other header;
/// - for each of the 18 parts, it holds of each file's facts given `A` there and those given `A` with the other header, and does not hold of those given `A` and those given `B`;
/// - the draws link at least 1,500 files.
#[test]
fn linking_reads_no_part_of_a_file_s_header() {
    let mut files_linked = 0_usize;
    for seed in 0..200 {
        let mut rng = Rng::with_seed(seed);
        let drawn = if seed % 2 == 0 {
            written(&mut rng)
        } else {
            in_projects(&mut rng)
        };
        let files = fuller(&drawn, &mut rng);
        let headed: Vec<(String, Facts)> = files
            .iter()
            .map(|(path, facts)| (path.clone(), headed_otherwise(facts)))
            .collect();

        assert_eq!(
            frozen(&drawn, &headed),
            frozen(&drawn, &files),
            "seed {seed}: the same bytes with every header changed"
        );
        for ((path, facts), (_, other)) in files.iter().zip(&headed) {
            assert!(read_alike(facts, other), "seed {seed}, {path}: alike");
            for (name, part) in PARTS {
                let (a, b) = (given(facts, part, Item::A), given(facts, part, Item::B));
                assert!(
                    read_alike(&a, &headed_otherwise(&a)),
                    "seed {seed}, {path}, {name}: alike under another header"
                );
                assert!(
                    !read_alike(&a, &b),
                    "seed {seed}, {path}, {name}: not alike"
                );
            }
        }
        files_linked += files.len();
    }

    assert!(files_linked >= 1_500, "{files_linked} files linked");
}
