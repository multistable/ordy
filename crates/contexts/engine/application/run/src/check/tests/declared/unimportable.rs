// SPDX-License-Identifier: MIT OR Apache-2.0
//! A declared forbid whose second set names files with no module name alone: a finding of the declarations, beside what matches nothing (12.12 of `docs/spec/rules.md`).

use rules::{Place, Unmatched};

use super::{BASE, asked, changed, declaring, judged, rule, text};
use crate::check::{Misdeclared, Wrong};

/// A forbid whose second set names files with no module name alone is a finding of the declarations, `unimportable`, at its line, beside what matches nothing, and is judged all the same.
///
/// Scenario: the base and the head hold `my-tools/run.py`, a file with no module name, beside the three packages; the change makes `domain/order.py` import `vendor.client`. `ordy.toml` declares at line 3 a forbid of `domain` loading `my-tools`, and at line 7 one of `domain` loading `gone`, which no graph holds.
///
/// Expected behavior:
/// - the findings are, in the order of their places, the first rule's, which names `my-tools/run.py` in its canonical form, and then the path `gone` of the second;
/// - both rules are judged and kept.
#[test]
fn a_forbid_into_files_with_no_module_name_is_a_finding_and_is_judged() {
    let forbid = |line, id, to| {
        let entries = vec![
            text("id", line, id),
            text("from", line, "domain"),
            text("to", line, to),
        ];
        rule("forbid", line, entries)
    };
    let document = declaring(vec![
        forbid(3, "domain-loads-no-tools", "my-tools"),
        forbid(7, "domain-loads-no-gone", "gone"),
    ]);
    let base = [BASE.as_slice(), &[("my-tools/run.py", "")]].concat();
    let head = [
        changed(&[("domain/order.py", "import vendor.client\n")]),
        vec![("my-tools/run.py", "")],
    ]
    .concat();

    let judged = judged(&asked((&base, &head), document)).unwrap();

    let at = |line| Place {
        file: "ordy.toml".to_owned(),
        line,
    };
    let found = |code: &str, line, what| Misdeclared {
        code: code.to_owned(),
        place: at(line),
        what,
        related: Vec::new(),
    };
    assert_eq!(
        judged.declarations,
        [
            found(
                "domain-loads-no-tools",
                3,
                Wrong::Unimportable(graph::Selector::written_path("my-tools/run.py"), true)
            ),
            found(
                "domain-loads-no-gone",
                7,
                Wrong::Unmatched(Unmatched::Path("gone".to_owned()))
            ),
        ]
    );
    let kept: Vec<(&str, usize)> = judged
        .rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.new.certain))
        .collect();
    assert_eq!(
        kept[..2],
        [("domain-loads-no-gone", 0), ("domain-loads-no-tools", 0)]
    );
}
