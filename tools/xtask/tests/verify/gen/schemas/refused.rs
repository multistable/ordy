// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` where a change refuses an `ordy.toml` that was read:
//! what it says of it, and where it sends whoever mends it.

use super::{judged, with_the_base_s_folder};
use crate::fake::{Fake, exits};

/// What the generator prints where a `[[units]]` no longer takes `open`.
const REFUSING: &str = "{\"reason\":\"build-finished\",\"success\":true}\nrefuse crates/formats/schemas/configuration.v1.json: `#/properties/units/items` no longer takes the key `open`\n";

/// A change that refuses a rule file that was read is `OUT-003` in words of its own, with a fix that names where the keys of a rule file stand.
///
/// Scenario: the change alters the committed schema of a configuration, against a base that holds a release entry, and the generator answers that a `[[units]]` no longer takes the key `open`.
///
/// Expected behavior:
/// - the one finding is exactly the line below, at the schema: it speaks of an `ordy.toml` that may be refused, and of no reader; and its fix names the two places of the keys and the page that lists the kinds of such a change, and not those of an output.
#[test]
fn a_rule_file_that_is_read_no_more_is_told_so_with_where_its_keys_stand() {
    let changed = "M\0crates/formats/schemas/configuration.v1.json\0";
    let fake = with_the_base_s_folder(Fake::clean().in_git(changed, ""))
        .answering("--against", exits(1, REFUSING));

    let (_, found) = judged(&fake).expect("the fake answers cargo and git");

    let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[OUT-003] crates/formats/schemas/configuration.v1.json:1: An `ordy.toml` that meets the committed schema may now be refused: `#/properties/units/items` no longer takes the key `open`. — fix: Undo the change to a key of `ordy.toml`, in `crates/contexts/engine/domain/declarations/src/keys/` or, for the table `impact`, in `crates/contexts/engine/application/run/src/impact/keys.rs`, by which a file that was read is refused, one of the kinds that `docs/versioning.md` lists, then run `cargo xtask gen`."
        ]
    );
}
