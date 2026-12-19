// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `WORD-003` finds over the hubs' `## Language` sections, and which
//! hub's finding a scope shows.

use std::collections::BTreeSet;

use super::findings;
use crate::stages::guides::Scope;
use crate::stages::guides::tree::Tree;

/// A hub whose `## Language` owns `words`.
fn hub(words: &[&str]) -> String {
    let mut hub = "A part.\n\n## Language\n\nOwns:\n\n".to_owned();
    for word in words {
        hub.push_str("- **");
        hub.push_str(word);
        hub.push_str("**: a word.\n");
    }
    hub
}

/// A tree that holds each hub of `hubs`, by its folder.
fn tree(hubs: &[(&str, String)]) -> Tree {
    let mut tree = Tree::default();
    for (folder, text) in hubs {
        tree.hubs.insert((*folder).to_owned(), text.clone());
    }
    tree
}

/// The lines that `WORD-003` prints over `tree`, for the hubs that `scope` judges.
fn printed(tree: &Tree, scope: &Scope) -> Vec<String> {
    findings(tree, scope)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A word that two hubs own, or that one hub owns twice, is no finding: each context keeps its own sense of a word.
///
/// Scenario: the hub of `crates` owns `row` and `layer`, the hub of `python` owns `mirror` and `Layer`, with a capital, the hub of `docs` owns `page` and `layer`, and the hub of `tools` owns `stage` twice.
///
/// Expected behavior:
/// - nothing is found, over every hub.
#[test]
fn a_word_that_two_hubs_own_or_one_hub_twice_is_no_finding() {
    let tree = tree(&[
        ("crates", hub(&["row", "layer"])),
        ("python", hub(&["mirror", "Layer"])),
        ("docs", hub(&["page", "layer"])),
        ("tools", hub(&["stage", "stage"])),
    ]);

    assert_eq!(printed(&tree, &Scope::All), Vec::<String>::new());
}

/// A finding is shown at the hubs that the scope judges, and at no other.
///
/// Scenario: the hubs of `crates`, `python` and `docs` each state what they own in a sentence; the scope judges the root and `python` alone.
///
/// Expected behavior:
/// - the one finding shown is at the hub of `python`, at the line of its sentence;
/// - the sentences of `crates` and `docs`, hubs that the scope does not judge, are not shown.
#[test]
fn a_finding_is_shown_at_the_hubs_that_the_scope_judges() {
    let sentence = || "A part.\n\n## Language\n\nOwns: page and statement.\n".to_owned();
    let tree = tree(&[
        ("crates", sentence()),
        ("python", sentence()),
        ("docs", sentence()),
    ]);
    let scope = Scope::Owners(BTreeSet::from([String::new(), "python".to_owned()]));

    assert_eq!(
        printed(&tree, &scope),
        [
            "[WORD-003] python/AGENTS.md:5: This `Owns` statement is in no form that the lint reads, so the words it owns are unknown. — fix: Write `Owns:` on a line of its own and, after it, a list whose items each open with the owned word in bold and a colon; or `Owns: no word.` where the part owns none."
        ]
    );
}

/// A `## Language` that cannot be read is a finding of its own form, and a hub with no such section is none.
///
/// Scenario: five hubs: one whose section holds no `Owns` statement; one whose statement lists its words in a sentence; one whose `Owns:` is followed by no list; one whose list holds an item with no bold word; and one that owns no word and then holds, under a paragraph `Also owns:`, a list of an `Owns` list's form. A sixth hub has no `## Language`.
///
/// Expected behavior:
/// - each of the first four is one finding, at the line of the form, which says what cannot be read and gives the two forms that can;
/// - the fifth is one finding at the list's first line, which says that the paragraph before it is not `Owns:`, with the two ways to write the items;
/// - the sixth hub gives none.
#[test]
fn a_language_that_cannot_be_read_is_a_finding_of_its_own_form() {
    let form = "Write `Owns:` on a line of its own and, after it, a list whose items each open with the owned word in bold and a colon; or `Owns: no word.` where the part owns none.";
    let section = |body: &str| format!("A part.\n\n## Language\n\n{body}");
    let tree = tree(&[
        ("a", section("Reads from below: nothing.\n")),
        ("b", section("Owns: row and host.\n")),
        ("c", section("Owns:\n\nThe words of the map.\n")),
        ("d", section("Owns:\n\n- row: a folder.\n")),
        (
            "e",
            section("Owns: no word.\n\nAlso owns:\n\n- **also**: a word.\n"),
        ),
        ("f", "A part.\n\n## Rules\n\n- a rule\n".to_owned()),
    ]);

    assert_eq!(
        printed(&tree, &Scope::All),
        [
            format!(
                "[WORD-003] a/AGENTS.md:3: `## Language` holds no `Owns` statement, so the lint cannot read which words the part owns. — fix: {form}"
            ),
            format!(
                "[WORD-003] b/AGENTS.md:5: This `Owns` statement is in no form that the lint reads, so the words it owns are unknown. — fix: {form}"
            ),
            format!(
                "[WORD-003] c/AGENTS.md:5: No list follows this `Owns:`, so the words it owns are unknown. — fix: {form}"
            ),
            format!(
                "[WORD-003] d/AGENTS.md:7: This item of an `Owns` list does not open with a word in bold and a colon after it, so the word it owns is unknown. — fix: {form}"
            ),
            "[WORD-003] e/AGENTS.md:9: This list has the form of an `Owns` list, each item opening with bold text and a colon, and the paragraph before it is not `Owns:`, so whether the part owns its words is unknown. — fix: Put the items under a line that is `Owns:` and nothing else, where the part owns the words; or write them in another form, where it does not.".to_owned(),
        ]
    );
}
