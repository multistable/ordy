// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page's example decision, as the tests read it: its line, the decision it states, a made-up decision of everything, and a line changed for a planted case.

use crate::{Decided, Decision, Tested, TestedBy, Unnarrowed, UnnarrowedBy};

/// The example decision's record of section 9 of `docs/spec/record.md`, written out.
pub(super) const EXAMPLE: &str = r#"{"format_version":0,"producer":"ordy 0.1.0","base":"c1","commit":"c2","changed":["shop/rates.py","uv.lock"],"recording":"r7","decision":"narrowed","tests":[{"path":"tests/test_rates.py","by":"reached","says":"`tests/test_rates.py` may reach `shop/rates.py`."}]}"#;

/// A made-up decision of everything, with no recording, and two grounds given out of the order of their words.
pub(super) const EVERYTHING: &str = r#"{"format_version":0,"producer":"ordy 0.1.0","base":"c1","commit":"c3","changed":["uv.lock"],"decision":"everything","grounds":[{"by":"unrecorded","says":"No recording was given."},{"by":"input","says":"`uv.lock` is an input of every test."}]}"#;

/// Returns the decision that [`EXAMPLE`] states, field by field as the page gives each.
pub(super) fn example() -> Decision {
    Decision {
        producer: "ordy 0.1.0".to_owned(),
        base: "c1".to_owned(),
        commit: "c2".to_owned(),
        working: false,
        changed: vec!["shop/rates.py".to_owned(), "uv.lock".to_owned()],
        digests: None,
        recording: Some("r7".to_owned()),
        suite: None,
        decided: Decided::Narrowed(vec![Tested {
            path: "tests/test_rates.py".to_owned(),
            by: TestedBy::Reached,
            says: "`tests/test_rates.py` may reach `shop/rates.py`.".to_owned(),
            chain: None,
        }]),
    }
}

/// Returns the decision that [`EVERYTHING`] states, its grounds in the order of their words.
pub(super) fn everything() -> Decision {
    Decision {
        producer: "ordy 0.1.0".to_owned(),
        base: "c1".to_owned(),
        commit: "c3".to_owned(),
        working: false,
        changed: vec!["uv.lock".to_owned()],
        digests: None,
        recording: None,
        suite: None,
        decided: Decided::Everything {
            at_least: None,
            grounds: vec![
                Unnarrowed {
                    by: UnnarrowedBy::Input,
                    says: "`uv.lock` is an input of every test.".to_owned(),
                    paths: Vec::new(),
                },
                Unnarrowed {
                    by: UnnarrowedBy::Unrecorded,
                    says: "No recording was given.".to_owned(),
                    paths: Vec::new(),
                },
            ],
        },
    }
}

/// Returns `line` as JSON, changed by `plant`, written again as one line.
pub(super) fn planted(line: &str, plant: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value: serde_json::Value = serde_json::from_str(line).unwrap();
    plant(&mut value);
    value.to_string()
}
