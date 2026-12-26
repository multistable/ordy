// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering for a person: the fields it shows, and the characters it never sends; `check.rs`, a check's record in the native reading; `cut.rs`, the lists that a rendering cuts; `owed.rs`, a rule's owed breaches; `marked.rs`, a package of the standard library; `passed.rs`, the list of the projects passed over; `projects.rs`, the lines of the list by project; `questions.rs`, the answers of the questions; `rare.rs`, the lines that a profile of this version's own command rarely or never carries; `help.rs`, the page of a leaf's help; `refused.rs`, a refusal; `typical.rs`, what a profile says of a typical change.

use formats::{NextAction, Outcome, Output, Refusal};
use serde_json::{Map, json};

use crate::render;

mod check;
mod cut;
mod dropped;
mod help;
mod links;
mod made;
mod marked;
mod owed;
mod passed;
mod projects;
mod questions;
mod rare;
mod refused;
mod typical;

use made::{package, profile, singular, two_roots, unread};

/// The rendering shows each field of the line under its own name, in the line's order, and nothing else.
///
/// Scenario: a result with an argument, a field that holds two, and one next action, that no rendering of its own takes, is rendered.
///
/// Expected behavior:
/// - each field of the line stands on a line of its own, `name: value`, in the line's order;
/// - the fields of `args`, of `result` and of the field in it are indented under them, two spaces a level;
/// - each next action stands under a `-`, its two fields indented.
#[test]
fn the_rendering_shows_each_field_of_the_line_in_order_and_nothing_else() {
    let mut args = Map::new();
    args.insert("name".to_owned(), json!("nope"));
    let output = Output::new(
        "ordy describe",
        Outcome::Result {
            args,
            result: json!({ "found": { "path": "nope", "words": 1 }, "whole": true }),
        },
        vec![NextAction::new("ordy describe", "List every leaf.")],
    );

    assert_eq!(
        render(&output),
        "format_version: 1
ok: true
command: ordy describe
args:
  name: nope
result:
  found:
    path: nope
    words: 1
  whole: true
next_actions:
  -
    command: ordy describe
    description: List every leaf.
"
    );
}

/// An empty object and an empty list are rendered `none`, and a value that is not text as JSON writes it.
///
/// Scenario: a result with no argument and no next action, whose result holds a list of two numbers, `null` and `true`, is rendered.
///
/// Expected behavior:
/// - `args` and `next_actions` are each rendered `none`;
/// - each item of the list stands after a `-`, and `null` and `true` as those words.
#[test]
fn an_empty_object_and_an_empty_list_are_rendered_none() {
    let output = Output::new(
        "ordy describe",
        Outcome::Result {
            args: Map::new(),
            result: json!({ "counts": [1, 2], "missing": null, "whole": true }),
        },
        Vec::new(),
    );

    assert_eq!(
        render(&output),
        "format_version: 1
ok: true
command: ordy describe
args: none
result:
  counts:
    - 1
    - 2
  missing: null
  whole: true
next_actions: none
"
    );
}

/// The rendering writes as an escape every character that the line escapes, and every control character.
///
/// Scenario: a refusal echoes, one at a time, a name that holds each character from U+0000 to U+2100, which is every character that section 8 of the page names and many that it does not; each output is rendered, and written as its line.
///
/// Expected behavior:
/// - a character that the line does not carry raw is rendered as `\u` and its four lower-case hexadecimal digits;
/// - so is each single character and each end of each range that the page names: U+007F, U+009F, U+061C, U+200E, U+200F, U+2028, U+2029, U+202A, U+202E, U+2066 and U+2069;
/// - those are 79 characters: the 32 from U+0000 to U+001F, the 33 from U+007F to U+009F, and the 14 others that the page names;
/// - every other character is rendered as it is, a quotation mark and a backslash among them;
/// - the only control characters of a rendering are the line feeds that end its lines.
#[test]
fn the_rendering_writes_as_an_escape_every_character_that_the_line_escapes() {
    let named = [
        0x7f, 0x9f, 0x61c, 0x200e, 0x200f, 0x2028, 0x2029, 0x202a, 0x202e, 0x2066, 0x2069,
    ];
    let mut escaped = Vec::new();

    for code in 0..=0x2100_u32 {
        let character = char::from_u32(code).unwrap();
        let output = Output::new(
            "ordy describe",
            Outcome::Refusal {
                args: None,
                refusal: Refusal::unknown_name(&format!("a{character}b")),
            },
            Vec::new(),
        );

        let rendering = render(&output);

        let shown = if output.line().contains(character) {
            format!("  name: a{character}b\n")
        } else {
            escaped.push(code);
            format!("  name: a\\u{code:04x}b\n")
        };
        assert!(rendering.contains(&shown), "U+{code:04X}: {rendering}");
        let lines = rendering.lines().count();
        let controls = rendering.chars().filter(|c| c.is_control()).count();
        assert_eq!(controls, lines, "U+{code:04X}");
    }

    for code in named {
        assert!(escaped.contains(&code), "U+{code:04X}");
    }
    assert_eq!(escaped.len(), 32 + 33 + 14);
}

/// A key is rendered as a text is: a character that the line escapes is written as its escape.
///
/// Scenario: a result whose one argument has a key that holds an escape character and a bidirectional override is rendered.
///
/// Expected behavior:
/// - the key is rendered with each of the two characters as `\u` and four hexadecimal digits;
/// - neither character stands raw in the rendering.
#[test]
fn a_key_is_rendered_as_a_text_is() {
    let mut args = Map::new();
    args.insert("k\u{1b}\u{202e}".to_owned(), json!(1));
    let output = Output::new(
        "ordy describe",
        Outcome::Result {
            args,
            result: json!(null),
        },
        Vec::new(),
    );

    let rendering = render(&output);

    let expected = ["  k", "u001b", "u202e: 1\n"].join("\\");
    assert!(rendering.contains(&expected), "{rendering}");
    assert!(!rendering.contains(['\u{1b}', '\u{202e}']));
}

/// Returns the output of `ordy profile` whose result is `profile`, with the two next actions that the leaf offers.
fn profiled(profile: &formats::Profile) -> Output {
    Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: profile.value(),
        },
        vec![
            NextAction::new("ordy describe profile", "Describe `profile`."),
            NextAction::new("ordy describe", "List every leaf."),
        ],
    )
}

/// Returns the paths `<stem>00.py` to the one numbered `count` less one.
fn numbered(stem: &str, count: usize) -> Vec<String> {
    (0..count)
        .map(|number| format!("{stem}{number:02}.py"))
        .collect()
}

/// A profile is rendered as a few lines: the sizes first, then the files of the largest cycle, the cycles that only possible edges close, the roots and the projects passed over, what the statements name outside the graph, what was not read whole, what was left out, and the commands that may follow.
///
/// Scenario: the result of `ordy profile` for a graph of 1,100 source files and 104 test files, with 3 cycles whose largest holds 41 files and none that only possible edges close, read under `src`, stated by `pyproject.toml`, and `lib`, inferred, with `plugins`, stated by `pyproject.toml`, dropped, and `lib/pyproject.toml` passed over for its invalid file, `no TOML`; 300 statements into `requests` by 200 and `yaml` by 100, and 2,057 statements writing 2,500 missing imports; 12 files not admitted, one file capped, and 3 links left out, is rendered with its two next actions.
///
/// Expected behavior:
/// - the rendering is exactly the text below;
/// - its first line gives the files with a comma between each three digits, the cycles at import and the size of the largest;
/// - the largest cycle shows its first 10 files and that 31 more are in it, and the files not admitted their first 10 and that 2 more are;
/// - the roots stand in their order, each with how it was found, then the root dropped, with the file that states it and why, the project passed over with why, and each of the two projects on a line with its own roots;
/// - the imports' line counts the statements, the packages and the names, and the packages stand the most named first;
/// - the line of what was left out counts 3 links, no nested tree and no file whose path is no text, and names none;
/// - the line before the next actions says that the files were read as they stand, and that `ordy 1.2.3` wrote the profile;
/// - the next actions stand last, the first after `try`.
#[test]
fn a_profile_is_rendered_as_a_few_lines_with_the_sizes_first() {
    let mut unread = unread(&numbered("n", 12), &numbered("k", 1));
    unread.left_out.links = made::outside(&numbered("l", 3));
    let mut held = profile((1_100, 104), 3, &numbered("c", 41), unread);
    held.roots = two_roots();
    held.imports = formats::Imports {
        external: formats::External {
            statements: 300,
            standard_library: made::none_of_the_library(),
            packages: formats::Bounded::of(vec![package("requests", 200), package("yaml", 100)]),
        },
        missing: formats::Missing {
            statements: 2_057,
            names: 2_500,
        },
        several: formats::Several { names: 0 },
    };
    let output = profiled(&held);

    assert_eq!(
        render(&output),
        "1,204 files, 3 cycles at import, the largest of 41 files
  1,100 source files, 104 test files, 0 at paths through links
  the largest cycle:
    c00.py
    c01.py
    c02.py
    c03.py
    c04.py
    c05.py
    c06.py
    c07.py
    c08.py
    c09.py
    … and 31 more
  no cycle that only possible edges close
  roots:
    src, stated by pyproject.toml
    lib, inferred
  dropped:
    plugins, stated by pyproject.toml, holds no file of the codebase
  passed over:
    lib/pyproject.toml, invalid: no TOML
  projects: 2
    pyproject.toml: src, stated; dropped plugins
    lib/pyproject.toml: lib, inferred; passed over, invalid: no TOML
  imports: 300 statements into 2 external packages, 0 of the standard library named by 0 statements, 2,057 statements writing 2,500 missing imports, 0 module names that several files bear
  external packages:
    requests, 200 statements
    yaml, 100 statements
  not read whole: 12 files not admitted, 1 file capped
  not admitted:
    n00.py
    n01.py
    n02.py
    n03.py
    n04.py
    n05.py
    n06.py
    n07.py
    n08.py
    n09.py
    … and 2 more
  capped:
    k00.py
  left out: 3 links, 0 nested trees, 0 environments, 0 files whose path is no text
  links left out:
    l00.py, leads outside the tree
    l01.py, leads outside the tree
    l02.py, leads outside the tree
  read from the files as they stand, by ordy 1.2.3
try   ordy describe profile
      ordy describe
"
    );
}

/// A profile with no cycle, with one cycle and with one file of each kind says each in the singular, and names no list that is empty.
///
/// Scenario: two results of `ordy profile` are rendered with no next action: a graph of one source file and one test file with no cycle, the top's project passed over for a form that is not read, one statement into the one package `requests` and one statement writing one missing import, and one link, one nested tree and one file whose path is no text left out; and a graph of 2 source files, read at the revision `3f3e5f9`, with one cycle of 2 files and nothing else.
///
/// Expected behavior:
/// - the first is exactly the text below it: `no cycle at import`, `1 source file, 1 test file`, the project passed over, with its line by project, `1 statement into 1 external package, 0 of the standard library named by 0 statements, 1 statement writing 1 missing import` with the package, `1 link, 1 nested tree, 1 file whose path is no text`, and no other list;
/// - the second is exactly the text below it: `1 cycle at import, of 2 files`, with its two files, no project passed over, the top's project, which holds no file, on its line, and no package named, read from the revision `3f3e5f9`.
#[test]
fn a_profile_with_no_cycle_or_with_one_says_each_in_the_singular() {
    let mut one_of_each = unread(&[], &[]);
    one_of_each.left_out = formats::LeftOut {
        links: made::outside(&["venv".to_owned()]),
        nested: formats::Listed::of(&["vendor".to_owned()]),
        environments: formats::Listed::of(&[".venv".to_owned()]),
        not_text: formats::Listed::of(&["odd\\xff.py".to_owned()]),
    };
    let none = Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: singular(profile((1, 1), 0, &[], one_of_each)).value(),
        },
        Vec::new(),
    );
    let mut fixed = profile((2, 0), 1, &numbered("c", 2), unread(&[], &[]));
    fixed.revision = formats::Revision::Fixed {
        id: "3f3e5f9".to_owned(),
    };
    let one = Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: fixed.value(),
        },
        Vec::new(),
    );

    assert_eq!(
        render(&none),
        "2 files, no cycle at import
  1 source file, 1 test file, 0 at paths through links
  no cycle that only possible edges close
  roots:
    ., inferred
  passed over:
    pyproject.toml, a form that is not read: `setup.py` stands beside the file
  projects: 1
    pyproject.toml: ., inferred; passed over, a form that is not read: `setup.py` stands beside the file
  imports: 1 statement into 1 external package, 0 of the standard library named by 0 statements, 1 statement writing 1 missing import, 0 module names that several files bear
  external packages:
    requests, 1 statement
  not read whole: 0 files not admitted, 0 files capped
  left out: 1 link, 1 nested tree, 1 environment, 1 file whose path is no text
  links left out:
    venv, leads outside the tree
  read from the files as they stand, by ordy 1.2.3
"
    );
    assert_eq!(
        render(&one),
        "2 files, 1 cycle at import, of 2 files
  2 source files, 0 test files, 0 at paths through links
  the largest cycle:
    c00.py
    c01.py
  no cycle that only possible edges close
  roots:
    ., inferred
  projects: 1
    (the top, no pyproject.toml): ., inferred
  imports: 0 statements into 0 external packages, 0 of the standard library named by 0 statements, 0 statements writing 0 missing imports, 0 module names that several files bear
  not read whole: 0 files not admitted, 0 files capped
  left out: 0 links, 0 nested trees, 0 environments, 0 files whose path is no text
  read from the revision 3f3e5f9, by ordy 1.2.3
"
    );
}

/// The rendering of a profile writes the control characters of a path, of a revision's id and of the producer as their escapes.
///
/// Scenario: the result of `ordy profile` whose one file not admitted has a path that holds an escape character and a bidirectional override, whose revision's id holds an escape character, and whose producer's version holds one too, is rendered.
///
/// Expected behavior:
/// - the path is shown with each of the two characters as `\u` and four hexadecimal digits;
/// - the revision's id and the producer are shown with the escape character as `\u001b`;
/// - neither character stands raw in the rendering.
#[test]
fn the_rendering_of_a_profile_writes_a_path_s_control_characters_as_their_escapes() {
    let hostile = ["a\u{1b}[2J\u{202e}b.py".to_owned()];
    let mut steering = profile((1, 0), 0, &[], unread(&hostile, &[]));
    steering.revision = formats::Revision::Fixed {
        id: "r\u{1b}1".to_owned(),
    };
    steering.producer = "ordy 1.2\u{1b}3".to_owned();
    let output = profiled(&steering);

    let rendering = render(&output);

    let expected = ["    a", "u001b[2J", "u202eb.py\n"].join("\\");
    assert!(rendering.contains(&expected), "{rendering}");
    let read = [
        "  read from the revision r",
        "u001b1, by ordy 1.2",
        "u001b3\n",
    ]
    .join("\\");
    assert!(rendering.contains(&read), "{rendering}");
    assert!(!rendering.contains(['\u{1b}', '\u{202e}']));
}

/// A result that does not read as a profile is rendered field by field, whatever command it is of.
///
/// Scenario: a result of `ordy profile` whose profile states the version `3`, and a refusal of `ordy profile`, are rendered.
///
/// Expected behavior:
/// - the result is rendered as its fields, opening with the line's own `format_version` and `ok`, and showing the profile's `format_version: 3` under `result`;
/// - the refusal is rendered as a refusal of any command is, by what happened.
#[test]
fn a_result_that_does_not_read_as_a_profile_is_rendered_field_by_field() {
    let mut later = profile((1, 0), 0, &[], unread(&[], &[])).value();
    later["format_version"] = json!(3);
    let result = Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: later,
        },
        Vec::new(),
    );
    let refusal = Output::new(
        "ordy profile",
        Outcome::Refusal {
            args: None,
            refusal: Refusal::unknown_folder("nope"),
        },
        Vec::new(),
    );

    assert!(render(&result).starts_with(
        "format_version: 1\nok: true\ncommand: ordy profile\nargs: none\nresult:\n  format_version: 3\n"
    ));
    assert!(render(&refusal).starts_with(
        "refused: The path that was asked about names no folder.\n  folder: nope\n  fix: "
    ));
}

/// The files that the rendering leaves out are counted from the list's size, and not from the files that the line names.
///
/// Scenario: the result of `ordy profile` whose one cycle holds 1,150 files, of which the line names the first 100, is rendered.
///
/// Expected behavior:
/// - the first line says `1 cycle at import, of 1,150 files`;
/// - the rendering shows the cycle's first 10 files, the tenth `c09.py`, and then `… and 1,140 more`.
#[test]
fn the_files_that_the_rendering_leaves_out_are_counted_from_the_list_s_size() {
    let output = profiled(&profile(
        (1_150, 0),
        1,
        &numbered("c", 1_150),
        unread(&[], &[]),
    ));

    let rendering = render(&output);

    assert!(
        rendering.starts_with("1,150 files, 1 cycle at import, of 1,150 files\n"),
        "{rendering}"
    );
    assert!(
        rendering.contains(
            "    c09.py\n    … and 1,140 more\n  no cycle that only possible edges close\n"
        ),
        "{rendering}"
    );
}

/// What was not read is counted from each list's total, and the cycles from their count, whatever the line names.
///
/// Scenario: two results of `ordy profile` are rendered: a graph of 200 source files with 150 files not admitted, of which the line names the first 100; and a graph of 10 source files with 5 cycles whose largest holds 2 files.
///
/// Expected behavior:
/// - the first says `150 files not admitted`, shows the first 10 and then `… and 140 more`;
/// - the second says `5 cycles at import, the largest of 2 files`: more cycles than the largest holds files.
#[test]
fn what_was_not_read_is_counted_from_each_list_s_total_and_the_cycles_from_their_count() {
    let unread_many = profiled(&profile((200, 0), 0, &[], unread(&numbered("n", 150), &[])));
    let cycles_many = profiled(&profile((10, 0), 5, &numbered("c", 2), unread(&[], &[])));

    let first = render(&unread_many);
    let second = render(&cycles_many);

    assert!(
        first.contains("  not read whole: 150 files not admitted, 0 files capped\n"),
        "{first}"
    );
    assert!(
        first.contains("    n09.py\n    … and 140 more\n"),
        "{first}"
    );
    assert!(
        second.starts_with("10 files, 5 cycles at import, the largest of 2 files\n"),
        "{second}"
    );
}
