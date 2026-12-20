// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a check in its native reading: a breach's hops and its span, each with a line where its edge keeps one.

use rules::Mode;

use crate::check::{Finding, Judged, Named, Totals};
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
        new: vec![finding],
        owed: Vec::new(),
        paid: Vec::new(),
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
