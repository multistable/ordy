// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `released`, on the fake machine: its place among the stages,
//! when it runs, which release it judges against, what it reads of that
//! release's tag and how it runs the example, which goldens it judges and
//! how many it says, a golden that leaves its schema, a format that the
//! release does not publish, a tree before its first release, a clone that
//! holds no tag, a crate that holds no golden, and a golden that is gone.

use xtask::changed::Base;
use xtask::context::Context;
use xtask::finding::{Outcome, ToolFailure};
use xtask::r#gen::released::Released;
use xtask::stage::{Decision, Stage};

use crate::changes::stage_names;
use crate::fake::{Answer, Fake, exits};

/// Returns what the stage decides and finds on `fake`, measured against its base, and what its note adds.
fn judged(fake: &Fake) -> Result<(Decision, Outcome, Option<String>), ToolFailure> {
    let mut context = Context::load(fake)?;
    context.measure(fake, &Base::Default)?;
    let stage = Released::default();
    let found = stage.run(&context, fake);

    Ok((stage.decide(&context), found, stage.detail(&context)))
}

/// The licence's line, as every file of the changelog's data opens.
const LICENCE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0\n");

/// Returns the text of the release entry of `version`, with one change.
pub(crate) fn entry(version: &str) -> String {
    format!(
        "{LICENCE}version = \"{version}\"\nday = \"2026-12-18\"\n\n[[change]]\nname = \"a-change\"\nkind = \"added\"\nbreaks = false\nsurfaces = [\"profile.v0\"]\ntext = \"The result of `ordy profile` is published.\"\n"
    )
}

/// The folder of schemas at the tag `v0.1.0-alpha.8`, as git lists it.
const LISTED: &str = "100644 blob 1111111111111111111111111111111111111111\tcrates/formats/schemas/output.v1.json\u{0}100644 blob 2222222222222222222222222222222222222222\tcrates/formats/schemas/profile.v0.json\u{0}";

/// The copy of the tag's folder that the stage writes and gives the example.
const COPY: &str = "/r/target/xtask/released/base/crates/formats/schemas";

/// How the stage starts the example, with the copy and the goldens.
const STARTED: &str = "cargo run --quiet --message-format json -p ordy-cli --example released -- /r/target/xtask/released/base/crates/formats/schemas crates/faces/cli/tests/it/goldens/profile/json/here.json crates/faces/cli/tests/it/goldens/questions/json/reach.json";

/// How git lists the command line's crate, beneath which the goldens lie.
const LISTING: &str = "git ls-files -z --cached --others --exclude-standard -- crates/faces/cli/";

/// The files of the command line's crate as git lists them: two goldens, out of their order, and two files that are not JSON.
const CRATE: &str = "crates/faces/cli/tests/it/goldens/questions/json/reach.json\0crates/faces/cli/Cargo.toml\0crates/faces/cli/tests/it/goldens/profile/json/here.json\0crates/faces/cli/tests/it/goldens/README.md\0";

/// A machine in git whose change alters a golden output, whose tree holds the release entries of `versions` and whose clone holds the tags `tags`, with the folder of schemas at `v0.1.0-alpha.8`, the command line's crate holding [`CRATE`] and the example answering `answer`.
fn released(versions: &[&str], tags: &str, answer: &str, code: i32) -> Fake {
    let mut fake = Fake::clean()
        .in_git(
            "M\0crates/faces/cli/tests/it/goldens/profile/json/here.json\0",
            "",
        )
        .answering("git tag --list v*", exits(0, tags))
        .answering(
            "git ls-tree -z v0.1.0-alpha.8 -- crates/formats/schemas/",
            exits(0, LISTED),
        )
        .answering(
            "git ls-tree -z --name-only v0.1.0-alpha.8 -- crates/formats/schemas/output.v1.json crates/formats/schemas/profile.v0.json",
            exits(0, "crates/formats/schemas/output.v1.json\0crates/formats/schemas/profile.v0.json\0"),
        )
        .answering(
            "git show v0.1.0-alpha.8:./crates/formats/schemas/output.v1.json",
            exits(0, "{\"$id\":\"output.v1\"}\n"),
        )
        .answering(
            "git show v0.1.0-alpha.8:./crates/formats/schemas/profile.v0.json",
            exits(0, "{\"$id\":\"profile.v0\"}\n"),
        )
        .answering(LISTING, exits(0, CRATE))
        .answering("--example released", exits(code, answer));
    for version in versions {
        fake = fake.with_file(&format!("/r/releases/{version}.toml"), &entry(version));
    }
    fake
}

/// What the example prints for a golden whose result lacks a property that the release's schema requires.
const LEAVES: &str = "{\"reason\":\"build-finished\",\"success\":true}\nleaves crates/faces/cli/tests/it/goldens/profile/json/here.json: profile.v0: in `result`, \"files\" is a required property\n";

/// The stage `released` is in the list once, directly after `schemas` and before the tests.
///
/// Scenario: the names of the stages of `verify` are read from the list, in its order.
///
/// Expected behavior:
/// - `released` is in the list once;
/// - it comes directly after `schemas`, and before `nextest`.
#[test]
fn the_stage_released_stands_after_schemas_and_before_the_tests() {
    let stages = stage_names().expect("the clean machine answers cargo");

    let at = |name: &str| stages.iter().position(|stage| stage == name);
    assert_eq!(
        stages.iter().filter(|stage| *stage == "released").count(),
        1
    );
    let (schemas, released, nextest) = (at("schemas"), at("released"), at("nextest"));
    assert_eq!(released, schemas.map(|at| at + 1));
    assert!(released < nextest, "{stages:?}");
}

/// A golden that leaves the schema that the newest release published is `OUT-003` at the golden.
///
/// Scenario: the change alters a golden; the tree holds the entries of `0.1.0-alpha.7` and `0.1.0-alpha.8`, the clone both tags, and the example says that the golden's result leaves `profile.v0`, exiting 1.
///
/// Expected behavior:
/// - the stage runs;
/// - it writes the tag's two schemas into its copy, with the text that git gave;
/// - it starts the example once, with the copy and the two goldens that the crate holds, in their order, and no other file;
/// - its one finding is exactly the line below, at the golden;
/// - its note says that it judged the two goldens against `v0.1.0-alpha.8`, the newer tag.
#[test]
fn a_golden_that_leaves_the_schema_of_the_newest_release_is_out_003_at_the_golden() {
    let fake = released(
        &["0.1.0-alpha.7", "0.1.0-alpha.8"],
        "v0.1.0-alpha.7\nv0.1.0-alpha.8\n",
        LEAVES,
        1,
    );

    let (decided, found, said) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(decided, Decision::Run);
    assert_eq!(
        fake.written(&format!("{COPY}/profile.v0.json")),
        Some("{\"$id\":\"profile.v0\"}\n".to_owned())
    );
    assert_eq!(fake.lines("--example released"), [STARTED]);
    let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[OUT-003] crates/faces/cli/tests/it/goldens/profile/json/here.json:1: The output no longer meets the schema of `profile.v0` that `v0.1.0-alpha.8` published: in `result`, \"files\" is a required property. — fix: Write the output as the release's schema of its format reads it, or give the format its next version, beside the one before, as `docs/versioning.md` asks of a change that breaks."
        ]
    );
    assert_eq!(found.failures, []);
    assert_eq!(
        said.as_deref(),
        Some(
            "It judged the 2 golden outputs of the command line's tests against the schemas of `v0.1.0-alpha.8`."
        )
    );
}

/// The release judged against is the newest entry whose tag stands, and a format that it does not publish is judged against nothing and named in the note.
///
/// Scenario: the tree holds the entries of `0.1.0-alpha.8` and `0.1.0-alpha.9`, which a branch prepares and is not tagged; the clone holds `v0.1.0-alpha.8` alone; the example says that a golden's result is of `record.v2`, which the release does not publish, twice, and exits 0.
///
/// Expected behavior:
/// - it reads the folder at `v0.1.0-alpha.8`, and asks nothing of `v0.1.0-alpha.9`;
/// - it finds nothing, and no tool fails;
/// - its note names `v0.1.0-alpha.8`, and `record.v2` once, as judged against nothing.
#[test]
fn the_newest_tagged_release_is_judged_against_and_a_format_new_since_is_said_and_not_refused() {
    let fake = released(
        &["0.1.0-alpha.8", "0.1.0-alpha.9"],
        "v0.1.0-alpha.8\n",
        "unjudged crates/faces/cli/tests/it/goldens/a.json: record.v2\nunjudged crates/faces/cli/tests/it/goldens/b.json: record.v2\n",
        0,
    );

    let (_, found, said) = judged(&fake).expect("the fake answers cargo and git");

    assert!(fake.ran("git show v0.1.0-alpha.8:") && !fake.ran("v0.1.0-alpha.9"));
    assert_eq!(found, Outcome::default());
    assert_eq!(
        said.as_deref(),
        Some(
            "It judged the 2 golden outputs of the command line's tests against the schemas of `v0.1.0-alpha.8`. It judged against nothing each part of the format `record.v2`, which `v0.1.0-alpha.8` does not publish: a new version is not the older reader's."
        )
    );
}

/// Before the first release the stage judges nothing, and says why; a clone that holds none of the entries' tags is a failed tool.
///
/// Scenario: the change alters a golden, first on a tree that holds no release entry, then on one that holds the entry of `0.1.0-alpha.8` in a clone that holds no tag.
///
/// Expected behavior:
/// - with no entry, it starts no program, finds nothing, and its note says that no reader of a format exists before the first release;
/// - with no tag, it starts no example, and its one failure is of `git`, naming `v0.1.0-alpha.8` and `git fetch --tags`.
#[test]
fn before_the_first_release_nothing_is_judged_and_a_clone_without_tags_is_a_failed_tool() {
    let unreleased = released(&[], "", "", 0);
    let untagged = released(&["0.1.0-alpha.8"], "", "", 0);

    let (_, nothing, said) = judged(&unreleased).expect("the fake answers cargo and git");
    let (_, failed, _) = judged(&untagged).expect("the fake answers cargo and git");

    assert!(!unreleased.ran("git tag") && !unreleased.ran("--example released"));
    assert_eq!(nothing, Outcome::default());
    assert_eq!(
        said.as_deref(),
        Some(
            "It judged no golden: the tree holds no release entry, and before the first release no reader of a format exists."
        )
    );
    assert!(!untagged.ran("--example released"));
    assert_eq!(failed.failures.len(), 1);
    assert_eq!(failed.failures[0].tool, "git");
    assert!(
        failed.failures[0].message.contains("`v0.1.0-alpha.8`")
            && failed.failures[0].fix.contains("git fetch --tags"),
        "{failed:?}"
    );
}

/// A golden is judged wherever it lies in the command line's crate, so a folder of goldens that moves is judged where it went.
///
/// Scenario: the crate holds one golden, moved from `tests/it/goldens` to `tests/goldens`, and the example says that it leaves `profile.v0`.
///
/// Expected behavior:
/// - the stage starts the example with the moved golden;
/// - its one finding is at the moved golden;
/// - its note says that it judged the one golden.
#[test]
fn a_golden_that_moves_within_the_crate_is_judged_where_it_went() {
    let moved = "crates/faces/cli/tests/goldens/profile/json/here.json";
    let fake = released(
        &["0.1.0-alpha.8"],
        "v0.1.0-alpha.8\n",
        &LEAVES.replace("tests/it/goldens", "tests/goldens"),
        1,
    )
    .answering(LISTING, exits(0, &format!("{moved}\0")));

    let (_, found, said) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(
        fake.lines("--example released"),
        [format!(
            "cargo run --quiet --message-format json -p ordy-cli --example released -- {COPY} {moved}"
        )]
    );
    let at: Vec<&str> = found
        .findings
        .iter()
        .map(|finding| finding.path.as_str())
        .collect();
    assert_eq!(at, [moved]);
    assert_eq!(
        said.as_deref(),
        Some(
            "It judged the one golden output of the command line's tests against the schemas of `v0.1.0-alpha.8`."
        )
    );
}

/// A crate that holds no golden is `OUT-003`, never a pass: the stage judged nothing.
///
/// Scenario: the command line's crate holds a folder of goldens left with a README alone, and its manifest; no file of it ends in `.json`.
///
/// Expected behavior:
/// - the stage starts no example;
/// - its one finding is exactly the line below, at the crate;
/// - its note says that it judged no golden.
#[test]
fn a_crate_that_holds_no_golden_is_out_003_and_never_a_pass() {
    let fake = released(&["0.1.0-alpha.8"], "v0.1.0-alpha.8\n", "", 0).answering(
        LISTING,
        exits(
            0,
            "crates/faces/cli/Cargo.toml\0crates/faces/cli/tests/it/goldens/README.md\0",
        ),
    );

    let (_, found, said) = judged(&fake).expect("the fake answers cargo and git");

    assert!(!fake.ran("--example released"));
    let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[OUT-003] crates/faces/cli:1: No golden output of the command line's tests was judged against the schemas of `v0.1.0-alpha.8`: `crates/faces/cli` holds no JSON file. — fix: Keep each golden output of the command line's tests as a `.json` file under `crates/faces/cli`, where the stage reads them."
        ]
    );
    assert_eq!(
        said.as_deref(),
        Some("It judged no golden against the schemas of `v0.1.0-alpha.8`.")
    );
}

/// A golden that git lists and that is gone from the tree fails the stage, and the failure names it.
///
/// Scenario: the example, given the goldens, cannot read one of them, which was deleted and not yet from git's index, and says so on standard error, exiting 2.
///
/// Expected behavior:
/// - the stage finds nothing, and its one failure is of `ordy-cli`, whose message names the golden that is gone.
#[test]
fn a_golden_that_is_gone_fails_the_stage_and_is_named() {
    let gone = "error: the golden `crates/faces/cli/tests/it/goldens/profile/json/here.json` cannot be read (No such file or directory (os error 2))\n";
    let fake = released(&["0.1.0-alpha.8"], "v0.1.0-alpha.8\n", "", 0).answering(
        "--example released",
        Answer::Exits(2, String::new(), gone.to_owned()),
    );

    let (_, found, _) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(found.findings, []);
    assert_eq!(found.failures.len(), 1);
    assert!(
        found.failures[0]
            .message
            .contains("`crates/faces/cli/tests/it/goldens/profile/json/here.json` cannot be read"),
        "{found:?}"
    );
}

/// A change that touches neither the command line's crate nor that of the formats does not run the stage, which says why.
///
/// Scenario: the change alters `docs/versioning.md` alone.
///
/// Expected behavior:
/// - the stage does not run, and its note says that the change touches neither crate.
#[test]
fn a_change_that_touches_neither_crate_does_not_run_the_stage_which_says_why() {
    let fake = Fake::clean().in_git("M\0docs/versioning.md\0", "");
    let context = {
        let mut context = Context::load(&fake).expect("the fake answers cargo");
        context
            .measure(&fake, &Base::Default)
            .expect("the fake answers git");
        context
    };

    assert_eq!(
        Released::default().decide(&context),
        Decision::Skip(
            "The change touches neither the command line's crate nor that of the formats."
                .to_owned()
        )
    );
}
