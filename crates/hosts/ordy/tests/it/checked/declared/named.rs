// SPDX-License-Identifier: MIT OR Apache-2.0
//! How many rules a check names: `ordy check` names 20 at most and counts every one (4.6 of `docs/spec/check.md`), the bound that its face gives the engine, which names every rule where a program asks it to.

use super::Room;
use crate::checked::recorded;

/// A check of more than 20 rules names the first 20 and counts every one.
///
/// Scenario: a repository of the package `x` with 22 packages beneath it, `x/l00` to `x/l21`, and a configuration whose one `[[units]]` lays them out as the layers of `x`: a rule for each layer, beside the default rules.
///
/// Expected behavior:
/// - the record counts more than 22 rules, names 20, and says that it names fewer than it counts.
#[test]
fn a_check_names_twenty_rules_at_most_and_counts_every_one() {
    let layers: Vec<String> = (0..22).map(|layer| format!("l{layer:02}")).collect();
    let mut files = vec!["x/__init__.py".to_owned()];
    files.extend(layers.iter().map(|layer| format!("x/{layer}/__init__.py")));
    let tree: Vec<(&str, &str)> = files.iter().map(|file| (file.as_str(), "")).collect();
    let quoted: Vec<String> = layers.iter().map(|layer| format!("\"{layer}\"")).collect();
    let configuration = format!(
        "[[units]]\nmatch = \"x\"\nlayers = [{}]\n",
        quoted.join(", ")
    );
    let room = Room::changed("named-twenty", &tree).unwrap();

    let record = recorded(&room.under(&configuration).unwrap()).unwrap();

    let rules = &record.rules;
    assert_eq!(
        (rules.total() > 22, rules.count(), rules.truncated()),
        (true, 20, true)
    );
}
