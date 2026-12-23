// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a leaf's help: the page of a leaf made up here, and that of each leaf of the program's tree.

use formats::{Description, Effect, Leaf, Outcome, Output, Reason};
use serde_json::{Map, Value, json};

use crate::{Tree, render};

/// Returns the output of the help of a leaf `ship`, whose template takes a value, an option with a value and a switch, and whose result is given as `result` gives it.
fn shipped(result: &Value) -> Output {
    let parameters = json!({ "properties": {
        "crate": { "description": "The crate that is shipped, by its path from the top; its words may be given apart, and are joined." },
        "by_day": { "description": "The day." },
        "dry": { "description": "Ship nothing, and say what would be." },
    } });
    let leaf = Leaf {
        path: "ship".to_owned(),
        description: "Ship a crate: send it, and say when it arrives, by the day that it was asked for or by the next.".to_owned(),
        template: "ordy ship <crate> [--by-day <day>] [--dry]".to_owned(),
        parameters: parameters.as_object().unwrap().clone(),
        result: result.as_object().unwrap().clone(),
        examples: vec!["ordy ship a".to_owned(), "ordy ship a --dry".to_owned()],
        effect: Effect::Write,
        errors: vec![Reason::UnknownOption, Reason::InvalidWord, Reason::UnreadableFolder, Reason::UnknownFolder],
    };
    let outcome = Outcome::Result {
        args: Map::new(),
        result: Description::Leaf(Box::new(leaf)).value(),
    };
    Output::new("ordy describe", outcome, vec![Tree::describing("ship")])
}

/// A leaf's help is rendered as what it does, its call, a line for each part of the call, its examples, each class that it exits with once, and the command that describes it whole; a leaf whose result's schema is whole is rendered field by field.
///
/// Scenario: the help of the leaf `ship` is rendered, its result by one name and by one of two; and the same leaf with its result's schema whole.
///
/// Expected behavior:
/// - each of the first two is the page below: no line is longer than 80 characters, each part of the call stands as the template writes it, less its brackets, and the text beside it is indented alike;
/// - the third opens with the line's own `format_version`.
#[test]
fn a_leaf_s_help_is_rendered_as_a_page_that_says_how_to_call_it() {
    let by_name = json!({ "$ref": "shipment.v1" });
    let one_of_two = json!({ "anyOf": [{ "$ref": "shipment.v1" }, { "$ref": "refund.v0" }] });
    let whole = json!({ "$id": "shipment.v1", "type": "object" });

    let pages = [by_name, one_of_two].map(|result| render(&shipped(&result)));

    let page = "Ship a crate: send it, and say when it arrives, by the day that it was asked for
or by the next.
usage  ordy ship <crate> [--by-day <day>] [--dry]
  <crate>         The crate that is shipped, by its path from the top; its words
                  may be given apart, and are joined.
  --by-day <day>  The day.
  --dry           Ship nothing, and say what would be.
examples
  ordy ship a
  ordy ship a --dry
exits  1 failed, 2 usage, 3 not found; a refusal says what happened and what to
       do
more   ordy describe ship, for each refusal and the JSON Schema of the result
";
    assert_eq!(pages, [page, page]);
    assert!(render(&shipped(&whole)).starts_with("format_version: 1\nok: true\n"));
}

/// The page of each leaf of the program's tree names each parameter of the leaf, and no line of it is longer than 80 characters.
///
/// Scenario: `<path> --help --human` is answered for each leaf of the program's tree.
///
/// Expected behavior:
/// - each text opens with the first words of the leaf's description, and holds `usage`, `examples`, `exits` and `more`;
/// - the parts of the call that open a line are as many as the parameters that the leaf declares;
/// - no line is longer than 80 characters.
#[test]
fn the_page_of_each_leaf_names_each_parameter_and_stays_80_characters_wide() {
    let tree = crate::tree(std::sync::Arc::new(run::InMemory::new()));
    for command in tree.commands() {
        let leaf = command.leaf();
        let words: Vec<&str> = leaf.path.split(' ').chain(["--help", "--human"]).collect();

        let page = crate::answer(&tree, &words, None, "1.2.3").text();

        let opens = |lead: &str| page.lines().filter(|line| line.starts_with(lead)).count();
        let first = leaf.description.split(' ').next().unwrap();
        assert!(page.starts_with(first), "{}: {page}", leaf.path);
        for lead in ["usage  ordy", "examples", "exits  ", "more   ordy describe"] {
            assert_eq!(opens(lead), 1, "{}: {lead}", leaf.path);
        }
        let parameters = leaf.parameters["properties"].as_object().unwrap().len();
        assert_eq!(opens("  <") + opens("  --"), parameters, "{}", leaf.path);
        let widest = page.lines().map(|line| line.chars().count()).max();
        assert!(widest <= Some(80), "{}: {widest:?}", leaf.path);
    }
}
