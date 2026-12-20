// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` where what the newest release publishes is not
//! known: the newest entry's tag does not stand in the clone, as between
//! the landing of a release's entry and its tag, made last, or in a clone
//! that lacks the newer tags; or the tag names a commit that does not hold
//! the entry. Every schema of the base is then held, and the note says why.

use xtask::changed::Base;

use super::{ALPHA_8, COPY, TAGS, copied, noted, released};
use crate::fake::exits;

/// What the generator prints where a property is removed from the tests of `impact.v1`.
const IMPACT_BROKEN: &str = "{\"reason\":\"build-finished\",\"success\":true}\nbreak crates/formats/schemas/impact.v1.json: the property `start` of `#/$defs/Test` is removed";

/// Where the newest entry's tag does not stand in the clone, as before its release is published, every schema of the base is held, and the note says why.
///
/// Scenario: in turn, the tree holds the entries of `0.1.0-alpha.7`, `alpha.8` and `alpha.9`, and the clone the tags of the first two, as between the landing of the third's entry and its tag; and the tree holds the entry of `alpha.8`, and the clone no tag. The change alters the schema of `impact.v1`, which `alpha.8` does not publish, and the generator answers with a break of it.
///
/// Expected behavior:
/// - for each, the copy of the base's folder holds each of its four schemas, and the generator runs once against it;
/// - the one finding is the generator's break, `OUT-003` at `impact.v1.json`;
/// - it reads nothing at the tag of `alpha.8`, and the note adds exactly the sentence below, which names the newest entry's tag and its path.
#[test]
fn where_the_newest_entry_s_tag_does_not_stand_every_schema_of_the_base_is_held() {
    for (versions, tags, newest) in [
        (
            &["0.1.0-alpha.7", "0.1.0-alpha.8", "0.1.0-alpha.9"][..],
            TAGS,
            "0.1.0-alpha.9",
        ),
        (&["0.1.0-alpha.8"][..], "", "0.1.0-alpha.8"),
    ] {
        let fake = released(
            "M\0crates/formats/schemas/impact.v1.json\0",
            versions,
            tags,
            &ALPHA_8,
            (1, &format!("{IMPACT_BROKEN}\n")),
        );

        let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

        let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
        assert!(
            copied(&fake).iter().all(|(_, text)| text.is_some()),
            "{newest}"
        );
        assert_eq!(
            fake.lines(&format!("--against {COPY} ")).len(),
            1,
            "{newest}"
        );
        assert_eq!(
            crate::fake::heads(&lines),
            ["[OUT-003] crates/formats/schemas/impact.v1.json:1"],
            "{newest}"
        );
        assert!(!fake.ran("v0.1.0-alpha.8:"), "{newest}");
        assert_eq!(
            note,
            Some(format!(
                "It held every schema of the base: no tag `v{newest}` in this clone names a commit that holds the newest release entry, `releases/{newest}.toml`, so what that release publishes is not known."
            )),
            "{newest}"
        );
    }
}

/// A tag that names a commit which does not hold its entry, as one moved by hand, leaves what its release publishes unknown, and every schema of the base is held.
///
/// Scenario: the tree holds the entry of `0.1.0-alpha.8`, the clone its tag, and git lists no `releases/0.1.0-alpha.8.toml` at the tag; the change alters the schema of `impact.v1`, and the generator answers with a break of it.
///
/// Expected behavior:
/// - the copy of the base's folder holds each of its four schemas, and the one finding is `OUT-003` at `impact.v1.json`;
/// - the note says that no tag `v0.1.0-alpha.8` names a commit that holds the entry.
#[test]
fn a_tag_whose_commit_does_not_hold_its_entry_holds_every_schema() {
    let fake = released(
        "M\0crates/formats/schemas/impact.v1.json\0",
        &["0.1.0-alpha.8"],
        TAGS,
        &ALPHA_8,
        (1, &format!("{IMPACT_BROKEN}\n")),
    )
    .answering(
        "git ls-tree -z v0.1.0-alpha.8 -- releases/0.1.0-alpha.8.toml",
        exits(0, ""),
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
    assert!(copied(&fake).iter().all(|(_, text)| text.is_some()));
    assert_eq!(
        crate::fake::heads(&lines),
        ["[OUT-003] crates/formats/schemas/impact.v1.json:1"]
    );
    assert_eq!(
        note.as_deref(),
        Some(
            "It held every schema of the base: no tag `v0.1.0-alpha.8` in this clone names a commit that holds the newest release entry, `releases/0.1.0-alpha.8.toml`, so what that release publishes is not known."
        )
    );
}
