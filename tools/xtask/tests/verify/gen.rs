// SPDX-License-Identifier: MIT OR Apache-2.0
//! The generated files: `cargo xtask gen` and `gen --check`, which run the
//! repository's own list of generators, judging against the base as
//! `based.rs` holds; what a generator's report becomes is
//! held on a stand-in list, over the fake machine. The stage `released`,
//! which judges the goldens against the newest release, is `released.rs`.

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::r#gen::Generator;
use xtask::r#gen::command::{self, Mode};

use crate::fake::{Answer, Fake, exits, run};

mod based;
mod released;
mod schemas;

/// A stand-in list: one generator, an example of a crate named `formats`.
const STAND_INS: &[Generator] = &[Generator {
    package: "formats",
    example: "schemas",
    mend: "Undo the change to the types that an older reader cannot read, then run `cargo xtask gen`",
    judges: None,
}];

/// The stand-in's run, as `gen` starts it, before its mode.
const RUN: &str = "cargo run --quiet --message-format json -p formats --example schemas --";

/// The run of the repository's one generator, as `gen` starts it, before its mode.
const FORMATS: &str =
    "cargo run --quiet --message-format json -p ordy-formats --example schemas --";

/// The run of the generator of the rule files' schemas, as `gen` starts it, before its mode.
const RULE_FILES: &str =
    "cargo run --quiet --message-format json -p ordy-cli --example rule-files --";

/// The run of the hubs' generator, as `gen` starts it, before its mode.
const HUBS: &str = "cargo run --quiet --message-format json -p xtask --example hubs --";

/// How `gen` starts the changelog's generator, an example of `xtask` too.
const CHANGELOG: &str = "cargo run --quiet --message-format json -p xtask --example changelog --";

/// `gen` runs each generator of the repository, and says what became of it.
///
/// Scenario: `gen` and `gen --check` each run on a machine where the generators of `ordy-formats` and of `ordy-cli` and the two examples of `xtask`, the hubs' generator and the changelog's, find every file as they write it.
///
/// Expected behavior:
/// - each exits clean and prints no finding;
/// - `gen` starts each generator with no mode, and each one's note says that it wrote nothing; that of `ordy-formats`, which judges a folder, first says that it judged no schema, since the machine is outside git and no base is known;
/// - `gen --check` starts each with `--check`, and the notes say nothing of writing;
/// - each closes with the note that four generators ran, after one note for each, in the list's order, the two of `xtask` each named with its example.
#[test]
fn gen_runs_each_generator_of_the_repository_and_says_what_became_of_it() {
    let ran = |name: &str| {
        format!("note: `{name}` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).")
    };
    let wrote = " It wrote nothing: every file it generates was already what it writes.";
    let unjudged = " It judged no schema, since no base is known: `/r` is not in a git repository, so the changed set is unknown.";
    for (line, wrote, checks) in [("gen", wrote, false), ("gen --check", "", true)] {
        let fake = Fake::clean()
            .answering(FORMATS, exits(0, ""))
            .answering(RULE_FILES, exits(0, ""))
            .answering(HUBS, exits(0, ""))
            .answering(CHANGELOG, exits(0, ""));

        let run = run(line, &fake);

        assert_eq!(run.exit, Exit::Clean, "{line}");
        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(
            run.err,
            [
                format!("{}{unjudged}{wrote}", ran("ordy-formats")),
                format!("{}{wrote}", ran("ordy-cli")),
                format!("{}{wrote}", ran("xtask hubs")),
                format!("{}{wrote}", ran("xtask changelog")),
                "note: `gen` ran 4 generator(s) in 0.00 s.".to_owned()
            ]
        );
        assert!(
            [FORMATS, RULE_FILES, HUBS, CHANGELOG]
                .iter()
                .all(|line| fake.ran(line))
        );
        assert_eq!(
            fake.lines("--check").len(),
            if checks { 4 } else { 0 },
            "{line}"
        );
    }
}

/// A hub whose generated lines are stale is `[gen]` for `gen --check`, and `gen` names each hub it wrote.
///
/// Scenario: the hubs' generator names one stale hub under `--check`; then, with no mode, it reports that it wrote that hub.
///
/// Expected behavior:
/// - `gen --check` exits with one `[gen]` finding at the hub's first line, which names the generator `xtask hubs` and the command that mends it;
/// - `gen` exits clean, and the note of `xtask hubs` names the hub that it wrote.
#[test]
fn a_stale_hub_is_gen_s_finding_and_gen_names_each_hub_it_wrote() {
    let stale = Fake::clean().answering(
        &format!("{HUBS} --check"),
        exits(1, "stale crates/AGENTS.md\n"),
    );
    let wrote = Fake::clean().answering(HUBS, exits(0, "wrote crates/AGENTS.md\n"));

    let checked = run("gen --check", &stale);
    let written = run("gen", &wrote);

    assert_eq!(checked.exit, Exit::Findings);
    assert_eq!(
        checked.out,
        [
            "[gen] crates/AGENTS.md:1: The file is not what the generator `xtask hubs` writes from the sources as they stand. — fix: Run `cargo xtask gen`, and commit what it writes."
        ]
    );
    assert_eq!(written.exit, Exit::Clean);
    assert_eq!(
        written.err.get(2).map(String::as_str),
        Some(
            "note: `xtask hubs` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It wrote `crates/AGENTS.md`."
        )
    );
}

/// `gen --check` finds a stale file, and names the command that mends it.
///
/// Scenario: the stand-in generator `formats` runs in the mode that checks, on a machine where it exits 1 and prints `stale crates/formats/schemas/output.v1.json`.
///
/// Expected behavior:
/// - the outcome's exit is that of findings;
/// - its one finding is exactly the line below: `[gen]` at line 1 of the stale file, with the fix to run `cargo xtask gen` and commit what it writes;
/// - 1 generator ran, with 1 finding and no file written.
#[test]
fn gen_check_finds_a_stale_file_and_names_the_command_that_mends_it() {
    let fake = Fake::clean().answering(
        &format!("{RUN} --check"),
        exits(1, "stale crates/formats/schemas/output.v1.json\n"),
    );

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, ran) = command::run(STAND_INS, &context, &fake, Mode::Check);

    assert_eq!(outcome.exit(), Exit::Findings);
    let lines: Vec<String> = outcome.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[gen] crates/formats/schemas/output.v1.json:1: The file is not what the generator `formats` writes from the sources as they stand. — fix: Run `cargo xtask gen`, and commit what it writes."
        ]
    );
    assert_eq!((ran.len(), ran[0].findings, ran[0].wrote.len()), (1, 1, 0));
}

/// `gen` writes, and names each file it wrote.
///
/// Scenario: the stand-in generator `formats` runs in the mode that writes, on a machine where it exits 0 and prints `wrote crates/formats/schemas/output.v1.json`.
///
/// Expected behavior:
/// - the outcome's exit is clean;
/// - what became of the generator names it `formats`, and names that one file as written;
/// - the generator was started, and with no `--check`.
#[test]
fn gen_writes_and_names_each_file_it_wrote() {
    let fake = Fake::clean().answering(
        RUN,
        exits(0, "wrote crates/formats/schemas/output.v1.json\n"),
    );

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, ran) = command::run(STAND_INS, &context, &fake, Mode::Write);

    assert_eq!(outcome.exit(), Exit::Clean);
    assert_eq!(ran[0].generator, "formats");
    assert_eq!(ran[0].wrote, ["crates/formats/schemas/output.v1.json"]);
    assert!(fake.ran(RUN) && !fake.ran("--check"));
}

/// The case of the result's `args` removed from the schema of an output.
const BREAK: &str = include_str!("cases/gen/break.txt");

/// What a case recorded of one run of `gen`.
struct Recorded {
    /// The machine in git that answers git and each generator as they answered the real run.
    fake: Fake,
    /// What the real run printed on standard output.
    printed: Vec<String>,
    /// The note of `ordy-formats` that the real run printed.
    noted: String,
    /// How the real run ended.
    exit: u8,
}

/// Reads the run of `line` that `case` recorded: a `=== git <args>: exit
/// <code>` section is git's answer, which every run is given; any other
/// `=== <command>: exit <code>` section before the one of `line` is a
/// generator's answer since the last run; the section `=== <line>: exit
/// <code>` holds what `gen` printed, and the `=== noted` after it the note
/// of `ordy-formats`. Git's NUL is written `\0`. A run that the case does
/// not hold is read as clean with nothing printed and an exit that no
/// program gives, so that its replay fails.
fn recorded(case: &str, line: &str) -> Recorded {
    let mut git: Vec<(String, i32, String)> = Vec::new();
    let mut generators: Vec<(String, i32, String)> = Vec::new();
    let mut found: Option<(Vec<String>, u8)> = None;
    let mut noted = String::new();
    for section in case.split("\n=== ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        let (command, code) = title.rsplit_once(": exit ").unwrap_or((title, ""));
        let answer = (
            command.to_owned(),
            code.parse().unwrap_or(i32::MIN),
            body.replace("\\0", "\0"),
        );
        if title == "noted" {
            if found.is_some() {
                body.trim_end().clone_into(&mut noted);
                break;
            }
        } else if command == line {
            found = Some((
                body.lines().map(str::to_owned).collect(),
                code.parse().unwrap_or(u8::MAX),
            ));
        } else if command.starts_with("gen") {
            generators.clear();
        } else if command.starts_with("git ") {
            git.push(answer);
        } else {
            generators.push(answer);
        }
    }
    let mut fake = Fake::clean();
    for (command, code, printed) in git.iter().chain(&generators) {
        fake = fake.answering(command, exits(*code, printed));
    }
    let (printed, exit) = found.unwrap_or((Vec::new(), u8::MAX));
    Recorded {
        fake,
        printed,
        noted,
        exit,
    }
}

/// Returns what a note says after its counts: the sentences that a generator adds.
fn said(note: &str) -> &str {
    note.split_once(" failed tool(s). ")
        .map_or("", |(_, said)| said)
}

/// Replays the run of `line` that `case` recorded; returns the replay's run and the recording.
fn replayed(case: &str, line: &str) -> (crate::fake::Run, Recorded) {
    let recorded = recorded(case, line);

    let run = run(line, &recorded.fake);

    (run, recorded)
}

/// `gen --check` gives a change to a committed schema that an older reader could not read as `OUT-003`.
///
/// Scenario: the real `gen --check` ran in git, measured against `origin/main`, on a tree whose source of the schema of an output drops the result's `args` from its properties; git and each generator answer as they did.
///
/// Expected behavior:
/// - it starts the generator of `ordy-formats` with `--check` and `--base`, the copy of the base's folder;
/// - the run prints what the real run printed;
/// - it exits with findings, as the real run did;
/// - what it prints is one finding, `OUT-003` at line 1 of `crates/formats/schemas/output.v1.json`;
/// - the note of `ordy-formats` says what the real run's said: that it judged the schemas against those at the commit where the change parted from `origin/main`.
#[test]
fn gen_check_gives_a_change_that_an_older_reader_could_not_read_as_out_003() {
    let (run, recorded) = replayed(BREAK, "gen --check");

    assert_eq!(
        recorded.fake.lines("-p ordy-formats"),
        [
            "cargo run --quiet --message-format json -p ordy-formats --example schemas -- --check --base /r/target/xtask/gen/base/crates/formats/schemas"
        ]
    );
    assert_eq!(run.out, recorded.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), recorded.exit);
    assert_eq!(
        crate::fake::heads(&run.out),
        ["[OUT-003] crates/formats/schemas/output.v1.json:1"]
    );
    let note = run.err.first().map_or("", String::as_str);
    assert_eq!(said(note), said(&recorded.noted));
    assert_eq!(
        said(note),
        "It judged the schemas against those of `crates/formats/schemas` at `aa0a4ff0db8b`, where the change parted from the base `origin/main`."
    );
}

/// A change that a generator refuses is `OUT-003`, and `gen` names no file as written.
///
/// Scenario: the real `gen` ran in git, in the mode that writes, measured against `origin/main`, on a tree whose source of the schema of an output drops the result's `args` from its properties; git and each generator answer as they did.
///
/// Expected behavior:
/// - the run prints what the real run printed;
/// - each line that it prints has the fix that opens with the generator's own mend, `Undo the change`;
/// - it exits with findings, as the real run did;
/// - the note of `ordy-formats` says what the real run's said: the commit that it judged the schemas against, and that it wrote nothing.
#[test]
fn a_change_that_a_generator_refuses_is_out_003_and_gen_names_no_file_as_written() {
    let (run, recorded) = replayed(BREAK, "gen");

    assert_eq!(run.out, recorded.printed);
    assert!(
        run.out
            .iter()
            .all(|line| line.contains(" — fix: Undo the change "))
    );
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), recorded.exit);
    let note = run.err.first().map_or("", String::as_str);
    assert_eq!(said(note), said(&recorded.noted));
    assert_eq!(
        said(note),
        "It judged the schemas against those of `crates/formats/schemas` at `aa0a4ff0db8b`, where the change parted from the base `origin/main`. It wrote nothing."
    );
}

/// What cargo printed for a generator that does not build, cut to the fields
/// that are read.
const UNBUILT: &str = r#"{"reason":"compiler-message","target":{"src_path":"/r/crates/formats/examples/schemas.rs"},"message":{"level":"error","code":{"code":"E0425"},"message":"cannot find value `x` in this scope","spans":[{"file_name":"crates/formats/examples/schemas.rs","line_start":9,"is_primary":true}],"children":[]}}"#;

/// A generator that does not build is the compiler's finding, and no failed tool.
///
/// Scenario: the stand-in generator `formats` runs in the mode that checks, on a machine where cargo exits 101 and prints `UNBUILT`: what cargo printed for a generator that does not build, the error `E0425` at line 9 of `crates/formats/examples/schemas.rs`.
///
/// Expected behavior:
/// - the one finding is exactly the line below: `[E0425]` at that line, with the fix to read `rustc --explain E0425`;
/// - no tool is reported as failed.
#[test]
fn a_generator_that_does_not_build_is_the_compiler_s_finding_and_no_failed_tool() {
    let fake = Fake::clean().answering(RUN, exits(101, UNBUILT));

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, _) = command::run(STAND_INS, &context, &fake, Mode::Check);

    let lines: Vec<String> = outcome.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[E0425] crates/formats/examples/schemas.rs:9: Cannot find value `x` in this scope. — fix: Read `rustc --explain E0425`, and change the code as it says."
        ]
    );
    assert_eq!(outcome.failures, []);
}

/// A generator that fails without a line of its report is its own failed tool.
///
/// Scenario: the stand-in generator `formats` runs in the mode that checks, on a machine where cargo exits 101, prints nothing on standard output, and `error: a planted fault` on standard error.
///
/// Expected behavior:
/// - the outcome's exit is that of a failed tool;
/// - what became of the generator counts no finding and 1 failed tool;
/// - the failure's line opens ``tool `formats` failed: `cargo run` ended with code 101 and reported no finding. It printed: error: a planted fault.``.
#[test]
fn a_generator_that_fails_without_a_line_is_its_failed_tool() {
    let broken = Answer::Exits(101, String::new(), "error: a planted fault\n".to_owned());
    let fake = Fake::clean().answering(RUN, broken);

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, ran) = command::run(STAND_INS, &context, &fake, Mode::Check);

    assert_eq!(outcome.exit(), Exit::ToolFailed);
    assert_eq!((ran[0].findings, ran[0].failures), (0, 1));
    assert!(outcome.failures[0].to_string().starts_with(
        "tool `formats` failed: `cargo run` ended with code 101 and reported no finding. It printed: error: a planted fault."
    ));
}
