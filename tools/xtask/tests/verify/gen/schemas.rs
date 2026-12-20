// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas`, on the fake machine: its place among the stages,
//! when it runs, what it reads of the base and how it runs the generator, a
//! generator that does not build, a machine outside git, and changes that
//! real runs of `verify` judged, replayed. A base before its first release
//! is in `schemas/released.rs`.

use xtask::changed::Base;
use xtask::context::Context;
use xtask::finding::{Exit, Outcome, ToolFailure};
use xtask::r#gen::stage::Schemas;
use xtask::stage::{Decision, Stage};

use crate::changes::stage_names;
use crate::fake::{Answer, Fake, NOT_A_REPOSITORY, exits};

pub(super) mod released;

/// Returns what the stage decides and finds on `fake`, measured against its base.
fn judged(fake: &Fake) -> Result<(Decision, Outcome), ToolFailure> {
    let mut context = Context::load(fake)?;
    context.measure(fake, &Base::Default)?;
    let stage = Schemas::default();

    Ok((stage.decide(&context), stage.run(&context, fake)))
}

/// Returns what the stage finds on `fake`, measured against `base`, and what its note adds.
fn noted(fake: &Fake, base: &Base) -> Result<(Outcome, Option<String>), ToolFailure> {
    let mut context = Context::load(fake)?;
    context.measure(fake, base)?;
    let stage = Schemas::default();
    let found = stage.run(&context, fake);

    Ok((found, stage.detail(&context)))
}

/// The stage `schemas` is in the list once, after the changelog and before the tests.
///
/// Scenario: the names of the stages of `verify` are read from the list, in its order.
///
/// Expected behavior:
/// - `changelog`, `schemas` and `nextest` are each in the list once;
/// - `schemas` comes directly after `changelog`, and before `nextest`, the first of the stages that run tests.
#[test]
fn the_stage_schemas_stands_after_the_changelog_and_before_the_tests() {
    let stages = stage_names().expect("the clean machine answers cargo");

    let at = |name: &str| -> Vec<usize> {
        stages
            .iter()
            .enumerate()
            .filter(|(_, stage)| *stage == name)
            .map(|(index, _)| index)
            .collect()
    };
    let (changelog, schemas, nextest) = (at("changelog"), at("schemas"), at("nextest"));
    assert_eq!((changelog.len(), schemas.len(), nextest.len()), (1, 1, 1));
    assert!(
        changelog[0] + 1 == schemas[0] && schemas[0] < nextest[0],
        "{stages:?}"
    );
}

/// A change that touches no committed schema does not run the stage, which says why.
///
/// Scenario: the change alters `crates/formats/src/output/schema.rs` alone, the source of the schemas and no committed schema.
///
/// Expected behavior:
/// - the stage does not run, and its note says that the change touches no committed schema;
/// - asked to judge all the same, it starts no program and finds nothing.
#[test]
fn a_change_that_touches_no_committed_schema_does_not_run_the_stage_which_says_why() {
    let fake = Fake::clean().in_git("M\0crates/formats/src/output/schema.rs\0", "");

    let (decided, found) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(
        decided,
        Decision::Skip("The change touches no committed schema.".to_owned())
    );
    assert!(!fake.ran("--against") && !fake.ran("git ls-tree"));
    assert_eq!(found, Outcome::default());
}

/// The base's folder of schemas, as git lists it at the fake's commit.
const LISTED: &str = "100644 blob 1111111111111111111111111111111111111111\tcrates/formats/schemas/description.v1.json\u{0}100644 blob 2222222222222222222222222222222222222222\tcrates/formats/schemas/output.v1.json\u{0}";

/// The fake's answers for a base that holds one release entry and the
/// folder of schemas: the folder's listing, and the text of each of its two
/// files.
pub(super) fn with_the_base_s_folder(fake: Fake) -> Fake {
    released::holding(fake, "main", &["0.1.0.toml"])
        .answering("git ls-tree -z 0123456789ab -- crates/formats/schemas/", exits(0, LISTED))
        .answering(
            "git ls-tree -z --name-only 0123456789ab -- crates/formats/schemas/description.v1.json crates/formats/schemas/output.v1.json",
            exits(0, "crates/formats/schemas/description.v1.json\0crates/formats/schemas/output.v1.json\0"),
        )
        .answering(
            "git show 0123456789ab:./crates/formats/schemas/description.v1.json",
            exits(0, "{\"$id\":\"description.v1\"}\n"),
        )
        .answering(
            "git show 0123456789ab:./crates/formats/schemas/output.v1.json",
            exits(0, "{\"$id\":\"output.v1\"}\n"),
        )
}

/// The generator's run against the base's copy of the folder, as the stage starts it.
const AGAINST_THE_COPY: &str = "--example schemas -- --against /r/target/xtask/schemas/base/crates/formats/schemas crates/formats/schemas";

/// A change under the folder runs the generator once, with the base's whole folder and the folder as the change leaves it.
///
/// Scenario: in turn, the change adds `crates/formats/schemas/output.v2.json` beside the first version, and removes `output.v1.json`; the base holds a release entry and the folder's two files, and the generator answers with no break.
///
/// Expected behavior:
/// - the stage runs for each, since each touches the folder;
/// - it clears its copy of the base's folder, and writes each of the base's two files there with the text that git gave;
/// - it runs the generator once, with `--against` the copy and the folder;
/// - it finds nothing.
#[test]
fn a_change_under_the_folder_runs_the_generator_once_with_the_base_s_folder_and_its_own() {
    for changed in [
        "A\0crates/formats/schemas/output.v2.json\0",
        "D\0crates/formats/schemas/output.v1.json\0",
    ] {
        let fake = with_the_base_s_folder(Fake::clean().in_git(changed, "")).answering(
            "--against",
            exits(0, "{\"reason\":\"build-finished\",\"success\":true}\n"),
        );

        let (decided, found) = judged(&fake).expect("the fake answers cargo and git");

        assert_eq!(decided, Decision::Run, "{changed}");
        assert!(fake.removed("/r/target/xtask/schemas/base/crates/formats/schemas"));
        assert_eq!(
            (
                fake.written(
                    "/r/target/xtask/schemas/base/crates/formats/schemas/description.v1.json"
                ),
                fake.written("/r/target/xtask/schemas/base/crates/formats/schemas/output.v1.json")
            ),
            (
                Some("{\"$id\":\"description.v1\"}\n".to_owned()),
                Some("{\"$id\":\"output.v1\"}\n".to_owned())
            )
        );
        assert_eq!(fake.lines(AGAINST_THE_COPY).len(), 1, "{changed}");
        assert_eq!(found, Outcome::default(), "{changed}");
    }
}

/// A base that holds no file in the folder is held to nothing.
///
/// Scenario: the change adds `crates/formats/schemas/output.v1.json`; the base holds a release entry, and git's listing of the base's folder is empty.
///
/// Expected behavior:
/// - the stage runs, since the change touches the folder;
/// - it reads no file of the base, and runs no generator;
/// - it finds nothing.
#[test]
fn a_base_that_holds_no_file_in_the_folder_is_held_to_nothing() {
    let fake = released::holding(
        Fake::clean().in_git("A\0crates/formats/schemas/output.v1.json\0", ""),
        "main",
        &["0.1.0.toml"],
    )
    .answering(
        "git ls-tree -z 0123456789ab -- crates/formats/schemas/",
        exits(0, ""),
    );

    let (decided, found) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(decided, Decision::Run);
    assert!(!fake.ran("git show") && !fake.ran("--against"));
    assert_eq!(found, Outcome::default());
}

/// A generator that does not build is a failed tool of the stage, beside the compiler's finding.
///
/// Scenario: the change alters `crates/formats/schemas/output.v1.json`, on a base that holds a release entry; cargo exits 101 for the generator's run, with an error at line 9 of the generator and a build that did not finish.
///
/// Expected behavior:
/// - the one finding is the compiler's, `[E0425]`;
/// - the one failed tool is exactly the line below, which says that the generator could not be built and that nothing under the folder was judged.
#[test]
fn a_generator_that_does_not_build_is_a_failed_tool_of_the_stage() {
    let unbuilt = "{\"reason\":\"compiler-message\",\"target\":{\"src_path\":\"/r/crates/formats/examples/schemas.rs\"},\"message\":{\"level\":\"error\",\"code\":{\"code\":\"E0425\"},\"message\":\"cannot find value `x` in this scope\",\"spans\":[{\"file_name\":\"crates/formats/examples/schemas.rs\",\"line_start\":9,\"is_primary\":true}],\"children\":[]}}\n{\"reason\":\"build-finished\",\"success\":false}\n";
    let fake = with_the_base_s_folder(
        Fake::clean().in_git("M\0crates/formats/schemas/output.v1.json\0", ""),
    )
    .answering("--against", exits(101, unbuilt));

    let (_, found) = judged(&fake).expect("the fake answers cargo and git");

    let lints: Vec<String> = found
        .findings
        .iter()
        .map(|finding| finding.lint.clone())
        .collect();
    let failures: Vec<String> = found.failures.iter().map(ToString::to_string).collect();
    assert_eq!(lints, ["E0425"]);
    assert_eq!(
        failures,
        [
            "tool `ordy-formats` failed: The generator `ordy-formats` could not be built, so nothing under `crates/formats/schemas` was judged against the base. — fix: Mend what the compiler's findings name, and run `cargo xtask verify` again."
        ]
    );
}

/// A waiting file that the change adds, of the kind `removed` that breaks, gives the generator its surface as a format retired; one that does not break, or that the base holds already, gives none.
///
/// Scenario: on a base that holds a release entry, the change removes `output.v1.json`, adds `output.v2.json` and adds `changes/output-retired.toml`, which the base does not hold; the file says, in turn, `kind = "removed"` with `breaks = true` and with `breaks = false`, naming `output.v1`; then the base holds the file that breaks already.
///
/// Expected behavior:
/// - the file that breaks gives the generator's run `--retired output.v1`;
/// - the file that does not break gives no `--retired`;
/// - the file that breaks, where the base holds it already, gives none either.
#[test]
fn a_waiting_file_that_removes_and_breaks_retires_its_surface() {
    let ran = |breaks: bool, held: &str| {
        let waiting = format!(
            "kind = \"removed\"\nbreaks = {breaks}\nsurfaces = [\"output.v1\"]\ntext = \"The first version of the line is no longer published.\"\n"
        );
        let fake = with_the_base_s_folder(Fake::clean().in_git(
            "D\0crates/formats/schemas/output.v1.json\0A\0crates/formats/schemas/output.v2.json\0A\0changes/output-retired.toml\0",
            "",
        ))
        .answering("git ls-tree -z 0123456789ab -- changes/output-retired.toml", exits(0, held))
        .with_file("/r/changes/output-retired.toml", &waiting)
        .answering("--against", exits(0, ""));
        let _ = judged(&fake);
        fake.lines("--against")
    };
    let plain =
        format!("cargo run --quiet --message-format json -p ordy-formats {AGAINST_THE_COPY}");
    let held =
        "100644 blob 3333333333333333333333333333333333333333\tchanges/output-retired.toml\u{0}";

    assert_eq!(ran(true, ""), [format!("{plain} --retired output.v1")]);
    assert_eq!(ran(false, ""), [plain.as_str()]);
    assert_eq!(ran(true, held), [plain.as_str()]);
}

/// Two files of the folder that state one format are the stage's own finding, at the second.
///
/// Scenario: on a base that holds a release entry, the change alters the folder, which holds `output.v1.json` and `zz.v1.json`, each stating `output.v1` as its `$id`, and `description.v1.json`, which states its own.
///
/// Expected behavior:
/// - the one finding is exactly the line below, at `zz.v1.json`, which names the format and the file that states it first.
#[test]
fn two_files_that_state_one_format_are_the_stage_s_own_finding_at_the_second() {
    let fake = with_the_base_s_folder(
        Fake::clean().in_git("M\0crates/formats/schemas/output.v1.json\0", ""),
    )
    .answering("--against", exits(0, ""))
    .with_file(
        "/r/crates/formats/schemas/description.v1.json",
        "{\"$id\":\"description.v1\"}",
    )
    .with_file(
        "/r/crates/formats/schemas/output.v1.json",
        "{\"$id\":\"output.v1\"}",
    )
    .with_file(
        "/r/crates/formats/schemas/zz.v1.json",
        "{\"$id\":\"output.v1\"}",
    );

    let (_, found) = judged(&fake).expect("the fake answers cargo and git");

    let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[schemas] crates/formats/schemas/zz.v1.json:1: The file states the format `output.v1`, which `crates/formats/schemas/output.v1.json` states too, and a format has one schema. — fix: Give the file the `$id` of the format that it states, or remove one of the two."
        ]
    );
}

/// Outside a git repository the stage judges nothing and starts no program.
///
/// Scenario: the machine answers git's question for the repository's top as no repository does, and the change is therefore unknown.
///
/// Expected behavior:
/// - the stage runs, as every stage does when the change is unknown;
/// - it starts no generator, and finds nothing.
#[test]
fn outside_a_git_repository_the_stage_judges_nothing() {
    let fake = Fake::clean().answering(
        "git rev-parse --show-toplevel",
        Answer::Exits(128, String::new(), NOT_A_REPOSITORY.to_owned()),
    );

    let (decided, found) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(decided, Decision::Run);
    assert!(!fake.ran("--against"));
    assert_eq!(found, Outcome::default());
}

/// The case of the refusal's `args` removed from the source and from the committed schema alike.
const AGAINST: &str = include_str!("../cases/gen/against.txt");

/// The case of the output's schema moved to `line.v1.json`, with the refusal's `args` removed from the source and from the moved file.
const RENAMED: &str = include_str!("../cases/gen/renamed.txt");

/// The case of the output's schema moved to `line.v1.json`, and nothing else.
const RENAMED_WHOLE: &str = include_str!("../cases/gen/renamed-whole.txt");

/// What a case of the stage recorded.
struct Recorded {
    /// The machine in git with the change, measured from the recorded commit, answering each command of the stage as it was answered.
    fake: Fake,
    /// The text of each file of the base's folder of schemas, by its path, as git printed it.
    shown: Vec<(String, String)>,
    /// What the real `verify` printed on standard output.
    printed: Vec<String>,
    /// The stage's line among the notes of the real `verify`, where the case holds it.
    noted: Vec<String>,
    /// How the real `verify` ended.
    exit: u8,
}

/// Reads a case of the stage: `=== from` gives the commit measured from,
/// `=== changed` and `=== untracked` the change as git listed it, a `===
/// <command>: exit <code>` section a command's answer, the section of
/// `verify` what it printed, and `=== noted` the stage's line among its
/// notes. A case that holds no `verify` is read with an exit that no
/// program gives, so that its replay fails.
fn recorded(case: &str) -> Recorded {
    let (mut from, mut changed, mut untracked) = (String::new(), String::new(), String::new());
    let mut answers: Vec<(String, i32, String)> = Vec::new();
    let (mut printed, mut noted, mut exit) = (Vec::new(), Vec::new(), u8::MAX);
    for section in case.split("\n=== ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        let body = body.trim_end_matches('\n');
        let (command, code) = title.rsplit_once(": exit ").unwrap_or((title, ""));
        match title {
            "from" => body.clone_into(&mut from),
            "changed" => changed = body.replace("\\0", "\0"),
            "untracked" => untracked = body.replace("\\0", "\0"),
            "noted" => noted = body.lines().map(str::to_owned).collect(),
            _ if command.starts_with("verify") => {
                printed = body.lines().map(str::to_owned).collect();
                exit = code.parse().unwrap_or(u8::MAX);
            }
            _ => answers.push((
                command.to_owned(),
                code.parse().unwrap_or(i32::MIN),
                body.replace("\\0", "\0"),
            )),
        }
    }
    let mut fake = Fake::clean()
        .in_git(&changed, &untracked)
        .answering("git merge-base", exits(0, &format!("{from}\n")));
    let mut shown = Vec::new();
    for (command, code, printed) in answers {
        if let Some((_, path)) = command.split_once(":./")
            && path.starts_with("crates/formats/schemas/")
        {
            shown.push((path.to_owned(), printed.clone()));
        }
        fake = fake.answering(&command, exits(code, &printed));
    }
    Recorded {
        fake,
        shown,
        printed,
        noted,
        exit,
    }
}

/// Replays a case through the stage, measured against `HEAD` as the real run was; returns the lines that it found, how it ended, and the recording.
fn replayed(case: &str) -> Result<(Vec<String>, Exit, Recorded), ToolFailure> {
    let case = recorded(case);

    let (found, _) = noted(&case.fake, &Base::Given("HEAD".to_owned()))?;

    let lines = found.findings.iter().map(ToString::to_string).collect();
    Ok((lines, found.exit(), case))
}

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

/// Returns the lines of `OUT-003` among what a real run printed.
fn refused(printed: &[String]) -> Vec<String> {
    printed
        .iter()
        .filter(|line| line.starts_with("[OUT-003] "))
        .cloned()
        .collect()
}

/// Returns the copies that the stage wrote of the base's folder, each with its text, by the path that git printed it at.
fn copies(case: &Recorded) -> Vec<(String, Option<String>)> {
    case.shown
        .iter()
        .map(|(path, _)| {
            let written = case
                .fake
                .written(&format!("/r/target/xtask/schemas/base/{path}"));
            (path.clone(), written)
        })
        .collect()
}

/// The base's texts, as the copies would hold them.
fn shown(case: &Recorded) -> Vec<(String, Option<String>)> {
    case.shown
        .iter()
        .map(|(path, text)| (path.clone(), Some(text.clone())))
        .collect()
}

/// A break written into the source and into the committed schema alike is `OUT-003`, judged against the base's folder.
///
/// Scenario: a real `verify` judged, against a base that holds a release entry, a change that drops the refusal's `args` from the source of the schemas and, by hand, from the committed schema of an output, which `gen --check` passed; the stage runs on a machine that answers git and the generator as they answered it.
///
/// Expected behavior:
/// - the stage gives the one `OUT-003` line that the real `verify` printed, at `crates/formats/schemas/output.v1.json`;
/// - it ends with findings, as the real run did;
/// - it wrote each of the base's four schemas, as git printed it, to its copy of the folder;
/// - it ran the generator once, with `--against` the copy and the folder.
#[test]
fn a_break_written_into_the_source_and_the_committed_schema_is_out_003_against_the_base() {
    let (lines, exit, case) = replayed(AGAINST).expect("the fake answers cargo and git");

    assert_eq!(
        (crate::fake::heads(&lines), &lines),
        (
            vec!["[OUT-003] crates/formats/schemas/output.v1.json:1".to_owned()],
            &refused(&case.printed)
        )
    );
    assert_eq!((exit, exit.code()), (Exit::Findings, case.exit));
    assert_eq!((case.shown.len(), copies(&case)), (4, shown(&case)));
    assert_eq!(case.fake.lines(AGAINST_THE_COPY).len(), 1);
}

/// A schema moved to another file is judged by the format that it states, so that a break that the move carries is `OUT-003` at the moved file.
///
/// Scenario: a real `verify` judged, against a base that holds a release entry, a change that moves the schema of an output to `line.v1.json`, names the new file in the generator and in the table of surfaces, and drops the refusal's `args` from the source and from the moved file alike; the stage runs on a machine that answers git and the generator as they answered it.
///
/// Expected behavior:
/// - the stage gives the one `OUT-003` line that the real `verify` printed, at `crates/formats/schemas/line.v1.json`;
/// - it ends with findings, as the real run did;
/// - it wrote each of the base's four schemas to its copy of the folder, and ran the generator once against it.
#[test]
fn a_schema_moved_to_another_file_is_judged_by_its_format_and_its_break_is_out_003() {
    let (lines, exit, case) = replayed(RENAMED).expect("the fake answers cargo and git");

    assert_eq!(
        (crate::fake::heads(&lines), &lines),
        (
            vec!["[OUT-003] crates/formats/schemas/line.v1.json:1".to_owned()],
            &refused(&case.printed)
        )
    );
    assert_eq!((exit, exit.code()), (Exit::Findings, case.exit));
    assert_eq!(
        (copies(&case), case.fake.lines(AGAINST_THE_COPY).len()),
        (shown(&case), 1)
    );
}

/// A schema moved to another file, and changed in nothing else, breaks no reader of its format.
///
/// Scenario: a real `verify` judged, against a base that holds a release entry, a change that moves the schema of an output to `line.v1.json`, and names the new file in the generator and in the table of surfaces, and nothing else; the stage runs on a machine that answers git and the generator as they answered it.
///
/// Expected behavior:
/// - the stage gives no line, and the real `verify` printed no `OUT-003`;
/// - it ran the generator once against its copy of the base's folder.
#[test]
fn a_schema_moved_to_another_file_and_changed_in_nothing_else_breaks_no_reader() {
    let (lines, _, case) = replayed(RENAMED_WHOLE).expect("the fake answers cargo and git");

    assert_eq!((lines, refused(&case.printed)), (Vec::new(), Vec::new()));
    assert_eq!(case.fake.lines(AGAINST_THE_COPY).len(), 1);
}
