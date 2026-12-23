// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of help: the page of a leaf and of a tree made up here, that of each leaf of the program's tree, and the lines of that tree's own.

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
exits  of a refused command: 1 failed, 2 usage, 3 not found; it says what
       happened and what to do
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

/// The tree is rendered as what ordy is, how a command is called, a line for each command with the first clause of its description, the options that every command takes, and how to ask for one command's page.
///
/// Scenario: a tree is rendered of three leaves, whose descriptions' first clauses end at a colon, at a full stop after a file's name with a dot in it, and past the width of a line, and of one option.
///
/// Expected behavior:
/// - the text is the page below: each clause stands less the mark that ends it, the dot in `ordy.toml` ends none, and the one that is too long goes on beneath itself;
/// - no field of the line and no next action is shown.
#[test]
fn the_tree_is_rendered_as_a_page_that_lists_each_command_with_its_first_clause() {
    let leaf = |path: &str, description: &str| json!({ "path": path, "description": description });
    let tree = json!({ "tree": {
        "leaves": [
            leaf("send", "Send a crate: by the day asked for."),
            leaf("rules read", "Read ordy.toml as it stands. It writes nothing."),
            leaf("count", "Count each crate that was sent and that arrived and that nobody asked for at all, by day."),
        ],
        "options": [{ "name": "--human", "description": "Print a page, for a person." }],
    } });
    let outcome = Outcome::Result {
        args: Map::new(),
        result: tree,
    };

    let page = render(&Output::new(
        "ordy describe",
        outcome,
        vec![Tree::describing("send")],
    ));

    assert_eq!(
        page,
        "ordy checks each change of a Python codebase against rules about what may import
what, and says what loads what and which tests a change owes.
usage  ordy <command>
  send        Send a crate
  rules read  Read ordy.toml as it stands
  count       Count each crate that was sent and that arrived and that nobody
              asked for at all
options of every command
  --human     Print a page, for a person.
more   ordy <command> --help --human, for how to call one command
"
    );
}

/// Each command of the program's tree has one line on the tree's page, which holds the first clause of its description whole.
///
/// Scenario: the bare `--human` is answered on the program's tree.
///
/// Expected behavior:
/// - for each leaf there is one line that opens with its path, and the line after its path opens the leaf's description;
/// - no line begins a clause that goes on beneath it: the lines between `usage` and `options` are as many as the leaves;
/// - the line of `check` names the default rules beside the declared ones, since a change is held to them where nothing is declared;
/// - no line is longer than 80 characters.
#[test]
fn each_command_of_the_program_has_one_line_on_the_page_of_the_tree() {
    let tree = crate::tree(std::sync::Arc::new(run::InMemory::new()));

    let page = crate::answer(&tree, &["--human"], None, "1.2.3").text();

    let commands = tree.commands();
    let lines: Vec<&str> = page.lines().collect();
    let usage = lines
        .iter()
        .position(|line| line.starts_with("usage"))
        .unwrap();
    let options = lines
        .iter()
        .position(|line| line.starts_with("options"))
        .unwrap();
    let listed = lines.get(usage + 1..options).unwrap();
    assert_eq!(listed.len(), commands.len(), "{page}");
    for (line, command) in listed.iter().zip(commands) {
        let leaf = command.leaf();
        let clause = line
            .trim_start()
            .strip_prefix(&leaf.path)
            .unwrap()
            .trim_start();
        assert!(
            !clause.is_empty() && leaf.description.starts_with(clause),
            "{line}"
        );
    }
    assert!(
        listed.iter().any(|line| line.starts_with("  check ")
            && line.ends_with("the default rules and the declared ones")),
        "{page}"
    );
    assert!(
        lines.iter().all(|line| line.chars().count() <= 80),
        "{page}"
    );
}
