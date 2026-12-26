// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unresolved calls that a question leaves unchecked: of `why`, where no certain witness is found, those in the files that the first set reaches, none of the set to avoid but its own; of `reach`, those in its files before they are narrowed; of `dependents`, those in the files neither in it nor asked (2.2 and 3.1 of `docs/spec/questions.md`).

use std::num::NonZeroU32;

use graph::{Direction, Graph, Head, UnresolvedCall};

use super::{Question, Read, asking, nothing, reached, shop, why};
use crate::calls::UnresolvedCalls;

/// The shop's unresolved calls: two in `shop/price.py`, one in
/// `shop/tax.py` and one in `tests/test_cart.py`.
fn calls() -> Vec<UnresolvedCall> {
    let at = |(file, line): (&str, u32)| UnresolvedCall {
        file: file.to_owned(),
        line: NonZeroU32::new(line).unwrap(),
        called: "__import__".to_owned(),
    };
    [
        ("shop/price.py", 2),
        ("shop/price.py", 4),
        ("shop/tax.py", 2),
        ("tests/test_cart.py", 3),
    ]
    .map(at)
    .to_vec()
}

/// `why` counts the calls in the files that the first set reaches where it finds no certain witness; `reach` those in its files before they are narrowed; `dependents` those in the files neither in it nor asked.
///
/// Scenario: on the shop, with its calls, `why shop/cart.py` to `shop/price.py`, to `shop/tax.py`, and, with no call known, with none, and avoiding `shop/price.py`, again to `shop/tax.py`; `why shop/tax.py --to ext:httpx`; `reach shop/cart.py`, and with `--only shop/tax.py`; `dependents shop/price.py`.
///
/// Expected behavior:
/// - to `shop/price.py`, a certain witness, `why` counts none; to `shop/tax.py`, a possible one, the 3 calls of `shop/price.py` and `shop/tax.py`, and none of the test; with no call known, no count, with none, none, and avoiding `shop/price.py`, from which no route goes on, the 1 of `shop/tax.py`; from `shop/tax.py`, no witness, its own 1;
/// - `reach` counts the same 3, narrowed or not, though the narrowed answer lists one file;
/// - `dependents`, of 3 files, counts the call of `shop/tax.py` alone, and none of `shop/price.py`, which is asked.
#[test]
fn a_question_counts_the_calls_that_could_change_its_answer() {
    let counted = |calls, files| Some(UnresolvedCalls { calls, files });
    let snapshot = shop();
    let (graph, all) = (Graph::<Head>::of(&snapshot), calls());
    let read = |question: &Question| Read::of(question, "", &Graph::of(&nothing())).unwrap();
    let chain = |from, to, calls| {
        why(&graph, &read(&asking(from, Some(to))), calls)
            .unwrap()
            .unresolved
    };
    let cart = |to, calls| chain("shop/cart.py", to, calls);
    let ask = |question: &Question, direction| {
        reached(&graph, &read(question), (direction, 100), Some(&all)).unwrap()
    };
    let avoiding = Question {
        avoiding: Some("shop/price.py".to_owned()),
        ..asking("shop/cart.py", Some("shop/tax.py"))
    };
    let narrowed = Question {
        only: Some("shop/tax.py".to_owned()),
        ..asking("shop/cart.py", None)
    };

    let reach = ask(&asking("shop/cart.py", None), Direction::Reach);
    let only = ask(&narrowed, Direction::Reach);
    let dependents = ask(&asking("shop/price.py", None), Direction::Dependents);

    assert_eq!(cart("shop/price.py", Some(&all)), counted(0, 0));
    assert_eq!(cart("shop/tax.py", Some(&all)), counted(3, 2));
    assert_eq!(cart("shop/tax.py", None), None);
    assert_eq!(cart("shop/tax.py", Some(&[])), counted(0, 0));
    let avoided = why(&graph, &read(&avoiding), Some(&all)).unwrap();
    assert_eq!(avoided.unresolved, counted(1, 1));
    assert_eq!(chain("shop/tax.py", "ext:httpx", Some(&all)), counted(1, 1));
    assert_eq!(reach.unresolved, counted(3, 2));
    assert_eq!((only.files.total, only.unresolved), (1, counted(3, 2)));
    assert_eq!(dependents.files.total, 3);
    assert_eq!(dependents.unresolved, counted(1, 1));
}
