// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `profile`: what it declares, the graph that its words ask of, the line of its result and of its refusal, and its place in what `describe` returns.

use std::ffi::OsStr;
use std::sync::Arc;

use ::run::{Cycle, Files, InMemory, Profile, Unanswered, Unread};
use serde_json::json;

use crate::{Answered, Form, Stream, Tree, answer, tree};

mod cut;
mod leaf;

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// Returns `names` as owned paths.
fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns a profile of `source` source files and nothing else, so that the folder a line asked of is told by the count.
fn of(source: u64) -> Profile {
    Profile::working(
        [0; 32],
        Files {
            source,
            test: 0,
            through_links: 0,
        },
        Vec::new(),
        Unread::default(),
    )
}

/// Returns the profile that the stand-in holds for the current folder: 6 source files and 1 test file, a cycle of three files and one of two, and one file not admitted.
fn counted() -> Profile {
    let cycles = vec![
        Cycle::of(paths(&["w.py", "x.py"])).unwrap(),
        Cycle::of(paths(&[
            "billing/totals.py",
            "billing/invoice.py",
            "billing/ledger.py",
        ]))
        .unwrap(),
    ];
    let unread = Unread::new(paths(&["legacy/old.py"]), Vec::new());
    Profile::working(
        [0; 32],
        Files {
            source: 6,
            test: 1,
            through_links: 0,
        },
        cycles,
        unread,
    )
}

/// Returns the program's tree over a stand-in that holds the current folder, `src`, `my project`, ` src ` with a space before and after, and a folder whose path is 300 times `d`; and that says that `inside` lies inside the repository whose top is `/work/shop`, `spaced` inside the one whose top is `/work/my shop`, `long` inside one whose top is `/` and 200 times `a`, each top resolved, and `unresolved` inside the one whose top is `/work/link`, which the system could not resolve.
fn planted() -> Tree {
    let inside = |top: &str| Unanswered::InsideRepository {
        folder: "/work".to_owned(),
        top: top.to_owned(),
        resolved: true,
    };
    let engine = InMemory::new()
        .with_profile(".", counted())
        .with_profile("src", of(2))
        .with_profile("my project", of(3))
        .with_profile(" src ", of(5))
        .with_profile("d".repeat(300), of(4))
        .with_unanswered("inside", inside("/work/shop"))
        .with_unanswered("spaced", inside("/work/my shop"))
        .with_unanswered("long", inside(&format!("/{}", "a".repeat(200))))
        .with_unanswered(
            "unresolved",
            Unanswered::InsideRepository {
                folder: "/work".to_owned(),
                top: "/work/link".to_owned(),
                resolved: false,
            },
        );
    tree(Arc::new(engine))
}

/// Returns the answer of the planted tree to `words`, under `setting`, for a program at [`AT`].
fn answered(words: &[&str], setting: Option<&str>) -> Answered {
    let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
    answer(&planted(), &words, setting.map(OsStr::new), AT)
}

/// With no word the leaf asks of the current folder, and its line carries the profile with no argument.
///
/// Scenario: `profile` is answered, for a program at `1.2.3`, on the planted tree, whose stand-in holds for the current folder a profile of the files as they stand: 6 source files and 1 test file, two cycles, and one file not admitted.
///
/// Expected behavior:
/// - the line is exactly the one below: `args` is `{}`, `result` is the profile of the current folder, whose producer is `ordy 1.2.3`, the program's name and the version that was given, and whose revision is `working`, and the next actions describe `profile` and then list the tree;
/// - the exit is `0`, and the line goes to standard output.
#[test]
fn with_no_word_the_leaf_asks_of_the_current_folder_and_its_line_carries_the_profile() {
    let here = answered(&["profile"], None);

    assert_eq!(
        here.output().line(),
        r#"{"format_version":1,"ok":true,"command":"ordy profile","args":{},"result":{"format_version":2,"producer":"ordy 1.2.3","revision":{"working":{}},"digest":"0000000000000000000000000000000000000000000000000000000000000000","files":{"source":6,"test":1,"through_links":0},"roots":{"used":{"count":0,"total":0,"truncated":false,"roots":[]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]},"passed_over":{"count":0,"total":0,"truncated":false,"projects":[]},"by_project":{"count":0,"total":0,"truncated":false,"projects":[]}},"imports":{"external":{"statements":0,"packages":{"count":0,"total":0,"truncated":false,"names":[]},"standard_library":{"packages":0,"statements":0}},"missing":{"statements":0,"names":0},"several":{"names":0}},"cycles":{"when":"at-import","count":2,"largest":{"count":3,"total":3,"truncated":false,"files":["billing/invoice.py","billing/ledger.py","billing/totals.py"]},"possible":{"count":0}},"unread":{"not_admitted":{"count":1,"total":1,"truncated":false,"files":["legacy/old.py"]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"links":{"count":0,"total":0,"truncated":false,"links":[]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"environments":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}},"cut_at_bound":false},"unresolved":{"count":0,"total":0,"truncated":false,"calls":[]}},"next_actions":[{"command":"ordy describe profile","description":"Describe `profile`: its template, its parameters and its refusals."},{"command":"ordy describe","description":"List every leaf of the tree, and the options that every command takes."}]}"#
    );
    assert_eq!((here.exit(), here.stream()), (0, Stream::Output));
}

/// The words after the path, joined by one space, name the folder that is asked of.
///
/// Scenario: `profile src` and `profile my project` are answered on the planted tree, whose stand-in holds a profile of 2 source files for `src` and one of 3 for `my project`.
///
/// Expected behavior:
/// - the first carries `folder` as `src`, and the profile of 2 source files;
/// - the second carries `folder` as `my project`, and the profile of 3.
#[test]
fn the_words_after_the_path_joined_by_one_space_name_the_folder() {
    let one = answered(&["profile", "src"], None).output().value();
    let two = answered(&["profile", "my", "project"], None)
        .output()
        .value();

    assert_eq!(one["args"], json!({ "folder": "src" }));
    assert_eq!(one["result"]["files"]["source"], 2);
    assert_eq!(two["args"], json!({ "folder": "my project" }));
    assert_eq!(two["result"]["files"]["source"], 3);
}

/// A folder that is named is carried as it was given, the current one too, and a space at either end of it is kept.
///
/// Scenario: `profile .` and `profile` with the one word ` src `, a space before and after, are answered on the planted tree, whose stand-in holds a profile of 6 source files for the current folder, one of 2 for `src` and one of 5 for ` src `.
///
/// Expected behavior:
/// - `profile .` carries `folder` as `.`, where `profile` alone carries no argument, and answers with the profile of the current folder;
/// - the folder with its two spaces is carried with both, and answers with the profile of 5 source files, not the one of `src`.
#[test]
fn a_folder_that_is_named_is_carried_as_it_was_given_the_current_one_too() {
    let here = answered(&["profile", "."], None).output().value();
    let spaced = answered(&["profile", " src "], None).output().value();

    assert_eq!(here["args"], json!({ "folder": "." }));
    assert_eq!(here["result"]["files"]["source"], 6);
    assert_eq!(spaced["args"], json!({ "folder": " src " }));
    assert_eq!(spaced["result"]["files"]["source"], 5);
}

/// A folder whose path is longer than an output carries is asked of whole, and carried cut.
///
/// Scenario: `profile` is answered with a path of 300 characters, for which the stand-in holds a profile of 4 source files, and then with a path of 301 characters, which it does not hold.
///
/// Expected behavior:
/// - the first is a result, the profile of 4 source files, whose `folder` is the first 128 characters of the path and `…`;
/// - the second is refused `unknown_folder`, and both `args.folder` and `details.folder` are the first 128 characters and `…`.
#[test]
fn a_folder_whose_path_is_longer_than_an_output_carries_is_asked_of_whole_and_carried_cut() {
    let cut = format!("{}…", "d".repeat(128));

    let held = answered(&["profile", &"d".repeat(300)], None)
        .output()
        .value();
    let missing = answered(&["profile", &"d".repeat(301)], None)
        .output()
        .value();

    assert_eq!(held["result"]["files"]["source"], 4);
    assert_eq!(held["args"]["folder"], cut.as_str());
    assert_eq!(missing["error"]["reason"], "unknown_folder");
    assert_eq!(missing["args"]["folder"], cut.as_str());
    assert_eq!(missing["error"]["details"]["folder"], cut.as_str());
}

/// A folder that is not there is refused `unknown_folder`, and the exit is `3`.
///
/// Scenario: `profile nope` is answered on the planted tree, whose stand-in holds no folder `nope`.
///
/// Expected behavior:
/// - the line is exactly the one below: the refusal `unknown_folder` under the code `not_found`, with the folder in `args` and in `details`, and the next actions describe `profile` and then list the tree;
/// - the exit is `3`, the class of `not_found`.
#[test]
fn a_folder_that_is_not_there_is_refused_unknown_folder_and_the_exit_is_3() {
    let refused = answered(&["profile", "nope"], None);

    assert_eq!(
        refused.output().line(),
        r#"{"format_version":1,"ok":false,"command":"ordy profile","args":{"folder":"nope"},"error":{"code":"not_found","reason":"unknown_folder","message":"The path that was asked about names no folder.","details":{"folder":"nope"}},"fix":"Give the path of a folder that is there, or give none to ask about the current folder.","next_actions":[{"command":"ordy describe profile","description":"Describe `profile`: its template, its parameters and its refusals."},{"command":"ordy describe","description":"List every leaf of the tree, and the options that every command takes."}]}"#
    );
    assert_eq!(refused.exit(), 3);
}

/// A setting that is not understood is refused before the leaf asks anything.
///
/// Scenario: `profile nope`, which the leaf would refuse `unknown_folder`, is answered under `ORDY_OUTPUT=loud`.
///
/// Expected behavior:
/// - the refusal is `invalid_setting`, with the arguments that the leaf read and no next action;
/// - the exit is `2`, the class of `usage`, and not the `3` of `unknown_folder`.
#[test]
fn a_setting_that_is_not_understood_is_refused_before_the_leaf_asks_anything() {
    let both = answered(&["profile", "nope"], Some("loud"));
    let line = both.output().value();

    assert_eq!(line["error"]["reason"], "invalid_setting");
    assert_eq!(line["args"], json!({ "folder": "nope" }));
    assert_eq!(line["next_actions"], json!([]));
    assert_eq!(both.exit(), 2);
}

/// With `--human` the result is rendered as the few lines of a profile on standard output, and the refusal as what happened and what to do on standard error.
///
/// Scenario: `profile --human` and `profile nope --human` are answered on the planted tree.
///
/// Expected behavior:
/// - the result's rendering is exactly the text below, on standard output, with exit `0`;
/// - the refusal's rendering opens with its message and the folder, on standard error, with exit `3`.
#[test]
fn with_human_the_result_is_rendered_as_the_few_lines_of_a_profile() {
    let result = answered(&["profile", "--human"], None);
    let refusal = answered(&["profile", "nope", "--human"], None);

    assert_eq!(
        result.text(),
        "7 files, 2 cycles at import, the largest of 3 files
  6 source files, 1 test file, 0 at paths through links
  the largest cycle:
    billing/invoice.py
    billing/ledger.py
    billing/totals.py
  no cycle that only possible edges close
  roots: none
  imports: 0 statements into 0 external packages, 0 of the standard library named by 0 statements, 0 statements writing 0 missing imports, 0 module names that several files bear
  not read whole: 1 file not admitted, 0 files capped
  not admitted:
    legacy/old.py
  left out: 0 links, 0 nested trees, 0 environments, 0 files whose path is no text
  read from the files as they stand, by ordy 1.2.3
try   ordy describe profile
      ordy describe
"
    );
    assert_eq!(
        (result.form(), result.stream(), result.exit()),
        (Form::Human, Stream::Output, 0)
    );
    assert!(refusal.text().starts_with(
        "refused: The path that was asked about names no folder.\n  folder: nope\n  fix: "
    ));
    assert_eq!((refusal.stream(), refusal.exit()), (Stream::Error, 3));
}

/// On a tree that holds the leaf, `describe` lists `profile`, and `profile --help` returns its description and does not run it.
///
/// Scenario: `describe`, `describe profile` and `profile nope --help` are answered on the planted tree.
///
/// Expected behavior:
/// - the tree's leaves are `check`, `impact`, `init`, `why`, `reach`, `dependents`, `query`, `profile`, `rules migrate`, `rules freeze` and `describe`, `profile` with the leaf's description;
/// - `describe profile` returns the leaf under `leaf`, with the path `profile`;
/// - `profile nope --help` returns the same leaf, its `result` by the name `profile.v2`, under the command `ordy describe`, a result with exit `0`: the folder is not asked of.
#[test]
fn on_a_tree_that_holds_the_leaf_describe_lists_profile_and_help_returns_its_description() {
    let listed = answered(&["describe"], None).output().value();
    let described = answered(&["describe", "profile"], None).output().value();
    let helped = answered(&["profile", "nope", "--help"], None);

    assert_eq!(
        listed["result"]["tree"]["leaves"],
        json!([
            { "path": "check", "description": "Check a change against the default rules and the declared ones, on the graph of its head and of its base, and exit 4 where a held rule has a new certain breach; or, with `--compat`, check import-linter's contracts as import-linter judges them. The default rules, `ordy/no-cycle-at-import` and `ordy/no-missing-import`, hold beside the rules that the repository declares, and where it declares none; `decline` in the configuration turns one off." },
            { "path": "impact", "description": "Decide which tests a change owes, each with the chain that says why, which files pull the most tests, and which changed files no test reaches: narrowed to those tests where nothing changed, or where a fresh recording of a run explains every path that the change touches, else every test, with each ground; and write the decision and the tests to run where `--out` asks." },
            { "path": "init", "description": "Write the first rules of a repository that declares nothing: a unit for each folder and module of the first level of its package tree that holds two or more, each closed, with `reads` and `publishes` as wide as its import statements need today, so that their rules are kept, and a new import statement by which a source file of one names a file of another that the one does not read, or that the other does not publish, is a new breach. No file is written over, and nothing is written where a configuration declares something." },
            { "path": "why", "description": "Prove whether one set of files can load another: the shortest chain of imports from the first set to the second, certain where certain edges make it, each hop with its hop word, its mechanism and its line where its edge keeps one; or no chain, where none joins them." },
            { "path": "reach", "description": "List what a set of files can load, each file and external package certain where the lenient reading of the answer's selector names it too and possible otherwise, with how many unresolved calls in those files could load more." },
            { "path": "dependents", "description": "List what can load a set of files or external packages, each file certain where the lenient reading of the answer's selector names it too and possible otherwise, with how many unresolved calls in other files could load it too." },
            { "path": "query", "description": "List every file and external package that a selector names, each certain where the selector's lenient reading names it too and possible otherwise, so that a set can be seen before a rule or a question is given it." },
            { "path": "profile", "description": "Count what the graph of a folder's files holds, as they stand or at a revision of its history: its files of each kind, the roots it was read under, what its statements name outside it, its cycles at import, and what was not read whole; with `--cut` and `--to`, a typical change without the imports from the first set to the second; with `--snapshot`, write the graph to a file as well." },
            { "path": "rules migrate", "description": "Write import-linter's contracts as ordy's rules, each as the rules that keep its verdict, in the configuration at the top where it declares nothing and in a local file beside the folders that a rule judges, with each ignored import as an exception or an accept; and say what was not written as it stood, all of it in the file that `--out` names. No file is written over, and nothing is written where a configuration declares something." },
            { "path": "rules freeze", "description": "Write the declared rules as import-linter's contracts, one flat file in its INI form, at the path that `--out` names: on what `ordy rules migrate` writes, the contracts that it read; on other rules, each that has a flat form, written as a contract; and say each rule left out, widened or narrowed, with why. Some differences are not said, and import-linter may refuse the file, so check it with `lint-imports`. The program's default rules, `decline` and `[impact]` are not frozen. No file is written over." },
            { "path": "describe", "description": "Describe the command tree or one command of it." },
        ])
    );
    assert_eq!(described["result"]["leaf"]["path"], "profile");
    assert_eq!(helped.output().value()["command"], "ordy describe");
    let mut by_name = described["result"].clone();
    by_name["leaf"]["result"] = json!({ "$ref": "profile.v2" });
    assert_eq!(helped.output().value()["result"], by_name);
    assert_eq!(helped.exit(), 0);
}

/// After a folder inside a repository, the next actions ask the profile of the repository's top first, where the system resolved the top and a command line can carry it as it is written.
///
/// Scenario: `profile` is answered for `inside`, which the stand-in says lies inside the repository whose top is `/work/shop`; for `spaced`, inside the one whose top is `/work/my shop`; for `long`, inside one whose top is longer than a line carries whole; and for `unresolved`, inside the one whose top is `/work/link`, which the system could not resolve.
///
/// Expected behavior:
/// - the first is refused `inside_repository`, and its next actions are `ordy profile /work/shop`, the description of `profile`, and the list of every leaf;
/// - the others are refused `inside_repository`, and their next actions are the description of `profile` and the list of every leaf alone, since neither a space in the top nor a top cut short can be carried as it is written, and a top that the system could not resolve may hold the caller's words.
#[test]
fn after_a_folder_inside_a_repository_the_next_actions_ask_the_profile_of_its_top_first() {
    let commands = |answered: &Answered| -> Vec<String> {
        answered
            .output()
            .next_actions()
            .iter()
            .map(|next| next.command.clone())
            .collect()
    };

    let inside = answered(&["profile", "inside"], None);
    let spaced = answered(&["profile", "spaced"], None);
    let long = answered(&["profile", "long"], None);
    let unresolved = answered(&["profile", "unresolved"], None);

    for refused in [&inside, &spaced, &long, &unresolved] {
        assert!(refused.text().contains(r#""reason":"inside_repository""#));
    }
    assert_eq!(
        commands(&inside),
        [
            "ordy profile /work/shop",
            "ordy describe profile",
            "ordy describe"
        ]
    );
    for refused in [&spaced, &long, &unresolved] {
        assert_eq!(
            commands(refused),
            ["ordy describe profile", "ordy describe"]
        );
    }
}

/// Returns the tops that a command line can carry as written: of ASCII letters and digits; with each of `.`, `_` and `-`; with `-` past the start of a part; and `/` and 127 letters, 128 characters, which a line carries whole.
fn carried_tops() -> Vec<String> {
    let mut tops: Vec<String> = [
        "/work/Shop09",
        "/work/a.b",
        "/work/a_b",
        "/work/a-b",
        "/work/a-",
    ]
    .map(str::to_owned)
    .to_vec();
    tops.push(format!("/{}", "a".repeat(127)));
    tops
}

/// Returns the tops that a command line cannot carry as written: the empty text; a letter and a digit that are not ASCII; `$(b)` and `~b`; each with a part that opens with `-`, the last before its last part; a space and each mark of a shell or of a path, each between `a` and `b`; and `/` and 128 letters, and `/` and 200, which a line carries cut.
fn other_tops() -> Vec<String> {
    let mut tops: Vec<String> = [
        "",
        "/work/é",
        "/work/٣",
        "/work/$(b)",
        "/work/~b",
        "/work/-b",
        "-b",
        "/work/--b",
        "/work/-",
        "/work/-x/shop",
    ]
    .map(str::to_owned)
    .to_vec();
    let marks = [
        " ", ";", "|", "&", "'", "\"", "`", "*", "\\", ">", "\n", "\t", "\r", "\0", "<", "#", "!",
        "?", "[", "{", "=", ":", "+", "@", "%", "^", ",",
    ];
    tops.extend(marks.iter().map(|mark| format!("/work/a{mark}b")));
    tops.push(format!("/{}", "a".repeat(128)));
    tops.push(format!("/{}", "a".repeat(200)));
    tops
}

/// After `inside_repository`, the profile of the top is offered exactly where the top is written whole, of letters and digits of ASCII, `/`, `.`, `_` and `-` alone, with no part that opens with `-`: each clause of the statement, member by member.
///
/// Scenario: a stand-in says, of one folder for each top, that it lies inside the repository whose top that is, each top resolved. The tops that a command line can carry as written: `/work/Shop09`, of ASCII letters and digits; `/work/a.b`, `/work/a_b` and `/work/a-b`, each with one of the three marks; `/work/a-`, whose part holds `-` past its start; and `/` and 127 letters, 128 characters, which a line carries whole. The others: the empty text; `/work/é` and `/work/٣`, a letter and a digit that are not ASCII; `/work/a b`, a space; marks of a shell or of a path, each between `a` and `b`: `;`, `|`, `&`, `'`, `"`, a backtick, `*`, `\`, `>`, a line feed, a tab, a carriage return, a NUL, `<`, `#`, `!`, `?`, `[`, `{`, `=`, `:`, `+`, `@`, `%`, `^` and a comma, with `/work/$(b)` and `/work/~b`; `/work/-b`, `-b`, `/work/--b`, `/work/-` and `/work/-x/shop`, each with a part that opens with `-`, the last before its last part; and `/` and 128 letters, and `/` and 200, which a line carries cut, with `…`. `profile` is answered for each folder.
///
/// Expected behavior:
/// - each is refused `inside_repository`;
/// - the next actions of each top that a command line can carry are `ordy profile` and the top, then the description of `profile` and the list of every leaf;
/// - the next actions of each other top are the description of `profile` and the list of every leaf alone.
#[test]
fn the_profile_of_the_top_is_offered_exactly_where_a_command_line_carries_the_top_as_written() {
    let (carried, others) = (carried_tops(), other_tops());
    let engine = carried.iter().chain(others.iter()).enumerate().fold(
        InMemory::new(),
        |engine, (at, top)| {
            let inside = Unanswered::InsideRepository {
                folder: "/work".to_owned(),
                top: top.clone(),
                resolved: true,
            };
            engine.with_unanswered(format!("f{at}"), inside)
        },
    );
    let program = tree(Arc::new(engine));
    let next = |at: usize| -> (bool, Vec<String>) {
        let words = vec!["profile".to_owned(), format!("f{at}")];
        let answered = answer(&program, &words, None, AT);
        let refused = answered.text().contains(r#""reason":"inside_repository""#);
        let commands = answered
            .output()
            .next_actions()
            .iter()
            .map(|next| next.command.clone())
            .collect();
        (refused, commands)
    };

    let answers: Vec<(bool, Vec<String>)> = (0..carried.len() + others.len()).map(next).collect();

    assert!(answers.iter().all(|(refused, _)| *refused));
    let alone = [
        "ordy describe profile".to_owned(),
        "ordy describe".to_owned(),
    ];
    for (top, (_, commands)) in carried.iter().zip(&answers) {
        let first = format!("ordy profile {top}");
        assert_eq!(
            commands[..],
            [first, alone[0].clone(), alone[1].clone()],
            "{top}"
        );
    }
    for (top, (_, commands)) in others.iter().zip(&answers[carried.len()..]) {
        assert_eq!(commands[..], alone, "{top:?}");
    }
}
