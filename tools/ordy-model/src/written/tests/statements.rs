// SPDX-License-Identifier: MIT OR Apache-2.0
//! The test of how a reading tells the statements of one file apart, against 2.18, 2.26 and 2.27 of `docs/spec/graph.md`.

use std::num::NonZeroU32;

use crate::written::{Entering, Statement, Writing};

use super::reading::{module, name, reading};

/// Two imports that no statement numbers are two statements, and two that share a number are one, in whatever order the imports are given.
///
/// Scenario: under the top, beside the package `a`, `q.py` holds six imports: `import zz` twice and `import a.gone` twice, none of them numbered, and `import zz` and `from zz import x`, both numbered as the seventh statement; `r.py` holds one `import zz`, not numbered. The codebase is read with the imports in that order and in the opposite one.
///
/// Expected behavior:
/// - four statements are kept as naming the external package `zz`: the seventh of `q.py`, once for its two imports, the two of `q.py` that no statement numbers, each a statement of its own, and the one of `r.py`;
/// - two statements are kept as writing the missing import `a.gone`, each a statement of its own;
/// - the opposite order keeps the same statements.
#[test]
fn two_imports_that_no_statement_numbers_are_two_statements_and_two_of_one_number_are_one() {
    let seventh = NonZeroU32::new(7).unwrap_or(NonZeroU32::MIN);
    let mut imports = vec![
        ("q.py", module("zz")),
        ("q.py", module("zz")),
        ("q.py", module("a.gone")),
        ("q.py", module("a.gone")),
        ("q.py", module("zz").in_statement(seventh)),
        ("q.py", name("zz", "x").in_statement(seventh)),
        ("r.py", module("zz")),
    ];
    let files = ["a/__init__.py", "q.py", "r.py"];

    let read = reading(&files, &imports);
    imports.reverse();
    let reversed = reading(&files, &imports);

    let entering = |file: &str, statement: Statement| Entering {
        file: file.to_owned(),
        package: "zz".to_owned(),
        statement,
    };
    let writing = |statement: Statement| Writing {
        file: "q.py".to_owned(),
        name: "a.gone".to_owned(),
        statement,
    };
    assert_eq!(
        read.entering.iter().cloned().collect::<Vec<_>>(),
        [
            entering("q.py", Statement::Numbered(seventh)),
            entering("q.py", Statement::Alone(2)),
            entering("q.py", Statement::Alone(3)),
            entering("r.py", Statement::Alone(0)),
        ]
    );
    assert_eq!(
        read.writing.iter().cloned().collect::<Vec<_>>(),
        [writing(Statement::Alone(0)), writing(Statement::Alone(1))]
    );
    assert_eq!(
        (&reversed.entering, &reversed.writing),
        (&read.entering, &read.writing)
    );
}
