// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change that joins a forbid's two modules by imports, where the base joined them only through their package's `__init__.py`, judged by a check: the breach new, its chain the route of imports, its cause the import that the change adds, and its line saying that its member could load the module before only through a package's `__init__.py`, at import too where its rule judges what loads at import (7.17 of `docs/spec/rules.md`, 4.2 of `docs/spec/record.md`).

use super::super::declared::{asked, declaring, rule, text};
use super::super::judged;
use crate::check::Verdict;

/// A forbid between two modules of a package whose `__init__.py` imports every module is owed from the day that it is written; a change that then joins the two by imports breaks it anew.
///
/// Scenario: the package `pkg`, whose `__init__.py` imports `models`, `content` and `decoders`; `models` imports `pkg.content`, and so loads the package's `__init__.py` on the way. The forbid `models-apart` of `pkg/models.py` to `pkg/decoders.py` is owed on the base, through the package's `__init__.py`; the head adds to `content.py` the import of `pkg.decoders`.
///
/// Expected behavior:
/// - the rule is broken by one new breach and none owed;
/// - its finding's chain is `models.py` to `content.py` at line 1, then `content.py` to `decoders.py` at line 1, its cause the second hop;
/// - its line says that `pkg/models.py` could load `pkg/decoders.py` before only through a package's `__init__.py`, and imports its way there now.
#[test]
fn a_change_that_joins_by_imports_two_modules_joined_before_only_through_their_package_is_new() {
    let package: [(&str, &str); 3] = [
        (
            "pkg/__init__.py",
            "from pkg import models, content, decoders\n",
        ),
        ("pkg/models.py", "import pkg.content\n"),
        ("pkg/decoders.py", "x = 1\n"),
    ];
    let apart = ("pkg/content.py", "x = 1\n");
    let joined = ("pkg/content.py", "import pkg.decoders\n");
    let with = |file| [package.as_slice(), &[file]].concat();
    let forbid = rule(
        "forbid",
        1,
        vec![
            text("id", 2, "models-apart"),
            text("from", 3, "pkg/models.py"),
            text("to", 4, "pkg/decoders.py"),
        ],
    );

    let judged = judged(&asked(
        (&with(apart), &with(joined)),
        declaring(vec![forbid]),
    ))
    .unwrap();

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "models-apart")
        .map(|rule| (rule.verdict, rule.new.certain, rule.owed.certain));
    let found: Vec<_> = judged
        .new
        .iter()
        .filter(|finding| finding.code == "models-apart")
        .map(|finding| {
            let chain: Vec<_> = finding
                .chain
                .iter()
                .map(|hop| (hop.file.as_str(), hop.line, hop.imports.as_str()))
                .collect();
            (chain, finding.cause.clone(), finding.message.clone())
        })
        .collect();
    assert_eq!(rule, Some((Some(Verdict::Broken), 1, 0)));
    assert_eq!(
        found,
        [(
            vec![
                ("pkg/models.py", Some(1), "pkg/content.py"),
                ("pkg/content.py", Some(1), "pkg/decoders.py"),
            ],
            Some(vec![1]),
            "pkg/models.py could load pkg/decoders.py before only through a package's __init__.py, and now imports its way there."
                .to_owned()
        )]
    );
}

/// The line of a breach that the rule by imports makes new, of a forbid on what its member loads at import, says so: the module could load the other at import before only through a package's `__init__.py`.
///
/// Scenario: the package `pkg` of the first test, the forbid `models-apart` on what `pkg/models.py` loads at import. On the base, `content.py` imports `pkg.decoders` inside a function, so that at import `models.py` reaches `decoders.py` only through the package's `__init__.py`; the head moves that import to the top of `content.py`.
///
/// Expected behavior:
/// - the rule is broken by one new breach and none owed;
/// - its line says that `pkg/models.py` could load `pkg/decoders.py` at import before only through a package's `__init__.py`, and imports its way there now.
#[test]
fn the_line_of_a_route_by_imports_at_import_says_at_import() {
    let package: [(&str, &str); 3] = [
        (
            "pkg/__init__.py",
            "from pkg import models, content, decoders\n",
        ),
        ("pkg/models.py", "import pkg.content\n"),
        ("pkg/decoders.py", "x = 1\n"),
    ];
    let inside = ("pkg/content.py", "def f():\n    import pkg.decoders\n");
    let at_top = ("pkg/content.py", "import pkg.decoders\n");
    let with = |file| [package.as_slice(), &[file]].concat();
    let forbid = rule(
        "forbid",
        1,
        vec![
            text("id", 2, "models-apart"),
            text("from", 3, "pkg/models.py"),
            text("to", 4, "pkg/decoders.py"),
            text("when", 5, "at-import"),
        ],
    );

    let judged = judged(&asked(
        (&with(inside), &with(at_top)),
        declaring(vec![forbid]),
    ))
    .unwrap();

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "models-apart")
        .map(|rule| (rule.verdict, rule.new.certain, rule.owed.certain));
    let lines: Vec<_> = judged
        .new
        .iter()
        .filter(|finding| finding.code == "models-apart")
        .map(|finding| finding.message.clone())
        .collect();
    assert_eq!(rule, Some((Some(Verdict::Broken), 1, 0)));
    assert_eq!(
        lines,
        [
            "pkg/models.py could load pkg/decoders.py at import before only through a package's __init__.py, and now imports its way there."
        ]
    );
}
