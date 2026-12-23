// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a refusal: what happened, what it is about, what to do and what may follow.

use formats::{NextAction, Outcome, Output, Refusal};
use serde_json::Map;

use crate::render;

/// A refusal is rendered as what happened, then each of its details, what to do, and each command that may follow, and as no field of the line that a program branches on.
///
/// Scenario: two refusals of `ordy check` are rendered: of a change that touches two files that are not read whole, with two next actions; and of a word that is not text, with none.
///
/// Expected behavior:
/// - each opens with `refused: ` and its message; its details stand beneath, each by its name, then its fix;
/// - the commands stand after `try`, one to a line, with no description, and there is no such line where none may follow;
/// - neither shows the code, the reason, the arguments or `ok`.
#[test]
fn a_refusal_is_rendered_as_what_happened_and_what_to_do() {
    let refused = |refusal: Refusal, next: Vec<NextAction>| {
        let args = Some(Map::from_iter([("folder".to_owned(), "shop".into())]));
        render(&Output::new(
            "ordy check",
            Outcome::Refusal { args, refusal },
            next,
        ))
    };
    let files = ["shop/new.py".to_owned(), "shop/old.py".to_owned()];
    let next = vec![
        NextAction::new("ordy describe check", "Describe it."),
        NextAction::new("ordy describe", "List every leaf."),
    ];

    let unread = refused(Refusal::unread_change("shop", &files, 2), next);
    let untold = refused(Refusal::invalid_word("2"), Vec::new());

    assert_eq!(
        unread,
        "refused: A file that the change added or changed was not read whole, so the graph may lack its imports.
  folder: shop
  files: shop/new.py, shop/old.py
  count: 2
  truncated: false
  fix: Mend each such file so that it is read whole, as UTF-8 text that Python's grammar reads within the caps, and check again: `files` names the first of them and `count` counts them all; `ordy profile` names, under `unread`, the first 100 at most of the files of the working tree that are not read whole.
try   ordy describe check
      ordy describe
"
    );
    assert_eq!(
        untold,
        "refused: A word of the command line is not text.\n  place: 2\n  fix: Give each word of the command line as text, in UTF-8: the word at `place` is not.\n"
    );
}
