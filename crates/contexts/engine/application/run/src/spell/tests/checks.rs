// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a check in its native reading: a breach's hops and its span, each with a line where its edge keeps one, and the rule changes, as many named as the check names.

use declarations::{Altered, Part, RuleChange};
use rules::{Mode, Place};

use super::super::native::changes::spelled;
use crate::calls::UnresolvedCalls;
use crate::check::{Finding, Judged, Named, RuleChanges, Totals};
use crate::engine::{Asked, InMemory};
use crate::profile::{Files, Profile, Unread};
use crate::question::{Hop, HopWord, Sure};
use crate::resolve::BaseAsked;

/// Returns the check of the working tree that finds `finding` alone, new.
fn judged(finding: Finding) -> Judged {
    Judged {
        commit: "5e1f9b2".to_owned(),
        working: true,
        base: BaseAsked {
            asked: "main".to_owned(),
            default: false,
            commits: vec!["9a0b1c2".to_owned()],
            shallow: false,
        },
        configuration: None,
        local_files: Vec::new(),
        refuses: true,
        totals: Totals {
            new: 1,
            ..Totals::default()
        },
        rules: Vec::new(),
        declarations: Vec::new(),
        rule_changes: RuleChanges::Listed(Vec::new()),
        new: vec![finding],
        owed: Vec::new(),
        paid: Vec::new(),
        unresolved: UnresolvedCalls::default(),
        profile: Profile::working([0; 32], Files::default(), Vec::new(), Unread::default()),
        contracts: false,
    }
}

/// A hop whose edge keeps no line, and the span of a breach at such a hop, are spelled with none, and those that keep one with it.
///
/// Scenario: an engine in memory finds one new breach, whose chain goes from `tests/test_a.py` to `tests/conftest.py` by pytest's loading, which keeps no line, and from there to `shop/a.py` by the import of line 3; its span is at the first hop, and then at the second. The check is asked for the record of each.
///
/// Expected behavior:
/// - the chain's first hop has no line and its second the line 3, both times;
/// - the first span is `tests/test_a.py` with no line, and the second `tests/conftest.py` at line 3.
#[test]
fn a_hop_and_a_span_are_spelled_with_a_line_where_the_edge_keeps_one() {
    let hop = |file: &str, line, imports: &str, mechanism: &str| Hop {
        file: file.to_owned(),
        line,
        imports: imports.to_owned(),
        sure: Sure::Certain,
        when: HopWord::AtImport,
        mechanism: mechanism.to_owned(),
    };
    let (test, conftest) = ("tests/test_a.py", "tests/conftest.py");
    let spelled = |span: (&str, Option<u32>)| {
        let engine = InMemory::new().with_judged(
            ".",
            (None, None),
            Ok(judged(Finding {
                code: "ordy/no-cycle-at-import".to_owned(),
                mode: Mode::Hold,
                place: None,
                sure: Sure::Certain,
                new: true,
                message: "A test loads the shop.".to_owned(),
                span: (span.0.to_owned(), span.1),
                chain: vec![
                    hop(test, None, conftest, "conftest"),
                    hop(conftest, Some(3), "shop/a.py", "import statement"),
                ],
                cause: Some(vec![0]),
                why: Some("Tests stand apart.".to_owned()),
                fix: Some("Move it.".to_owned()),
                fingerprint: [test.to_owned(), "shop/a.py".to_owned()],
                ignored: None,
                accepted: None,
            })),
        );
        let most = Named::AtMost(20);
        let native = crate::native(&engine, &Asked::here(), None, (most, super::AT)).unwrap();
        let [finding] = native.record.findings.items() else {
            panic!("one finding: {:?}", native.record.findings);
        };
        let lines: Vec<Option<u64>> = finding.chain.iter().map(|hop| hop.line).collect();
        (finding.span.file.clone(), finding.span.line, lines)
    };

    let without = spelled((test, None));
    let kept = spelled((conftest, Some(3)));

    let lines = vec![None, Some(3)];
    assert_eq!(without, (test.to_owned(), None, lines.clone()));
    assert_eq!(kept, (conftest.to_owned(), Some(3), lines));
}

/// Returns the rule change of `altered`, of the part `of`, whose code is `code`, at `line` of `ordy.toml`.
fn change(altered: Altered, of: Part, code: &str, line: u32) -> RuleChange {
    RuleChange {
        altered,
        of,
        code: code.to_owned(),
        place: Place {
            file: "ordy.toml".to_owned(),
            line,
        },
    }
}

/// The rule changes of a check are spelled each with its word, its key and its message, as many named as the check names and the rest counted; a check that lists none writes no part, and one whose base did not read writes it `unread`.
///
/// Scenario: a check lists 21 rule changes, the first the removal of the rule `shop/no-http` at line 4 and the second the change of its `mode` at line 9, spelled naming 20 and naming every one; then a check that lists none, and one whose base did not read.
///
/// Expected behavior:
/// - 20 named of 21, truncated, and every one where every one is named;
/// - the first `removed`, coded `shop/no-http`, with no name, at line 4, saying that the base declares the rule there and the head does not;
/// - the second `changed`, its name `mode`, at line 9, saying that the rule's `mode` differs from the base's;
/// - no part where none is listed; a part `unread` of no change where the base did not read.
#[test]
fn rule_changes_are_spelled_named_as_a_check_names_and_unread_where_the_base_did_not_read() {
    let rule = || Part::Rule("shop/no-http".to_owned());
    let mut listed = vec![
        change(Altered::Removed, rule(), "shop/no-http", 4),
        change(
            Altered::Changed("mode".to_owned()),
            rule(),
            "shop/no-http",
            9,
        ),
    ];
    listed.extend((0..19).map(|at| change(Altered::Declined, Part::Top, &format!("d{at:02}"), 1)));
    let listed = RuleChanges::Listed(listed);

    let named = spelled(&listed, Named::AtMost(20)).unwrap();
    let every = spelled(&listed, Named::Every).unwrap();

    let part = &named.changes;
    assert_eq!(
        (part.count(), part.total(), part.truncated()),
        (20, 21, true)
    );
    assert_eq!((every.changes.count(), every.changes.total()), (21, 21));
    let said: Vec<_> = part
        .items()
        .iter()
        .take(2)
        .map(|change| {
            (
                change.says,
                change.code.as_str(),
                change.name.as_deref(),
                change.place.line,
                change.message.as_str(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            (
                formats::Altered::Removed,
                "shop/no-http",
                None,
                4,
                "The base declares the rule `shop/no-http` here, and the head does not."
            ),
            (
                formats::Altered::Changed,
                "shop/no-http",
                Some("mode"),
                9,
                "The `mode` of the rule `shop/no-http` differs from the base's."
            ),
        ]
    );
    assert!(!named.unread);
    assert_eq!(
        spelled(&RuleChanges::Listed(Vec::new()), Named::AtMost(20)),
        None
    );
    let unread = spelled(&RuleChanges::Unread, Named::AtMost(20)).unwrap();
    assert_eq!((unread.unread, unread.changes.total()), (true, 0));
}
