// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gen` against the base, on the fake machine: the generator that judges a
//! folder is given the folder as the commit that the change is measured from
//! holds it, with the formats that the change retires, and says so; before
//! the first release, or where the clone knows no base, it is given none,
//! and says why.

use super::schemas::{released, with_the_base_s_folder};
use crate::fake::{Fake, exits, run};

/// The copy of the base's folder that `gen` writes and gives the generator.
const COPY: &str = "/r/target/xtask/gen/base/crates/formats/schemas";

/// How `gen --check` starts the generator of `ordy-formats`, before what it judges against.
const CHECK: &str =
    "cargo run --quiet --message-format json -p ordy-formats --example schemas -- --check";

/// A machine in git whose change alters the source of the schemas and adds `changes/output-retired.toml`, which removes `output.v1` and breaks, with every program answering clean.
fn changed() -> Fake {
    Fake::clean()
        .in_git(
            "M\0crates/formats/src/output/schema.rs\0A\0changes/output-retired.toml\0",
            "",
        )
        .answering("git ls-tree -z 0123456789ab -- changes/output-retired.toml", exits(0, ""))
        .with_file(
            "/r/changes/output-retired.toml",
            "kind = \"removed\"\nbreaks = true\nsurfaces = [\"output.v1\"]\ntext = \"The first version of the line is no longer published.\"\n",
        )
}

/// `gen` gives the generator that judges a folder the base's copy of it and the formats that the change retires, and its note says which base.
///
/// Scenario: `gen --check` runs in git on the change above; the base, `main`, holds a release entry, and the commit that the change is measured from holds the folder's two schemas.
///
/// Expected behavior:
/// - it exits clean;
/// - it writes each of the base's two schemas into its copy, with the text that git gave;
/// - it starts the generator of `ordy-formats` once, with `--check`, `--base` the copy and `--retired output.v1`;
/// - the generator's note says that it judged the schemas against the folder at `0123456789ab`, where the change parted from `main`.
#[test]
fn gen_judges_a_folder_against_the_base_s_copy_of_it_and_says_which_base() {
    let fake = with_the_base_s_folder(changed());

    let ran = run("gen --check", &fake);

    assert_eq!(ran.exit, xtask::finding::Exit::Clean);
    assert_eq!(
        (
            fake.written(&format!("{COPY}/output.v1.json")),
            fake.written(&format!("{COPY}/description.v1.json"))
        ),
        (
            Some("{\"$id\":\"output.v1\"}\n".to_owned()),
            Some("{\"$id\":\"description.v1\"}\n".to_owned())
        )
    );
    assert_eq!(
        fake.lines("-p ordy-formats"),
        [format!("{CHECK} --base {COPY} --retired output.v1")]
    );
    assert_eq!(
        ran.err.first().map(String::as_str),
        Some(
            "note: `ordy-formats` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It judged the schemas against those of `crates/formats/schemas` at `0123456789ab`, where the change parted from the base `main`."
        )
    );
}

/// Before the first release, `gen` gives the generator no base, and its note says why.
///
/// Scenario: `gen --check` runs in git on the change above, on a base, `main`, that holds nothing at `releases`.
///
/// Expected behavior:
/// - it exits clean;
/// - it starts the generator of `ordy-formats` with `--check` alone;
/// - the generator's note says that it compared no schema, since the base holds nothing at `releases` and no reader of a format exists before the first release.
#[test]
fn before_the_first_release_gen_judges_no_schema_and_says_why() {
    let fake = released::holding(changed(), "main", &[]);

    let ran = run("gen --check", &fake);

    assert_eq!(ran.exit, xtask::finding::Exit::Clean);
    assert_eq!(fake.lines("-p ordy-formats"), [CHECK]);
    assert_eq!(
        ran.err.first().map(String::as_str),
        Some(
            "note: `ordy-formats` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It compared no schema with the one before the change: the base `main` holds nothing at `releases`, and before the first release no reader of a format exists."
        )
    );
}

/// Where neither `origin/main` nor `main` names a commit, `gen` judges no schema, never against the branch's own last commit, and its note names no base.
///
/// Scenario: `gen --check` runs in git on the change above, in a clone where neither `origin/main` nor `main` names a commit, so that the change is measured from `HEAD`, whose folder would be the change's own.
///
/// Expected behavior:
/// - it exits clean;
/// - it reads nothing of the base's tree, and starts the generator of `ordy-formats` with `--check` alone;
/// - the generator's note says that it judged no schema, since no base is known, and why.
#[test]
fn where_the_clone_knows_no_base_gen_judges_no_schema_and_says_so() {
    let fake = with_the_base_s_folder(changed())
        .answering("quiet main", exits(1, ""))
        .answering("quiet HEAD", exits(0, "fedcba9876543210fedc\n"));

    let ran = run("gen --check", &fake);

    assert_eq!(ran.exit, xtask::finding::Exit::Clean);
    assert!(!fake.ran("git ls-tree") && !fake.ran("git show"));
    assert_eq!(fake.lines("-p ordy-formats"), [CHECK]);
    assert_eq!(
        ran.err.first().map(String::as_str),
        Some(
            "note: `ordy-formats` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It judged no schema, since no base is known: neither `origin/main` nor `main` names a commit in this clone."
        )
    );
}
