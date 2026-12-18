// SPDX-License-Identifier: MIT OR Apache-2.0
//! What local files declare, and what they add on a head to the units whose folders hold them, held equal to what the reference model reads and makes of them, on drawn heads, configurations and local files.

use model::declarations as drawn;
use model::laws::{Beside, Random, beside, locals, paths as drawn_paths, units_document};
use ordy_declarations::{Local, Says, read, read_local, resolve};

use super::units::held_equal;
use super::{table, wrong};

/// The seeds of the test.
const SEEDS: std::ops::Range<u64> = 0..3000;

/// What the local files of a seed read as: each by both readings; or, of
/// the first that one refuses, what each reading says of it.
type Read = Result<(Vec<Local>, Vec<drawn::Local>), Refused>;

/// What the two readings say of a local file that one refuses: the engine's
/// refusal, as a fault in the model's words, and the model's fault that
/// refuses it with every fault that it finds.
type Refused = (
    Option<drawn::Fault>,
    Option<(drawn::Fault, Vec<drawn::Fault>)>,
);

/// Returns the local files `drawn`, each by its path and its document, as
/// the engine and the model each read them; or what each says of the first
/// that one refuses.
fn read_both(drawn: &[(String, drawn::Table)]) -> Read {
    let (mut here, mut by_model) = (Vec::new(), Vec::new());
    for (file, document) in drawn {
        let engine = read_local(&table(document), file);
        let model = drawn::read_local(document, file);
        let (local, expected) = match (engine, model) {
            (Ok(local), Ok(expected)) => (local, expected),
            (engine, model) => {
                let told = engine.err().map(|fault| drawn::Fault {
                    line: fault.line,
                    wrong: wrong(&fault.reason),
                });
                let found = model.err().and_then(|faults| {
                    let first = drawn::refusing(&faults)?;
                    Some((first, faults.into_iter().collect()))
                });
                return Err((told, found));
            }
        };
        here.push(local);
        by_model.push(expected);
    }
    Ok((here, by_model))
}

/// What local files declare, and what they add on a head to the units whose folders hold them, are what the model reads and makes of them; a local file that the model refuses is refused at the line of the model's refusing fault, for a fault that the model finds there.
///
/// Scenario: over the seeds 0 to 2999, a head of `strategy::paths`, a configuration of `strategy::units_document` and up to two local files of `strategy::locals` are drawn, exceptions and accepts beside the root once in three and beside each local file three times in four, from a stream of their own, as `strategy::beside` draws them, and both readings are given them.
///
/// Expected behavior:
/// - each local file is read by both, or refused by both, at one line for one fault;
/// - on the head, the units, the rules of each unit and those that local files declare, each `<unit>/<id>` at its file and line, those judged on no graph, the findings of the declarations, `not_a_unit`, `outside`, `over_limit` and what names nothing among them, the grants, each local file's at its file, each local file with its units, rules and grants, and each exception and accept with the rule that it sets aside, are the model's;
/// - enough of each kind is drawn: refusals, local rules, local files that are no unit's, texts outside their unit, local grants, exceptions past their template's limit, and local exceptions and accepts that set a rule aside and that set none.
#[test]
fn local_files_are_read_and_added_to_their_units_as_the_model_reads_and_adds_them() {
    let (mut refused, mut rules, mut not_a_unit, mut outside, mut granted) = (0, 0, 0, 0, 0);
    let (mut over, mut placed, mut unplaced) = (0, 0, 0);
    for seed in SEEDS {
        let mut random = Random::new(seed);
        let paths = drawn_paths(&mut random);
        let drawn = units_document(&mut random);
        let drawn_locals = locals(&mut random);
        // The exceptions and accepts are drawn from a stream of their own,
        // so that what the root and the local files draw stays as it was.
        let mut aside = Random::new(seed.wrapping_add(1 << 32));
        let drawn = if aside.one_in(3) {
            beside(&mut aside, &drawn, Beside::Root)
        } else {
            drawn
        };
        let drawn_locals: Vec<_> = drawn_locals
            .into_iter()
            .map(|(file, local)| {
                let local = if aside.one_in(4) {
                    local
                } else {
                    beside(&mut aside, &local, Beside::Local)
                };
                (file, local)
            })
            .collect();
        let (Ok(mut here), Ok(mut expected)) =
            (read(&table(&drawn), "ordy.toml"), drawn::read(&drawn))
        else {
            continue;
        };
        let (local_here, local_model) = match read_both(&drawn_locals) {
            Ok(read) => read,
            Err((Some(told), Some((first, faults)))) => {
                assert_eq!(told.line, first.line, "seed {seed}: {faults:?}");
                assert!(faults.contains(&told), "seed {seed}: {told:?}, {faults:?}");
                refused += 1;
                continue;
            }
            Err(said) => panic!("seed {seed}: one reading alone refuses: {said:?}"),
        };
        here.locals = local_here;
        expected.locals = local_model;

        let (made, _) = held_equal(seed, (&drawn, &paths), (&here, &expected));

        rules += made.declared.len();
        for found in &made.found {
            match found.says {
                Says::NotAUnit(_) => not_a_unit += 1,
                Says::Outside(..) => outside += 1,
                Says::OverLimit(_) => over += 1,
                Says::MatchesNothing(..)
                | Says::NotExhaustive(_)
                | Says::SameName(_)
                | Says::Unused { .. }
                | Says::Overridden { .. } => {}
            }
        }
        let local = made.asides.iter().filter(|aside| aside.unit.is_some());
        let (set_aside, set_nothing): (Vec<_>, Vec<_>) =
            local.partition(|aside| aside.rule.is_some());
        placed += set_aside.len();
        unplaced += set_nothing.len();
        granted += made
            .grants
            .iter()
            .filter(|grant| grant.place.file != "ordy.toml")
            .count();
        let unchanged = resolve(&read(&table(&drawn), "ordy.toml").unwrap(), &[]);
        assert!(unchanged.declared.is_empty(), "seed {seed}");
    }
    assert!(refused > 100, "{refused}");
    assert!(rules > 100, "{rules}");
    assert!(not_a_unit > 300 && outside > 10, "{not_a_unit}, {outside}");
    assert!(granted > 100, "{granted}");
    assert!(
        over > 25 && placed > 75 && unplaced > 150,
        "{over}, {placed}, {unplaced}"
    );
}
