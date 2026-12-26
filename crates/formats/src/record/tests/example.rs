// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page's example record, as the tests read it: its line, the record it states, and the line changed for a planted case.

use crate::{
    Base, BaseFrom, Counts, Edge, Finding, Hop, HopWord, Mode, Paid, Record, RuleRecord, Shown,
    Span, Split, State, Verdict,
};

/// The example record of section 1 of `docs/spec/record.md`, written out.
pub(super) const EXAMPLE: &str = r#"{"format_version":1,"producer":"ordy 0.1.0","commit":"c2","refuses":true,"base":{"asked":"origin/main","from":"default","commits":["c1"],"shallow":false},"rules":{"count":2,"total":2,"truncated":false,"rules":[{"id":"billing/ledger-stays-pure","mode":"hold","verdict":"broken","new":{"certain":1,"possible":0},"owed":{"certain":0,"possible":0},"paid":{"certain":1,"possible":0}},{"id":"billing/no-cycles","mode":"report","verdict":"kept","new":{"certain":0,"possible":0},"owed":{"certain":0,"possible":0},"paid":{"certain":0,"possible":0}}]},"findings":{"count":1,"total":1,"truncated":false,"findings":[{"code":"billing/ledger-stays-pure","mode":"hold","verdict":"broken","state":"new","message":"billing/ledger can now load billing/client.","span":{"file":"billing/ledger/post.py","line":3},"chain":[{"file":"billing/ledger/post.py","line":3,"imports":"billing/client.py","edge":"certain","when":"at import","mechanism":"import statement"}],"cause":[0],"why":"A ledger states its rules in its own words.","fix":"Call the client from the application through a port.","fingerprint":["billing/ledger","billing/client.py"]}]},"owed":{"count":0,"total":0,"truncated":false,"findings":[]},"unaccepted":{"certain":0,"possible":0},"paid":{"count":1,"total":1,"truncated":false,"paid":[{"code":"billing/ledger-stays-pure","fingerprint":["billing/ledger","billing/http.py"]}]}}"#;

/// Returns the record that [`EXAMPLE`] states, field by field as the page gives each.
pub(super) fn example() -> Record {
    Record {
        producer: "ordy 0.1.0".to_owned(),
        commit: "c2".to_owned(),
        working: false,
        refuses: true,
        base: Some(Base {
            asked: "origin/main".to_owned(),
            from: BaseFrom::Default,
            commits: vec!["c1".to_owned()],
            shallow: false,
        }),
        configuration: None,
        local_files: Vec::new(),
        rules: Shown::of(vec![
            rule(
                ("billing/ledger-stays-pure", Mode::Hold, Verdict::Broken),
                Counts {
                    new: Split {
                        certain: 1,
                        possible: 0,
                    },
                    owed: Split::default(),
                    paid: Split {
                        certain: 1,
                        possible: 0,
                    },
                },
            ),
            rule(
                ("billing/no-cycles", Mode::Report, Verdict::Kept),
                Counts::default(),
            ),
        ]),
        findings: Shown::of(vec![Finding {
            code: "billing/ledger-stays-pure".to_owned(),
            mode: Mode::Hold,
            declared: None,
            verdict: Verdict::Broken,
            state: State::New,
            message: "billing/ledger can now load billing/client.".to_owned(),
            span: Span {
                file: "billing/ledger/post.py".to_owned(),
                line: Some(3),
            },
            chain: vec![Hop {
                file: "billing/ledger/post.py".to_owned(),
                line: Some(3),
                imports: "billing/client.py".to_owned(),
                edge: Edge::Certain,
                when: HopWord::AtImport,
                mechanism: "import statement".to_owned(),
            }],
            why: Some("A ledger states its rules in its own words.".to_owned()),
            fix: Some("Call the client from the application through a port.".to_owned()),
            fingerprint: vec!["billing/ledger".to_owned(), "billing/client.py".to_owned()],
            cause: Some(vec![0]),
            ignored_path: None,
            accept: None,
        }]),
        owed: Some(Shown::of(Vec::new())),
        unaccepted: Some(Split::default()),
        paid: Some(Shown::of(vec![Paid {
            code: "billing/ledger-stays-pure".to_owned(),
            fingerprint: vec!["billing/ledger".to_owned(), "billing/http.py".to_owned()],
        }])),
        profile: None,
        unresolved: None,
        declarations: Vec::new(),
        rule_changes: None,
    }
}

/// Returns the rule's record of `id` in `mode` with `verdict`, that no file declares, of `counts`.
fn rule((id, mode, verdict): (&str, Mode, Verdict), counts: Counts) -> RuleRecord {
    RuleRecord {
        id: id.to_owned(),
        mode,
        holds_possible: false,
        declared: None,
        verdict,
        counts: Some(counts),
        undecided: None,
        refused: None,
        accepted: None,
        masked: None,
    }
}

/// Returns [`EXAMPLE`] as JSON, changed by `plant`, written again as one line.
pub(super) fn planted(plant: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
    plant(&mut value);
    value.to_string()
}

/// Changes by `change` the item at `at` of those that `shown` names.
pub(super) fn edited<T: Clone>(shown: &mut Shown<T>, at: usize, change: impl FnOnce(&mut T)) {
    let mut items = shown.items().to_vec();
    change(&mut items[at]);
    *shown = Shown::naming(shown.total(), items);
}
