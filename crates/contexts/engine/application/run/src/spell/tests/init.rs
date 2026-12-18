// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a draft: its units in the order of their names, the grants counted, and each refusal by its reason.

use rules::{Drafted, Needed};

use super::AT;
use crate::check::Unjudged;
use crate::drafted::Draft;
use crate::engine::{Asked, InMemory, Unanswered};
use crate::migrated::{How, Text, Unmigrated};
use crate::resolve::{Side, Unresolved};
use crate::spell::init::init;

/// The grants of every unit are counted, past the twenty units that an answer names.
///
/// Scenario: an engine answers a draft of twenty-three units, each of which reads two others and publishes one file.
///
/// Expected behavior:
/// - the answer counts twenty-three units and names twenty;
/// - the grants are forty-six of `reads` and twenty-three of `publishes`.
#[test]
fn the_grants_of_every_unit_are_counted_past_those_that_are_named() {
    let units = (0..23).map(|at| Drafted {
        name: format!("u{at:02}"),
        path: format!("u{at:02}"),
        reads: [1, 2]
            .map(|on| Needed::Unit(format!("u{:02}", (at + on) % 23)))
            .into(),
        publishes: [format!("u{at:02}/api.py")].into(),
    });
    let draft = Draft {
        file: Some("ordy.toml".to_owned()),
        units: units.collect(),
        texts: Vec::new(),
    };
    let engine = InMemory::new().with_draft(".", Ok(draft));

    let drafting = init(&engine, &Asked::here(), AT).unwrap();

    let value = drafting.draft.value();
    assert_eq!(value["units"]["total"], 23);
    assert_eq!(value["units"]["units"].as_array().map(Vec::len), Some(20));
    assert_eq!(value["grants"]["reads"], 46);
    assert_eq!(value["grants"]["publishes"], 23);
}

/// A draft is spelled with its units in the order of their names, each with its match and how many grants it holds, and their sums; and its file is handed on.
///
/// Scenario: an engine answers the current folder with a draft of `sales`, under `a`, which reads a unit and a file and publishes one folder, and then of `money`, under `b`, which publishes its own file.
///
/// Expected behavior:
/// - `money` stands before `sales`, with no entry of `reads` and one of `publishes`, and `sales` with two and one;
/// - the sums are two and two, the file is `ordy.toml`, and the producer names the program's version;
/// - the text to write is the engine's.
#[test]
fn a_draft_is_spelled_with_its_units_by_name_and_its_grants_counted() {
    let texts = vec![Text {
        file: "ordy.toml".to_owned(),
        how: How::Created,
        text: "[[units]]\n".to_owned(),
    }];
    let unit = |path: &str, reads: &[Needed], publishes: &str| Drafted {
        name: path.rsplit('/').next().unwrap_or_default().to_owned(),
        path: path.to_owned(),
        reads: reads.iter().cloned().collect(),
        publishes: [publishes.to_owned()].into(),
    };
    let reads = [
        Needed::Unit("money".to_owned()),
        Needed::File("a/__init__.py".to_owned()),
    ];
    let draft = Draft {
        file: Some("ordy.toml".to_owned()),
        units: vec![
            unit("a/sales", &reads, "a/sales/api"),
            unit("b/money", &[], "b/money.py"),
        ],
        texts: texts.clone(),
    };
    let engine = InMemory::new().with_draft(".", Ok(draft));

    let drafting = init(&engine, &Asked::here(), AT).unwrap();

    let spelled = drafting.draft;
    let units: Vec<(&str, &str, usize, usize)> = spelled
        .units
        .items()
        .iter()
        .map(|unit| (&*unit.name, &*unit.matched, unit.reads, unit.publishes))
        .collect();
    assert_eq!(
        units,
        [("money", "//b/money", 0, 1), ("sales", "//a/sales", 2, 1)]
    );
    assert_eq!((spelled.reads, spelled.publishes), (2, 2));
    assert_eq!(spelled.file.as_deref(), Some("ordy.toml"));
    assert_eq!(spelled.producer, format!("ordy {AT}"));
    assert_eq!(drafting.texts, texts);
}

/// A draft refused is spelled by its reason, one that a check would not keep as a graph that is not built.
///
/// Scenario: an engine answers the current folder with each refusal of a draft in turn.
///
/// Expected behavior:
/// - each is the reason that the page gives it, and the draft that is not kept says why.
#[test]
fn a_draft_refused_is_spelled_by_its_reason() {
    let file = || "ordy.toml".to_owned();
    let unkept = Unanswered::Unbuilt {
        folder: ".".to_owned(),
        why: "the drafted rule `a/reads` is not kept".to_owned(),
    };
    let refusals = [
        Unmigrated::AlreadyDeclared {
            file: file(),
            line: 3,
            key: "forbid".to_owned(),
        },
        Unmigrated::OutputExists { file: file() },
        Unmigrated::Unwritten {
            file: file(),
            why: "why".to_owned(),
        },
        Unmigrated::Unread(Unresolved::of(unkept, Side::Head).into()),
        Unmigrated::Unread(Unjudged::TwoConfigurations {
            folder: ".".to_owned(),
        }),
    ];

    let spelled = refusals.map(|refusal| {
        let engine = InMemory::new().with_draft(".", Err(refusal));
        let refused = init(&engine, &Asked::here(), AT).err().unwrap();
        refused.refusal
    });

    let reasons = spelled
        .each_ref()
        .map(|refusal| refusal.reason().to_owned());
    assert_eq!(
        reasons.each_ref().map(String::as_str),
        [
            "already_declared",
            "output_exists",
            "unwritable_output",
            "unbuilt_graph",
            "two_configurations"
        ]
    );
    let why = spelled[3].details().get("why").map(ToString::to_string);
    let said = "\"the drafted rule `a/reads` is not kept\"".to_owned();
    assert_eq!(why, Some(said));
}
