// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answer to a command line: its form, its stream, its exit, `--help`, and the setting that is not understood.

use std::ffi::OsStr;

use formats::{Code, Outcome, Reason};
use serde_json::json;

use crate::{Answered, Form, Stream, Tree, answer};

/// Returns the program's tree over an engine in memory that holds no folder.
fn program() -> crate::Tree {
    crate::tree(std::sync::Arc::new(::run::InMemory::new()))
}

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// Returns the answer of the program's tree to `line`, split at each space, under `setting`, for a program at [`AT`].
fn answered(line: &str, setting: Option<&str>) -> Answered {
    let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
    answer(&program(), &words, setting.map(OsStr::new), AT)
}

/// Returns the reason of `answered`, when it is a refusal of a reason that the registry holds.
fn reason(answered: &Answered) -> Option<Reason> {
    match answered.output().outcome() {
        Outcome::Refusal { refusal, .. } => refusal.known(),
        Outcome::Result { .. } => None,
    }
}

/// The one line is the form of every answer unless a person asks for the rendering, and it goes to standard output.
///
/// Scenario: `describe`, `describe nope` and `nope` are answered with no option and no setting.
///
/// Expected behavior:
/// - each answer has the form of the line, and its text is the output's line and one line feed;
/// - each goes to standard output, the refusals too;
/// - the exits are `0`, `3` and `2`.
#[test]
fn the_one_line_is_the_form_of_every_answer_and_goes_to_standard_output() {
    let exits: Vec<u8> = ["describe", "describe nope", "nope"]
        .iter()
        .map(|line| {
            let answered = answered(line, None);
            assert_eq!(answered.form(), Form::Json, "{line}");
            assert_eq!(answered.stream(), Stream::Output, "{line}");
            assert_eq!(answered.text(), format!("{}\n", answered.output().line()));
            answered.exit()
        })
        .collect();

    assert_eq!(exits, [0, 3, 2]);
}

/// A person asks for the rendering with the option or with the variable, and the option wins.
///
/// Scenario: `describe` is answered under each pair of the option, given or not, and the variable: unset, empty, `json` and `human`.
///
/// Expected behavior:
/// - with no option, the unset variable, the empty one and `json` give the line, and `human` the rendering;
/// - with `--human`, every one of them gives the rendering, `json` too;
/// - the output is the same in every case.
#[test]
fn a_person_asks_for_the_rendering_with_the_option_or_the_variable_and_the_option_wins() {
    let form = |line: &str, setting: Option<&str>| answered(line, setting).form();

    assert_eq!(form("describe", None), Form::Json);
    assert_eq!(form("describe", Some("")), Form::Json);
    assert_eq!(form("describe", Some("json")), Form::Json);
    assert_eq!(form("describe", Some("human")), Form::Human);
    for setting in [None, Some(""), Some("json"), Some("human")] {
        assert_eq!(form("describe --human", setting), Form::Human);
        assert_eq!(
            answered("describe --human", setting).output(),
            answered("describe", None).output()
        );
    }
}

/// The rendering of a result goes to standard output, that of a refusal to standard error, and the exit is the line's.
///
/// Scenario: `describe --human` and `describe nope --human` are answered.
///
/// Expected behavior:
/// - the result's rendering goes to standard output and exits `0`;
/// - the refusal's rendering goes to standard error and exits `3`, as its line does;
/// - each text is the rendering of the output, and no JSON line.
#[test]
fn the_rendering_of_a_refusal_goes_to_standard_error_and_the_exit_is_the_line_s() {
    let result = answered("describe --human", None);
    let refusal = answered("describe nope --human", None);

    assert_eq!((result.stream(), result.exit()), (Stream::Output, 0));
    assert_eq!((refusal.stream(), refusal.exit()), (Stream::Error, 3));
    assert!(result.text().starts_with("format_version: 1\nok: true\n"));
    assert!(refusal.text().starts_with("refused: "));
}

/// A value of the variable that is not understood is refused `invalid_setting`, with the option or without it.
///
/// Scenario: `describe describe` is answered under `ORDY_OUTPUT=loud`, with `--human` and without it.
///
/// Expected behavior:
/// - both are refused `invalid_setting` and exit `2`, the leaf does not run, and the line is exactly the one below: the arguments that the leaf read, the three declared keys, and no next action;
/// - without the option the answer is the line, and with it the rendering.
#[test]
fn a_value_of_the_variable_that_is_not_understood_is_refused_invalid_setting() {
    let plain = answered("describe describe", Some("loud"));
    let human = answered("describe describe --human", Some("loud"));

    assert_eq!(
        plain.output().line(),
        r#"{"format_version":1,"ok":false,"command":"ordy describe","args":{"name":"describe"},"error":{"code":"usage","reason":"invalid_setting","message":"A setting's value is not one that the setting takes.","details":{"setting":"ORDY_OUTPUT","value":"loud","expected":"`json` or `human`"}},"fix":"Set the setting to one of the values that `expected` gives, or unset it.","next_actions":[]}"#
    );
    assert_eq!(human.output(), plain.output());
    assert_eq!((plain.form(), plain.exit()), (Form::Json, 2));
    assert_eq!((human.form(), human.stream()), (Form::Human, Stream::Error));
}

/// A setting that is not understood is refused before the leaf's own refusal.
///
/// Scenario: `describe nope`, which the leaf would refuse `unknown_name`, is answered under `ORDY_OUTPUT=loud`.
///
/// Expected behavior:
/// - the line is exactly the one below: the refusal `invalid_setting`, with the arguments that the leaf read and no next action;
/// - the exit is `2`, the class of `usage`, and not the `3` of `unknown_name`.
#[test]
fn a_setting_that_is_not_understood_is_refused_before_the_leaf_s_own_refusal() {
    let both = answered("describe nope", Some("loud"));

    assert_eq!(
        both.output().line(),
        r#"{"format_version":1,"ok":false,"command":"ordy describe","args":{"name":"nope"},"error":{"code":"usage","reason":"invalid_setting","message":"A setting's value is not one that the setting takes.","details":{"setting":"ORDY_OUTPUT","value":"loud","expected":"`json` or `human`"}},"fix":"Set the setting to one of the values that `expected` gives, or unset it.","next_actions":[]}"#
    );
    assert_eq!(both.exit(), 2);
}

/// A long value of the variable is carried cut.
///
/// Scenario: `describe` is answered under a value of `ORDY_OUTPUT` that holds 300 characters.
///
/// Expected behavior:
/// - the refusal is `invalid_setting`;
/// - `details.value` holds the first 128 characters of the value and `…`.
#[test]
fn a_long_value_of_the_variable_is_carried_cut() {
    let long = "v".repeat(300);

    let refused = answered("describe", Some(&long));

    let Outcome::Refusal { refusal, .. } = refused.output().outcome() else {
        panic!("a value that is not understood is refused");
    };
    assert_eq!(refusal.known(), Some(Reason::InvalidSetting));
    assert_eq!(
        refusal.details()["value"],
        format!("{}…", "v".repeat(128)).as_str()
    );
}

/// A command line that the reader refuses is refused for the command line first, whatever the variable holds.
///
/// Scenario: `nope` and `describe --nope` are answered under `ORDY_OUTPUT=loud`, and `nope` under `ORDY_OUTPUT=human`.
///
/// Expected behavior:
/// - under `loud` the refusals are `unknown_command` and `unknown_option`, never `invalid_setting`, and each is answered with the line;
/// - under `human` the refusal of `nope` is rendered.
#[test]
fn a_line_that_the_reader_refuses_is_refused_for_the_line_first() {
    let command = answered("nope", Some("loud"));
    let option = answered("describe --nope", Some("loud"));

    assert_eq!(reason(&command), Some(Reason::UnknownCommand));
    assert_eq!(reason(&option), Some(Reason::UnknownOption));
    assert_eq!((command.form(), option.form()), (Form::Json, Form::Json));
    assert_eq!(answered("nope", Some("human")).form(), Form::Human);
}

/// A word of the command line that is not text is refused `invalid_word` by its place, before any word is read as a path.
///
/// Scenario: on the program's tree, three command lines are answered, each with the word whose bytes are `odd` and `0xff`, which is no UTF-8: `profile` and that word; that word alone; and `describe`, `--nope`, that word and `--human`.
///
/// Expected behavior:
/// - each is refused `invalid_word`, with the code `usage` and the exit `2`, and none `unknown_command` or `unknown_option`, which its text alone would meet;
/// - its `details.place` is `2`, `1` and `3`: the word's place, counted from 1;
/// - its line's `command` is `ordy profile`, `ordy` and `ordy describe`: the program's name and the leaf that the words before it name, if any; and it carries no `args`;
/// - its one next action lists the tree;
/// - the first two are answered with the line, and the third, whose `--human` is text, with the rendering;
/// - the word alone under `ORDY_OUTPUT=human` is answered with the rendering.
#[cfg(unix)]
#[test]
fn a_word_that_is_not_text_is_refused_invalid_word_by_its_place_before_any_path() {
    use std::os::unix::ffi::OsStrExt as _;
    let odd = OsStr::from_bytes(b"odd\xff");
    let lines: [Vec<&OsStr>; 3] = [
        vec![OsStr::new("profile"), odd],
        vec![odd],
        vec![
            OsStr::new("describe"),
            OsStr::new("--nope"),
            odd,
            OsStr::new("--human"),
        ],
    ];

    let refused: Vec<Answered> = lines
        .iter()
        .map(|line| answer(&program(), line, None, AT))
        .collect();

    let (mut places, mut commands) = (Vec::new(), Vec::new());
    for answered in &refused {
        let Outcome::Refusal { refusal, args } = answered.output().outcome() else {
            panic!("a word that is not text is refused");
        };
        assert_eq!(refusal.known(), Some(Reason::InvalidWord));
        assert_eq!((refusal.code(), answered.exit()), (Code::Usage, 2));
        places.push(refusal.details()["place"].clone());
        commands.push(answered.output().command().to_owned());
        assert_eq!(args, &None);
        let next: Vec<&str> = answered
            .output()
            .next_actions()
            .iter()
            .map(|next| next.command.as_str())
            .collect();
        assert_eq!(next, ["ordy describe"]);
    }
    assert_eq!(places, ["2", "1", "3"]);
    assert_eq!(commands, ["ordy profile", "ordy", "ordy describe"]);
    let forms: Vec<Form> = refused.iter().map(Answered::form).collect();
    assert_eq!(forms, [Form::Json, Form::Json, Form::Human]);
    let set = answer(&program(), &[odd], Some(OsStr::new("human")), AT);
    assert_eq!(set.form(), Form::Human);
}

/// A value of the variable that is not text is refused `invalid_setting`, its bytes that are no UTF-8 written as `\x` and two hexadecimal digits.
///
/// Scenario: `describe` is answered under `ORDY_OUTPUT` set to the bytes of `lo`, then `0xff`, then `ud`.
///
/// Expected behavior:
/// - the refusal is `invalid_setting`;
/// - its `details.value` is `lo\xffud`.
#[cfg(unix)]
#[test]
fn a_value_of_the_variable_that_is_not_text_is_refused_with_its_bytes_written() {
    use std::os::unix::ffi::OsStrExt as _;
    let words = ["describe"];

    let refused = answer(&program(), &words, Some(OsStr::from_bytes(b"lo\xffud")), AT);

    let Outcome::Refusal { refusal, .. } = refused.output().outcome() else {
        panic!("a value that is not text is refused");
    };
    assert_eq!(refusal.known(), Some(Reason::InvalidSetting));
    assert_eq!(refusal.details()["value"], "lo\\xffud");
}

/// Two values of the variable that differ are written apart: a backslash of the text as two, and a byte that is no UTF-8 as `\x` and two hexadecimal digits.
///
/// Scenario: `describe` is answered under `ORDY_OUTPUT` set to the text `lo\xffud`, which holds a backslash, and then to the bytes of `lo`, then `0xff`, then `ud`.
///
/// Expected behavior:
/// - each is refused `invalid_setting`;
/// - the first's `details.value` is `lo\\xffud`, and the second's `lo\xffud`.
#[cfg(unix)]
#[test]
fn two_values_of_the_variable_that_differ_are_written_apart() {
    use std::os::unix::ffi::OsStrExt as _;
    let words = ["describe"];

    let text = answer(&program(), &words, Some(OsStr::new("lo\\xffud")), AT);
    let bytes = answer(&program(), &words, Some(OsStr::from_bytes(b"lo\xffud")), AT);

    let mut values = Vec::new();
    for refused in [&text, &bytes] {
        let Outcome::Refusal { refusal, .. } = refused.output().outcome() else {
            panic!("a value that the variable does not take is refused");
        };
        assert_eq!(refusal.known(), Some(Reason::InvalidSetting));
        values.push(refusal.details()["value"].clone());
    }
    assert_eq!(values, ["lo\\\\xffud", "lo\\xffud"]);
}

/// `--help` returns the description of the command that the command line names, with the schema of its result by its name, and does not run it.
///
/// Scenario: `describe --help`, `describe nope --help` and `--help` are answered.
///
/// Expected behavior:
/// - `describe --help` is the answer to `describe describe`, but for the leaf's `result`, which is `{"$ref": "description.v1"}`, and for the next actions, which are `ordy describe describe` and the list of the tree;
/// - `describe nope --help` is that answer too: the leaf did not run, so `nope` is not refused;
/// - `--help` alone is the answer to `describe`: the tree.
#[test]
fn help_returns_the_description_of_the_command_that_the_line_names_and_does_not_run_it() {
    let helped = answered("describe --help", None);

    let mut expected = answered("describe describe", None).output().value();
    expected["result"]["leaf"]["result"] = json!({ "$ref": "description.v1" });
    let next = [Tree::describing("describe"), Tree::listing()];
    let next = next.map(|next| json!({ "command": next.command, "description": next.description }));
    expected["next_actions"] = json!(next);
    assert_eq!(helped.output().value(), expected);
    assert_eq!(answered("describe nope --help", None), helped);
    assert_eq!(answered("--help", None), answered("describe", None));
    assert_eq!(helped.exit(), 0);
}

/// A command line that gives `--version` returns the program's version, and no leaf runs.
///
/// Scenario: `--version`, `describe --version`, `describe nope --version` and `--help --version` are answered for a program at `1.2.3`.
///
/// Expected behavior:
/// - the text of the first is the line that the page gives: the program's name alone as its `command`, no argument, the version under `version`, and the list of the tree as its one next action;
/// - each of the others carries the same output: neither the leaf that the command line names nor `--help` is answered;
/// - each of the four exits `0`, in the form of the line, on standard output.
#[test]
fn version_returns_the_program_s_version_and_no_leaf_runs() {
    let version = answered("--version", None);

    assert_eq!(
        version.text(),
        "{\"format_version\":1,\"ok\":true,\"command\":\"ordy\",\"args\":{},\"result\":{\"version\":\"1.2.3\"},\"next_actions\":[{\"command\":\"ordy describe\",\"description\":\"List every leaf of the tree, and the options that every command takes.\"}]}\n"
    );
    for line in [
        "--version",
        "describe --version",
        "describe nope --version",
        "--help --version",
    ] {
        let answered = answered(line, None);

        assert_eq!(answered.output(), version.output(), "{line}");
        assert_eq!(
            (answered.exit(), answered.form(), answered.stream()),
            (0, Form::Json, Stream::Output),
            "{line}"
        );
    }
}

/// The version that `--version` returns is the one that the caller of `answer` gives.
///
/// Scenario: `--version` is answered on the program's tree for a program at `0.1.0`, and then for one at `0.2.0-rc.1`.
///
/// Expected behavior:
/// - the `version` of the first result is `0.1.0`;
/// - the `version` of the second is `0.2.0-rc.1`.
#[test]
fn the_version_returned_is_the_one_that_the_caller_gives() {
    let returned = |version: &str| {
        let answered = answer(&program(), &["--version".to_owned()], None, version);
        match answered.output().outcome() {
            Outcome::Result { result, .. } => result.get("version").cloned(),
            Outcome::Refusal { .. } => None,
        }
    };

    assert_eq!(returned("0.1.0"), Some("0.1.0".into()));
    assert_eq!(returned("0.2.0-rc.1"), Some("0.2.0-rc.1".into()));
}

/// A command line with `--version` that the reader or the setting refuses is refused first, and a person may ask for the version's rendering.
///
/// Scenario: `nope --version` and `describe --nope --version` are answered; then `--version` under `ORDY_OUTPUT=loud`; then `--version --human`.
///
/// Expected behavior:
/// - the first is refused `unknown_command`, the second `unknown_option`, the third `invalid_setting`;
/// - `--version --human` has the form of the rendering, goes to standard output and exits `0`;
/// - it carries the output of `--version`.
#[test]
fn a_line_with_version_that_is_refused_is_refused_first() {
    assert_eq!(
        reason(&answered("nope --version", None)),
        Some(Reason::UnknownCommand)
    );
    assert_eq!(
        reason(&answered("describe --nope --version", None)),
        Some(Reason::UnknownOption)
    );
    assert_eq!(
        reason(&answered("--version", Some("loud"))),
        Some(Reason::InvalidSetting)
    );
    let rendered = answered("--version --human", None);
    assert_eq!(
        (rendered.form(), rendered.stream(), rendered.exit()),
        (Form::Human, Stream::Output, 0)
    );
    assert_eq!(rendered.output(), answered("--version", None).output());
}
