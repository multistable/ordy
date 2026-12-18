// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stack that a reading takes, which the extractor spends on the
//! thread that calls it: a file's own at the bound, and a program's that a
//! program that the file runs runs, each read on the stack that the parser
//! states, as the engine's readers are, in the build that the tests run,
//! which is not optimised and spends the most stack.

use facts::{Callee, Facts, Values};
use ordy_parse_ruff::{Ruff, extract};
use ports::Parser as _;

use super::limits::{WAYS, blocks};
use crate::given::read;

/// Returns each call of `facts` as its callee, its line and its value, in
/// the order of where they start.
fn programs(facts: &Facts) -> Vec<(Callee, u32, Values)> {
    facts
        .calls
        .iter()
        .map(|call| (call.callee, call.place.line.get(), call.value.clone()))
        .collect()
}

/// A reading at the bound fits on the stack that the parser states, which its caller gives it.
///
/// Scenario: each way of nesting with the most levels that the bound admits, the twenty expressions, the `yield`s and 2,048 blocks, is read on one thread whose stack is the one that `Ruff` states, as the engine's readers are, in the build that the tests run, which is not optimised and spends the most stack: the extractor parses and reads each on the thread that calls it.
///
/// Expected behavior:
/// - the thread ends, having read each file with no cap.
#[test]
fn a_reading_at_the_bound_fits_on_the_stack_that_the_parser_states() {
    let files: Vec<String> = WAYS
        .iter()
        .map(|(_, levels, statement)| statement(*levels))
        .chain([
            format!("def f():\n    x = {}a\n", "yield ".repeat(1_364)),
            blocks(2_048),
        ])
        .collect();

    let reading = std::thread::Builder::new()
        .stack_size(Ruff.stack())
        .spawn(move || {
            files
                .iter()
                .map(|file| extract(file.as_bytes()).header.caps.len())
                .sum::<usize>()
        })
        .unwrap()
        .join();

    assert_eq!(reading.ok(), Some(0));
}

/// A program that a program runs is read, deep, on the stack that the parser states, after the reading of the file that runs it.
///
/// Scenario: the inner code assigns a value 465 brackets deep, 1,860 units, and then imports `deep`, in 948 characters, near the most that a program's code is folded at; the middle file writes `[sys.executable, "-c", ...]` on its second line, of the inner code, in 991 characters; the outer file writes the same of the middle file. The middle and the outer file are each read on the stack that the parser states, the outer one reading the inner code two programs down.
///
/// Expected behavior:
/// - the middle file is read whole, with no cap, and its program on line 2 loads `deep`: the inner code was read whole;
/// - the outer file is read whole, with no cap, and its program on line 2 is any string, for the program that it runs runs a program in its turn: the inner code was read within it, and the thread ended.
#[test]
fn a_program_that_a_program_runs_is_read_deep_on_the_stack_that_the_parser_states() {
    let inner = format!("x = {}0{}\nimport deep\n", "(".repeat(465), ")".repeat(465));
    let middle = format!("import sys\n[sys.executable, \"-c\", r\"\"\"{inner}\"\"\"]\n");
    let outer = format!("import sys\n[sys.executable, \"-c\", r'''{middle}''']\n");

    let (middle, outer) = (read(&middle), read(&outer));

    assert_eq!(middle.header.caps, []);
    assert_eq!(
        programs(&middle),
        [(Callee::Program, 2, Values::Known(vec!["deep".to_owned()]))]
    );
    assert_eq!(outer.header.caps, []);
    let any = Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };
    assert_eq!(programs(&outer), [(Callee::Program, 2, any)]);
}
