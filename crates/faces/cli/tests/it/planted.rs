// SPDX-License-Identifier: MIT OR Apache-2.0
//! Leaves made wrong: each check of the census, run on a tree that holds the program's own leaves and one leaf with a planted fault, must find that leaf and nothing else.
//!
//! The planted leaf is `sample` (`sample.rs`). Made well, it passes every
//! check ([`well_made`]); each case then changes one thing of it, and names
//! the exact finding that the change must give.

use formats::{Leaf, Reason};
use ordy_cli::{Command, Run};
use serde_json::{Map, Value, json};

use crate::census::{declarations, depths, met, next_actions, refusals, results};
use crate::sample::{
    command, deep, leaf, next_holds_a_placeholder, next_names_no_leaf, next_sets_a_variable,
    next_without_the_program, no_next, none, refuses_under_another_code,
    refuses_under_another_name, refuses_well, refuses_with_a_line_off_the_schema,
    refuses_with_other_keys, refuses_with_undeclared_args, refusing, refusing_on, undeclared, well,
    with,
};

/// What the check of refusals finds of a leaf whose list of reasons is not that of the lines it states and of the current folder.
const LISTS: &str = "`sample`: the reasons it lists are not, each once, the reasons of the lines it states and those that the current folder meets.";

/// Makes `schema` one that no validator takes: its `type` is a number.
fn no_schema(schema: &mut Map<String, Value>) {
    schema.insert("type".to_owned(), json!(7));
}

/// The planted leaf, made well, passes every check.
///
/// Scenario: `sample` is planted as it is made well; then as it lists and states a refusal of its own that it gives as its constructor makes it; then as it lists `no_repository`, which no line states and the current folder alone meets, first in its list; every check of the census runs on each tree.
///
/// Expected behavior:
/// - no check finds anything, so that what each later case finds is the one thing it changed.
#[test]
fn well_made() {
    let mut here = leaf();
    here.errors.insert(0, Reason::NoRepository);
    let meeting_here = command(here, none, well).meeting_here(&[Reason::NoRepository]);
    for planted in [
        command(leaf(), none, well),
        refusing(refuses_well),
        meeting_here,
    ] {
        let tree = with(planted);

        let found = [
            declarations(&tree),
            results(&tree),
            refusals(&tree),
            met(&tree),
            next_actions(&tree),
            depths(&tree),
        ]
        .concat();

        assert_eq!(found, Vec::<String>::new());
    }
}

/// A leaf whose declarations are not in the page's form is found by the check of declarations.
///
/// Scenario: `sample` is planted with one fault at a time: a path that holds an underscore; a path that begins with a digit; a description that is no sentence; a template that calls another command; an example that calls another command; no example; `parameters` that are no JSON Schema; a `result` that is none; and the path of `describe`.
///
/// Expected behavior:
/// - each is found once, for exactly its fault;
/// - nothing of the program's own leaves is found.
#[test]
fn a_leaf_whose_declarations_are_not_in_the_page_s_form_is_found() {
    let pathed = |path: &str| {
        let mut planted = leaf();
        planted.path = path.to_owned();
        planted.template = format!("ordy {path}");
        planted.examples = vec![format!("ordy {path}")];
        planted
    };
    let changed = |change: fn(&mut Leaf)| {
        let mut planted = leaf();
        change(&mut planted);
        planted
    };
    let spelling = "the path is not lower-case words, one space apart.";
    let cases = [
        (pathed("reach_far"), format!("`reach_far`: {spelling}")),
        (pathed("9reach"), format!("`9reach`: {spelling}")),
        (
            changed(|planted| planted.description.truncate(8)),
            "`sample`: the description is not a sentence.".to_owned(),
        ),
        (
            changed(|planted| planted.template.insert_str(0, "run ")),
            "`sample`: the template does not begin with `ordy sample`.".to_owned(),
        ),
        (
            changed(|planted| planted.examples = vec!["ordy describe".to_owned()]),
            "`sample`: the example `ordy describe` does not call the leaf.".to_owned(),
        ),
        (
            changed(|planted| planted.examples.clear()),
            "`sample`: the leaf gives no example.".to_owned(),
        ),
        (
            changed(|planted| no_schema(&mut planted.parameters)),
            "`sample`: `parameters` is no JSON Schema.".to_owned(),
        ),
        (
            changed(|planted| no_schema(&mut planted.result)),
            "`sample`: `result` is no JSON Schema.".to_owned(),
        ),
        (
            pathed("describe"),
            "`describe`: two leaves share the path.".to_owned(),
        ),
    ];

    for (planted, finding) in cases {
        assert_eq!(declarations(&with(command(planted, none, well))), [finding]);
    }
}

/// A leaf whose example is not answered as it declares is found by the check of results.
///
/// Scenario: `sample` is planted six times, each with one fault: it declares a text and returns a number; its example names no leaf; its example is no line of the program; its example calls `describe`; it returns an argument it does not declare; its line carries a next action that fails the schema of an output.
///
/// Expected behavior:
/// - each is found once, for exactly its fault;
/// - nothing of the program's own leaves is found.
#[test]
fn a_leaf_whose_example_is_not_answered_as_it_declares_is_found() {
    let mut text = leaf();
    text.result.insert("type".to_owned(), json!("string"));
    let exampled = |example: &str| {
        let mut planted = leaf();
        planted.examples = vec![example.to_owned()];
        planted.result = Map::new();
        planted
    };
    let cases = [
        (
            command(text, none, well),
            "`ordy sample`: the result does not meet the leaf's `result`.",
        ),
        (
            command(exampled("ordy nope"), none, well),
            "`ordy nope`: the example is refused.",
        ),
        (
            command(exampled("sample"), none, well),
            "`sample`: the example is not a line of the program.",
        ),
        (
            command(exampled("ordy describe"), none, well),
            "`ordy describe`: the example is not answered under the leaf's own command.",
        ),
        (
            command(leaf(), undeclared, well),
            "`ordy sample`: the arguments do not meet the leaf's `parameters`.",
        ),
        (
            command(leaf(), none, next_without_the_program),
            "`ordy sample`: the line does not meet the schema of an output.",
        ),
    ];

    for (planted, finding) in cases {
        assert_eq!(results(&with(planted)), [finding]);
    }
}

/// A leaf whose stated line is not refused as it states is found by the check of refusals.
///
/// Scenario: `sample` is planted with one fault at a time, each in a tree of its own on a thread of its own: it lists a reason and states no line for it; it lists a reason twice; the current folder alone meets a reason that it does not list; its stated line is answered with a result; its stated line is refused for another reason, with that reason's own code and keys; its stated line is no line of the program; its stated line calls `describe`; its refusal carries another reason's name, under the stated reason's code and key; its refusal carries another code; its refusal carries other keys; its refusal carries an argument that it does not declare; its refusal's line fails the schema of an output.
///
/// Expected behavior:
/// - each of the twelve is found once, for exactly its fault;
/// - nothing of the program's own leaves is found.
#[test]
fn a_leaf_whose_stated_line_is_not_refused_as_it_states_is_found() {
    let mut silent = leaf();
    silent.errors.push(Reason::UnknownName);
    let mut twice = leaf();
    twice.errors.push(Reason::InvalidSetting);
    let unlisted = command(leaf(), none, well).meeting_here(&[Reason::NoRepository]);
    let stating = |line: &'static str| refusing_on(line, refuses_well);
    let as_stated = "the line is not refused `unknown_name` with its code and its keys.";
    let cases = [
        (command(silent, none, well), LISTS.to_owned()),
        (command(twice, none, well), LISTS.to_owned()),
        (unlisted, LISTS.to_owned()),
        (
            refusing(well),
            "`ordy sample nope`: the line is not refused, and `sample` states `unknown_name`."
                .to_owned(),
        ),
        (
            stating("ordy sample --nope"),
            format!("`ordy sample --nope`: {as_stated}"),
        ),
        (
            stating("sample nope"),
            "`sample nope`: the line is not a line of the program.".to_owned(),
        ),
        (
            stating("ordy describe nope"),
            "`ordy describe nope`: the line does not call `sample`.".to_owned(),
        ),
        (
            refusing(refuses_under_another_name),
            format!("`ordy sample nope`: {as_stated}"),
        ),
        (
            refusing(refuses_under_another_code),
            format!("`ordy sample nope`: {as_stated}"),
        ),
        (
            refusing(refuses_with_other_keys),
            format!("`ordy sample nope`: {as_stated}"),
        ),
        (
            refusing(refuses_with_undeclared_args),
            "`ordy sample nope`: the arguments or the line do not meet their schema.".to_owned(),
        ),
        (
            refusing(refuses_with_a_line_off_the_schema),
            "`ordy sample nope`: the arguments or the line do not meet their schema.".to_owned(),
        ),
    ];

    std::thread::scope(|scope| {
        for (planted, finding) in cases {
            scope.spawn(move || assert_eq!(refusals(&with(planted)), [finding]));
        }
    });
}

/// A leaf that does not list a reason which a line to it meets is found.
///
/// Scenario: `sample` is planted listing no reason and stating no line, so that it agrees with itself; then listing and stating the setting alone.
///
/// Expected behavior:
/// - the first is found three times: a line to it meets `unknown_option`, `invalid_setting` and `invalid_word`, and it lists none of them;
/// - the second is found twice, for `unknown_option` and `invalid_word`;
/// - the check of refusals, which compares a leaf with itself, finds neither.
#[test]
fn a_leaf_that_does_not_list_a_reason_which_a_line_to_it_meets_is_found() {
    let mut lists_nothing = leaf();
    lists_nothing.errors = Vec::new();
    let nothing = with(Command::new(lists_nothing, none, well));
    let mut lists_one = leaf();
    lists_one.errors = vec![Reason::InvalidSetting];
    let one = with(
        Command::new(lists_one, none, well)
            .refusing(Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy sample"),
    );

    assert_eq!(
        met(&nothing),
        [
            "`sample`: the line `ordy sample --nope` meets `unknown_option`, which the leaf does not list.",
            "`sample`: the line `ORDY_OUTPUT=loud ordy sample` meets `invalid_setting`, which the leaf does not list.",
            "`sample`: the line `ordy sample $'a\\xff'` meets `invalid_word`, which the leaf does not list.",
        ]
    );
    assert_eq!(
        met(&one),
        [
            "`sample`: the line `ordy sample --nope` meets `unknown_option`, which the leaf does not list.",
            "`sample`: the line `ordy sample $'a\\xff'` meets `invalid_word`, which the leaf does not list.",
        ]
    );
    assert_eq!(refusals(&nothing), Vec::<String>::new());
    assert_eq!(refusals(&one), Vec::<String>::new());
}

/// A next action that does not run as it is written, and an answer that carries none, are found by the check of next actions.
///
/// Scenario: `sample` is planted four times: its answer offers a command that names no leaf; one that holds a placeholder and would run all the same; one that sets a variable and would run all the same; and no next action at all.
///
/// Expected behavior:
/// - each of the first three is found once, as a next action that does not run as it is written;
/// - the fourth is found once, as an answer that carries no next action;
/// - nothing of the program's own leaves is found.
#[test]
fn a_next_action_that_does_not_run_as_it_is_written_is_found() {
    let written = |next: &str| {
        format!("`{next}`, a next action of `ordy sample`, does not run as it is written.")
    };
    let cases: [(Run, String); 4] = [
        (next_names_no_leaf, written("ordy nope")),
        (
            next_holds_a_placeholder,
            written("ordy describe --help <name>"),
        ),
        (
            next_sets_a_variable,
            written("ORDY_OUTPUT=human ordy describe"),
        ),
        (
            no_next,
            "`ordy sample`: the answer carries no next action.".to_owned(),
        ),
    ];

    for (run, finding) in cases {
        assert_eq!(next_actions(&with(command(leaf(), none, run))), [finding]);
    }
}

/// A leaf whose answer nests deeper than the format goes is found by the check of depths.
///
/// Scenario: `sample` is planted with a result of 70 lists, one inside the other, which with the line's own object nests 71 levels.
///
/// Expected behavior:
/// - the answer to its example is found, with its 71 levels and the bound of 64;
/// - nothing of the program's own leaves is found.
#[test]
fn a_leaf_whose_answer_nests_deeper_than_the_format_goes_is_found() {
    let mut any = leaf();
    any.result = Map::new();

    assert_eq!(
        depths(&with(command(any, none, deep))),
        ["`ordy sample`: the answer nests 71 levels, and a line holds 64."]
    );
}
