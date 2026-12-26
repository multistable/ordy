// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every alternative of every sum, by the index that minor 0 writes for it,
//! and of every sum that minor 1, minor 2 or minor 5 brings, by the index
//! that it writes.
//! Each index is given by a `match` that names every alternative, so that an
//! alternative added anywhere, at the end too, stops this file from
//! building: an alternative added is a new major, and `VERSION` changes in
//! the change that adds an arm here.

use std::num::NonZeroU32;

use serde::Serialize;

use crate::{
    Anchor, Autouse, Body, Callee, Cap, Change, Clause, Defined, Extent, FixtureName, FixtureValue,
    Guard, Imported, Origin, ParseStatus, Requested, VERSION, Values, Within,
};

/// Returns the first byte that the codec writes for `value`: the index of its alternative.
fn written<T: Serialize>(value: &T) -> u8 {
    postcard::to_allocvec(value).unwrap()[0]
}

/// Returns the index of `clause`.
const fn clause(clause: Clause) -> u8 {
    match clause {
        Clause::Try { .. } => 0,
        Clause::Except { .. } => 1,
        Clause::Else { .. } => 2,
        Clause::Finally => 3,
    }
}

/// Returns the index of `guard`.
const fn guard(guard: Guard) -> u8 {
    match guard {
        Guard::TypeChecking => 0,
        Guard::Try(_) => 1,
        Guard::If => 2,
        Guard::With => 3,
        Guard::For => 4,
        Guard::While => 5,
        Guard::Match => 6,
    }
}

/// Returns the index of `body`.
const fn body(body: &Body) -> u8 {
    match body {
        Body::Class { .. } => 0,
        Body::Function { .. } => 1,
        Body::Method { .. } => 2,
    }
}

/// Returns the index of `within`.
const fn within(within: &Within) -> u8 {
    match within {
        Within::Body(_) => 0,
        Within::Guard(_) => 1,
    }
}

/// Returns the index of `imported`.
const fn imported(imported: &Imported) -> u8 {
    match imported {
        Imported::Module { .. } => 0,
        Imported::Name { .. } => 1,
        Imported::Star { .. } => 2,
    }
}

/// Returns the index of `origin`.
const fn origin(origin: &Origin) -> u8 {
    match origin {
        Origin::Absolute { .. } => 0,
        Origin::Relative { .. } => 1,
    }
}

/// Returns the index of `parse`.
const fn parse(parse: &ParseStatus) -> u8 {
    match parse {
        ParseStatus::Valid => 0,
        ParseStatus::NotUtf8 { .. } => 1,
        ParseStatus::Invalid(_) => 2,
        ParseStatus::Encoded { .. } => 3,
    }
}

/// Returns the index of the other sums' alternatives, each by a match in full.
const fn others(cap: Cap, defined: Defined, change: Change, extent: Extent) -> [u8; 4] {
    let cap = match cap {
        Cap::Depth { .. } => 0,
    };
    let defined = match defined {
        Defined::Class => 0,
        Defined::Function => 1,
        Defined::Assignment => 2,
    };
    let change = match change {
        Change::Sets => 0,
        Change::Extends => 1,
        Change::Removes => 2,
        Change::Deletes => 3,
    };
    let extent = match extent {
        Extent::Whole => 0,
        Extent::Partial => 1,
    };
    [cap, defined, change, extent]
}

/// Returns, for every alternative of `Clause`, `Guard`, `Body` and
/// `Within`, in the order that its type declares, the first byte that the
/// codec writes for it and the index that this file's matches give it.
fn where_a_statement_stands() -> Vec<(u8, u8)> {
    let clauses = [
        Clause::Try { finally: false },
        Clause::Try { finally: true },
        Clause::Except { finally: false },
        Clause::Except { finally: true },
        Clause::Else { finally: false },
        Clause::Else { finally: true },
        Clause::Finally,
    ];
    let guards = [
        Guard::TypeChecking,
        Guard::Try(Clause::Finally),
        Guard::If,
        Guard::With,
        Guard::For,
        Guard::While,
        Guard::Match,
    ];
    let bodies = [
        Body::Class {
            name: String::new(),
        },
        Body::Function {
            name: String::new(),
        },
        Body::Method {
            name: String::new(),
        },
    ];
    let withins = [Within::Body(bodies[0].clone()), Within::Guard(Guard::If)];

    let mut seen: Vec<(u8, u8)> = Vec::new();
    seen.extend(clauses.map(|value| (written(&value), clause(value))));
    seen.extend(guards.map(|value| (written(&value), guard(value))));
    seen.extend(bodies.iter().map(|value| (written(value), body(value))));
    seen.extend(withins.iter().map(|value| (written(value), within(value))));
    seen
}

/// Returns, for every alternative of `Imported`, `Origin`, `ParseStatus`,
/// `Cap`, `Defined`, `Change` and `Extent`, in that order and each in the
/// order that its type declares, the first byte that the codec writes for
/// it and the index that this file's matches give it.
fn what_a_file_says() -> Vec<(u8, u8)> {
    let origins = [
        Origin::Absolute {
            module: String::new(),
        },
        Origin::Relative {
            level: NonZeroU32::MIN,
            module: None,
        },
    ];
    let importeds = [
        Imported::Module {
            module: String::new(),
            alias: None,
        },
        Imported::Name {
            origin: origins[0].clone(),
            name: String::new(),
            alias: None,
        },
        Imported::Star {
            origin: origins[0].clone(),
        },
    ];
    let parses = [
        ParseStatus::Valid,
        ParseStatus::NotUtf8 { offset: 0 },
        ParseStatus::Invalid(Vec::new()),
        ParseStatus::Encoded {
            encoding: String::new(),
        },
    ];
    let cap = Cap::Depth {
        bound: 0,
        line: NonZeroU32::MIN,
    };
    let rest = [
        (cap, Defined::Class, Change::Sets, Extent::Whole),
        (cap, Defined::Function, Change::Extends, Extent::Partial),
        (cap, Defined::Assignment, Change::Removes, Extent::Whole),
        (cap, Defined::Assignment, Change::Deletes, Extent::Partial),
    ];

    let mut seen: Vec<(u8, u8)> = Vec::new();
    seen.extend(
        importeds
            .iter()
            .map(|value| (written(value), imported(value))),
    );
    seen.extend(origins.iter().map(|value| (written(value), origin(value))));
    seen.extend(parses.iter().map(|value| (written(value), parse(value))));
    for (cap, defined, change, extent) in rest {
        let wrote = [
            written(&cap),
            written(&defined),
            written(&change),
            written(&extent),
        ];
        seen.extend(wrote.into_iter().zip(others(cap, defined, change, extent)));
    }
    seen
}

/// Every alternative of every sum is written as the index that minor 0 gives it, in the order that its type declares.
///
/// Scenario: every alternative of each of the eleven sums is encoded alone, and its first byte is read beside the index that this file's matches give it.
///
/// Expected behavior:
/// - the indices belong to major 2, whose every minor writes them so;
/// - `Clause` writes 0 to 3, each of the first three with and without a `finally`, `Guard` 0 to 6, `Body` 0 to 2, `Within` 0 and 1, `Imported` 0 to 2, `Origin` 0 and 1, `ParseStatus` 0 to 3, `Cap` 0, `Defined` 0 to 2, `Change` 0 to 3 and `Extent` 0 and 1, each its match's index.
#[test]
fn every_alternative_of_every_sum_is_written_as_the_index_that_minor_0_gives_it() {
    let mut seen = where_a_statement_stands();
    seen.extend(what_a_file_says());

    assert_eq!(VERSION.major, 2);
    let indices: Vec<u8> = seen.iter().map(|(_, index)| *index).collect();
    assert_eq!(
        indices,
        [
            0, 0, 1, 1, 2, 2, 3, 0, 1, 2, 3, 4, 5, 6, 0, 1, 2, 0, 1, 0, 1, 2, 0, 1, 0, 1, 2, 3, 0,
            0, 0, 0, 0, 1, 1, 1, 0, 2, 2, 0, 0, 2, 3, 1
        ]
    );
    for (wrote, index) in &seen {
        assert_eq!(wrote, index);
    }
}

/// Returns the index of `name`.
const fn fixture_name(name: &FixtureName) -> u8 {
    match name {
        FixtureName::Function => 0,
        FixtureName::Given(_) => 1,
        FixtureName::Computed => 2,
    }
}

/// Returns the index of `autouse`.
const fn autouse(autouse: Autouse) -> u8 {
    match autouse {
        Autouse::Absent => 0,
        Autouse::False => 1,
        Autouse::True => 2,
        Autouse::Computed => 3,
    }
}

/// Returns the index of `requested`.
const fn requested(requested: &Requested) -> u8 {
    match requested {
        Requested::Parameter { .. } => 0,
        Requested::UseFixtures { .. } => 1,
        Requested::Value { .. } => 2,
    }
}

/// Returns the index of `value`.
const fn fixture_value(value: &FixtureValue) -> u8 {
    match value {
        FixtureValue::Named(_) => 0,
        FixtureValue::Computed => 1,
    }
}

/// Every alternative of each sum that minor 1 brings is written as its index, in the order that its type declares.
///
/// Scenario: every alternative of `FixtureName`, `Autouse`, `Requested` and `FixtureValue` is encoded alone, and its first byte is read beside the index that this file's matches give it.
///
/// Expected behavior:
/// - the indices belong to major 2, whose minor 1 brings them;
/// - `FixtureName` writes 0 to 2, `Autouse` 0 to 3, `Requested` 0 to 2 and `FixtureValue` 0 and 1, each its match's index.
#[test]
fn every_alternative_of_minor_1_s_sums_is_written_as_its_index() {
    let names = [
        FixtureName::Function,
        FixtureName::Given(String::new()),
        FixtureName::Computed,
    ];
    let autouses = [
        Autouse::Absent,
        Autouse::False,
        Autouse::True,
        Autouse::Computed,
    ];
    let requesteds = [
        Requested::Parameter {
            name: String::new(),
            defaulted: false,
        },
        Requested::UseFixtures {
            called: None,
            names: Vec::new(),
            extent: Extent::Whole,
        },
        Requested::Value {
            called: None,
            value: FixtureValue::Computed,
        },
    ];
    let values = [FixtureValue::Named(String::new()), FixtureValue::Computed];

    let mut seen: Vec<(u8, u8)> = Vec::new();
    seen.extend(
        names
            .iter()
            .map(|value| (written(value), fixture_name(value))),
    );
    seen.extend(autouses.map(|value| (written(&value), autouse(value))));
    seen.extend(
        requesteds
            .iter()
            .map(|value| (written(value), requested(value))),
    );
    seen.extend(
        values
            .iter()
            .map(|value| (written(value), fixture_value(value))),
    );

    assert_eq!(VERSION.major, 2);
    let indices: Vec<u8> = seen.iter().map(|(_, index)| *index).collect();
    assert_eq!(indices, [0, 1, 2, 0, 1, 2, 3, 0, 1, 2, 0, 1]);
    for (wrote, index) in &seen {
        assert_eq!(wrote, index);
    }
}

/// Returns the index of `values`.
const fn values(values: &Values) -> u8 {
    match values {
        Values::Known(_) => 0,
        Values::Open { .. } => 1,
    }
}

/// Returns the index of `anchor`.
const fn anchor(anchor: Anchor) -> u8 {
    match anchor {
        Anchor::Module => 0,
        Anchor::Package => 1,
        Anchor::Imported(_) => 2,
    }
}

/// Every alternative of each sum that minor 2 brings is written as its index, in the order that its type declares.
///
/// Scenario: every alternative of `Values` and `Anchor` is encoded alone, and its first byte is read beside the index that this file's matches give it.
///
/// Expected behavior:
/// - the version that writes them is 2.7;
/// - `Values` writes 0 and 1, and `Anchor` 0 to 2, each its match's index.
#[test]
fn every_alternative_of_minor_2_s_sums_is_written_as_its_index() {
    let valueses = [
        Values::Known(Vec::new()),
        Values::Open {
            prefix: String::new(),
            suffix: String::new(),
        },
    ];
    let anchors = [Anchor::Module, Anchor::Package, Anchor::Imported(0)];

    let mut seen: Vec<(u8, u8)> = Vec::new();
    seen.extend(valueses.iter().map(|value| (written(value), values(value))));
    seen.extend(anchors.map(|value| (written(&value), anchor(value))));

    assert_eq!((VERSION.major, VERSION.minor), (2, 7));
    let indices: Vec<u8> = seen.iter().map(|(_, index)| *index).collect();
    assert_eq!(indices, [0, 1, 0, 1, 2]);
    for (wrote, index) in &seen {
        assert_eq!(wrote, index);
    }
}

/// Returns the index of `callee`.
const fn callee(callee: Callee) -> u8 {
    match callee {
        Callee::WalkPackages => 0,
        Callee::IterModules => 1,
        Callee::ImportModule => 2,
        Callee::Import => 3,
        Callee::ImportOrSkip => 4,
        Callee::FindSpec => 5,
        Callee::ResolveName => 6,
        Callee::Patch => 7,
        Callee::Program => 8,
        Callee::Pytest => 9,
    }
}

/// Every alternative of the sum that minor 5 brings is written as its index, in the order that its type declares.
///
/// Scenario: every alternative of `Callee` is encoded alone, and its first byte is read beside the index that this file's match gives it.
///
/// Expected behavior:
/// - the version that writes them is 2.7;
/// - `Callee` writes 0 to 9, each its match's index.
#[test]
fn every_alternative_of_minor_5_s_sum_is_written_as_its_index() {
    let callees = [
        Callee::WalkPackages,
        Callee::IterModules,
        Callee::ImportModule,
        Callee::Import,
        Callee::ImportOrSkip,
        Callee::FindSpec,
        Callee::ResolveName,
        Callee::Patch,
        Callee::Program,
        Callee::Pytest,
    ];

    let seen = callees.map(|value| (written(&value), callee(value)));

    assert_eq!((VERSION.major, VERSION.minor), (2, 7));
    assert_eq!(seen.map(|(_, index)| index), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    for (wrote, index) in &seen {
        assert_eq!(wrote, index);
    }
}
