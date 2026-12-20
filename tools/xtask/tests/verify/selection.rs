// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change of some crates runs, on a stand-in workspace as
//! `cargo metadata --no-deps` describes it: every test of each crate it
//! touches, and the doc tests leave out a crate with no library. Cargo's
//! output here is what it printed for the planted manifest, cut to the lines
//! `verify` reads.
//!
//! The stand-in workspace is a chain, `ordy-program` on `ordy-graph` on
//! `ordy-facts`, each named for its folder. `ordy-graph` keeps the unit
//! tests of `src/walk/` in `src/walk/tests.rs` and tests its surface in
//! `tests/reach.rs`; `ordy-facts` has a build script, and a test that runs
//! for five seconds. Each command line and each report of `cases/selection/`
//! is what a run of `verify` started and read there, the workspace's folder
//! written `/r`.
//!
//! Which crates the doc tests run on is in `selection/doctest.rs`, and what
//! a file that a crate's source reads runs, in `selection/reads.rs`.

mod doctest;
mod reads;

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, MANIFEST, exits, run};

/// The tree's tool and three stand-ins in a chain: the libraries
/// `ordy-facts` and `ordy-graph`, and the host `ordy-program`, a
/// binary alone. Each stand-in is as `cargo metadata --no-deps` printed it for
/// the stand-in workspace, cut to its name, its manifest, each dependency's
/// name, kind, rename and path, and each target's name and kind.
fn stand_ins() -> String {
    let pins = r#""metadata":{"pins":{"cargo-nextest":"0.9.152","uv":"0.13.6","reuse":"6.3.0"}}"#;
    format!(
        r#"{{"packages":[
        {{"name":"xtask","manifest_path":"{MANIFEST}","dependencies":[],"targets":[{{"name":"xtask","kind":["lib"]}},{{"name":"xtask","kind":["bin"]}},{{"name":"verify","kind":["test"]}}],{pins}}},
        {{"name":"ordy-facts","manifest_path":"/r/crates/contexts/engine/domain/facts/Cargo.toml","dependencies":[],"targets":[{{"name":"ordy_facts","kind":["lib"]}},{{"name":"long","kind":["test"]}},{{"name":"totals","kind":["test"]}},{{"name":"build-script-build","kind":["custom-build"]}}]}},
        {{"name":"ordy-graph","manifest_path":"/r/crates/contexts/engine/domain/graph/Cargo.toml","dependencies":[{{"name":"ordy-facts","kind":null,"rename":"facts","path":"/r/crates/contexts/engine/domain/facts"}}],"targets":[{{"name":"ordy_graph","kind":["lib"]}},{{"name":"reach","kind":["test"]}}]}},
        {{"name":"ordy-program","manifest_path":"/r/crates/hosts/program/Cargo.toml","dependencies":[{{"name":"ordy-graph","kind":null,"rename":"graph","path":"/r/crates/contexts/engine/domain/graph"}}],"targets":[{{"name":"ordy-program","kind":["bin"]}}]}}],
        "workspace_root":"/r","target_directory":"/r/target","version":1}}"#
    )
}

const FACTS: &str = "crates/contexts/engine/domain/facts/src/lib.rs";
const GRAPH: &str = "crates/contexts/engine/domain/graph/src/lib.rs";
const PROGRAM: &str = "crates/hosts/program/src/main.rs";
/// A source file of `ordy-graph` that only `src/walk/tests.rs` tests.
const STEPS: &str = "crates/contexts/engine/domain/graph/src/walk/steps.rs";
/// A source file of `ordy-graph` that only `tests/reach.rs` tests.
const REACH: &str = "crates/contexts/engine/domain/graph/src/walk/reach.rs";

/// What nextest reported for a fault in [`STEPS`].
const UNIT: &str = include_str!("cases/selection/unit.xml");
/// What nextest reported for a fault in [`REACH`].
const INTEGRATION: &str = include_str!("cases/selection/integration.xml");
/// What nextest reported once the timeout of its profile was cut.
const PROFILE: &str = include_str!("cases/selection/profile.xml");
/// Where nextest writes its report.
const REPORT: &str = "/r/target/nextest/verify/junit.xml";
/// The run of every test of the workspace, as `verify` started nextest.
const EVERY_TEST: &str = "cargo nextest run --workspace --profile verify --tool-config-file xtask:/r/tools/xtask/nextest.toml --tool-config-file xtask-store:/r/target/xtask/nextest-store.toml --user-config-file none --cargo-message-format json";

/// The run of every test of the crate `name`, as `verify` started nextest.
fn every_test_of(name: &str) -> String {
    format!(
        "cargo nextest run -p {name} --no-tests warn --profile verify --tool-config-file xtask:/r/tools/xtask/nextest.toml --tool-config-file xtask-store:/r/target/xtask/nextest-store.toml --user-config-file none --cargo-message-format json"
    )
}

/// The stand-in workspace with `path` changed, where nextest fails with
/// `report` when it runs every test of `ordy-graph`, and passes any
/// narrower run.
fn faulty(path: &str, report: &str) -> Fake {
    changed(&[path])
        .answering(&every_test_of("ordy-graph"), exits(100, ""))
        .with_file(REPORT, report)
}

/// The stand-in workspace in git, with `paths` changed against `main`; cargo
/// refuses the doc tests of `ordy-program` alone, as it refuses a crate
/// with no library. Its hubs, which the stage `guides` judges, are those of
/// `cases/selection/hubs.txt`.
fn changed(paths: &[&str]) -> Fake {
    let tracked: String = paths
        .iter()
        .map(|path| ["M\0", path, "\0"].concat())
        .collect();
    let refused = Answer::Exits(
        101,
        String::new(),
        "error: no library targets found in package `ordy-program`\n".to_owned(),
    );
    Fake::clean()
        .answering("cargo metadata", exits(0, &stand_ins()))
        .answering("cargo test --doc -p ordy-program", refused)
        .holding(include_str!("cases/selection/hubs.txt"))
        .in_git(&tracked, "")
}

fn note<'a>(err: &'a [String], stage: &str) -> Option<&'a str> {
    let head = format!("note: `{stage}` ");
    err.iter()
        .map(String::as_str)
        .find(|line| line.starts_with(&head))
}

/// The graph is read once for a change of some crates, and not for any other.
///
/// Scenario: `verify --fast` runs on the stand-in workspace for three changes: a source file of `ordy-facts`, which touches some crates; `README.md`, which touches none; and `Cargo.lock`, which touches every crate.
///
/// Expected behavior:
/// - each run exits clean;
/// - for the change of some crates, `cargo metadata` is started 2 times: in the folder that `verify` is started in, `.`, for what every stage knows, and then at the root, `/r`, for the graph;
/// - for each of the other two, `cargo metadata` is started 1 time, in `.`, and never at the root.
#[test]
fn the_graph_is_read_once_for_a_change_of_some_crates_and_not_for_any_other() {
    let some = changed(&[FACTS]);
    let none = changed(&["README.md"]);
    let every = changed(&["Cargo.lock"]);

    for (change, fake, reads, folders) in [
        ("some crates", &some, 2, vec![".", "/r"]),
        ("no crate", &none, 1, vec!["."]),
        ("every crate", &every, 1, vec!["."]),
    ] {
        assert_eq!(run("verify --fast", fake).exit, Exit::Clean, "{change}");
        assert_eq!(fake.lines("cargo metadata").len(), reads, "{change}");
        let started: Vec<String> = fake
            .folders("cargo metadata")
            .iter()
            .map(|folder| folder.display().to_string())
            .collect();
        assert_eq!(started, folders, "{change}");
    }
}

/// A fault that only the tests a folder's files share find is found.
///
/// Scenario: `src/walk/steps.rs` of `ordy-graph` is changed, and the test
/// in `src/walk/tests.rs` fails when nextest runs every test of
/// `ordy-graph`.
///
/// Expected behavior:
/// - `verify --base main` exits 1;
/// - its one finding is `[nextest]`, at the line of `src/walk/tests.rs` that
///   panicked;
/// - nextest is started once, on every test of `ordy-graph`.
#[test]
fn a_fault_that_only_the_tests_a_folder_shares_find_is_found() {
    let fake = faulty(STEPS, UNIT);

    let run = run("verify --base main", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[nextest] crates/contexts/engine/domain/graph/src/walk/tests.rs:8: The test `walk::tests::the_degree_counts_the_edges_that_leave` failed: assertion `left == right` failed. — fix: Run `cargo nextest run --workspace walk::tests::the_degree_counts_the_edges_that_leave` to read its output, and correct the test or the code."
        ]
    );
    assert_eq!(fake.lines("nextest run"), [every_test_of("ordy-graph")]);
}

/// A fault that only a crate's integration test finds is found.
///
/// Scenario: `src/walk/reach.rs` of `ordy-graph` is changed, and the test
/// in `tests/reach.rs` fails when nextest runs every test of `ordy-graph`.
///
/// Expected behavior:
/// - `verify --base main` exits 1;
/// - its one finding is `[nextest]`, at the line of `tests/reach.rs` that
///   panicked;
/// - nextest is started once, on every test of `ordy-graph`.
#[test]
fn a_fault_that_only_an_integration_test_finds_is_found() {
    let fake = faulty(REACH, INTEGRATION);

    let run = run("verify --base main", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[nextest] crates/contexts/engine/domain/graph/tests/reach.rs:8: The test `an_edge_leads_from_its_start_to_its_end` failed: assertion failed: reach(&[(1, 2)], 1, 2). — fix: Run `cargo nextest run --workspace an_edge_leads_from_its_start_to_its_end` to read its output, and correct the test or the code."
        ]
    );
    assert_eq!(fake.lines("nextest run"), [every_test_of("ordy-graph")]);
}

/// A changed test file, manifest or build script runs every test of its
/// crate.
///
/// Scenario: a file under `tests/` of `ordy-facts`, its manifest and its
/// build script are each the one changed path.
///
/// Expected behavior:
/// - each run exits clean;
/// - nextest is started once, on every test of `ordy-facts`, and the doc
///   tests of `ordy-facts` once.
#[test]
fn a_changed_test_file_manifest_or_build_script_runs_every_test_of_its_crate() {
    for file in ["tests/totals.rs", "Cargo.toml", "build.rs"] {
        let fake = changed(&[&format!("crates/contexts/engine/domain/facts/{file}")]);

        let run = run("verify --base main", &fake);

        assert_eq!(run.exit, Exit::Clean, "{file}");
        assert_eq!(
            fake.lines("nextest run"),
            [every_test_of("ordy-facts")],
            "{file}"
        );
        assert_eq!(
            fake.lines("cargo test --doc"),
            ["cargo test --doc -p ordy-facts --message-format json"],
            "{file}"
        );
    }
}

/// A change to nextest's configuration in the tool's folder runs every
/// crate's tests.
///
/// Scenario: `tools/xtask/nextest.toml` is the one changed path: the timeout
/// of its profile is cut, and nextest ends a test of `ordy-facts` that runs
/// for longer when it runs every test of the workspace.
///
/// Expected behavior:
/// - `verify --tests --base main` exits 1;
/// - its one finding is `[nextest]`, at the manifest of `ordy-facts`,
///   since no file of the stand-in declares the test, and says that nextest
///   ended it;
/// - nextest and the doc tests are each started once, over the whole
///   workspace.
#[test]
fn a_change_to_the_tool_s_nextest_configuration_runs_every_crate_s_tests() {
    let fake = changed(&["tools/xtask/nextest.toml"])
        .answering(EVERY_TEST, exits(100, ""))
        .with_file(REPORT, PROFILE);

    let run = run("verify --tests --base main", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[nextest] crates/contexts/engine/domain/facts/Cargo.toml:1: The test `a_long_count_ends` ran past the time that the profile `verify` of `tools/xtask/nextest.toml` gives a test, and nextest ended it. — fix: Read what `target/nextest/verify/junit.xml` holds of it, and make it end: bound each wait on a program, a file or a lock, and wait on no real time."
        ]
    );
    assert_eq!(fake.lines("nextest run"), [EVERY_TEST]);
    assert_eq!(
        fake.lines("cargo test --doc"),
        ["cargo test --doc --workspace --message-format json"]
    );
}

/// A change to one crate runs no test of another.
///
/// Scenario: a source file of `ordy-graph` is changed; `ordy-program`
/// depends on `ordy-graph`, `ordy-graph` on `ordy-facts`, and `xtask`
/// on neither.
///
/// Expected behavior:
/// - nextest and the doc tests are each started once, on `ordy-graph`;
/// - no command line chooses `ordy-facts`, `ordy-program`, `xtask` or
///   the whole workspace.
#[test]
fn a_change_to_one_crate_runs_no_test_of_another() {
    let fake = changed(&[GRAPH]);

    let run = run("verify --base main", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(fake.lines("nextest run"), [every_test_of("ordy-graph")]);
    assert_eq!(
        fake.lines("cargo test --doc"),
        ["cargo test --doc -p ordy-graph --message-format json"]
    );
    for other in [
        "-p ordy-facts",
        "-p ordy-program",
        "-p xtask",
        "--workspace",
        "fmt --all",
    ] {
        assert!(!fake.ran(other), "{other}");
    }
}

/// A change to a document alone runs no test, and each test stage says why.
///
/// Scenario: `README.md` is the one changed path.
///
/// Expected behavior:
/// - `verify --base main` exits clean, and starts neither nextest nor the
///   doc tests;
/// - the note of each says that the change touches no crate and no file of
///   the workspace's build.
#[test]
fn a_change_to_a_document_alone_runs_no_test_and_each_test_stage_says_why() {
    let fake = changed(&["README.md"]);

    let run = run("verify --base main", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(!fake.ran("nextest run") && !fake.ran("cargo test"));
    for stage in ["nextest", "doctest"] {
        let why = format!(
            "note: `{stage}` did not run. The change touches no Rust crate and no file of the workspace's build."
        );
        assert_eq!(note(&run.err, stage), Some(why.as_str()));
    }
}

/// `--all` runs every stage over the whole workspace, and says that it was
/// asked to.
///
/// Scenario: `README.md` is the one changed path, and `verify --all --base
/// main` runs.
///
/// Expected behavior:
/// - the first note says that `--all` asked for every stage, and gives the
///   change against `main`: the commit it is measured from and its one path;
/// - each stage is started once, over the whole workspace;
/// - no stage has a note that it did not run.
#[test]
fn all_runs_every_stage_over_the_whole_workspace_and_says_that_it_was_asked_to() {
    let fake = changed(&["README.md"]);

    let run = run("verify --all --base main", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.err.first().map(String::as_str),
        Some(
            "note: `--all` asks for every stage over the whole workspace; the change against `main`, from `0123456789ab`, holds 1 path(s), which the stages that judge a change against its base read. Every stage runs."
        )
    );
    for (stage, started) in [
        ("cargo fmt", "cargo fmt --all --check -- --color never"),
        (
            "cargo clippy",
            "cargo clippy --workspace --all-targets --message-format json -- -D warnings",
        ),
        (
            "cargo doc",
            "cargo doc --workspace --no-deps --message-format json",
        ),
        (
            "reuse lint",
            "uvx --from reuse[charset-normalizer]==6.3.0 reuse lint --lines",
        ),
        ("nextest run", EVERY_TEST),
        (
            "cargo test --doc",
            "cargo test --doc --workspace --message-format json",
        ),
    ] {
        assert_eq!(fake.lines(stage), [started], "{stage}");
    }
    assert!(run.err.iter().all(|line| !line.contains("did not run")));
}

/// What clippy printed on standard error for three dependencies by path that
/// nothing uses, in one manifest of a stand-in workspace.
const UNUSED: &str = "error: unused dependency `alpha`
  --> crates/contexts/engine/domain/graph/Cargo.toml:15:1
   |
15 | alpha = { path = \"../../../../utils/alpha\" }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `deny` in `[lints]`
help: consider removing the dependency on `alpha`
error: unused dependency `beta`
  --> crates/contexts/engine/domain/graph/Cargo.toml:16:1
   |
16 | beta = { path = \"../../../../utils/beta\" }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: consider removing the dependency on `beta`
error: unused dependency `gamma`
  --> crates/contexts/engine/domain/graph/Cargo.toml:17:1
   |
17 | gamma = { path = \"../../../../utils/gamma\" }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: consider removing the dependency on `gamma`
error: could not finalize `graph` (manifest) due to 3 previous errors
";

/// Three unused dependencies of one manifest are three lines, under one id.
///
/// Scenario: `verify --fast` runs on a machine where Clippy exits 101 with `UNUSED` on standard error: what it printed for three dependencies by path that nothing uses, `alpha`, `beta` and `gamma`, on lines 15, 16 and 17 of one manifest. Cargo names the lint, `cargo::unused_dependencies`, under the first of them alone.
///
/// Expected behavior:
/// - it exits 1;
/// - standard output holds three lines, one for each dependency in that order: each is `[cargo::unused_dependencies]` at that dependency's line of `crates/contexts/engine/domain/graph/Cargo.toml`, names it, and gives the fix to remove it.
#[test]
fn three_unused_dependencies_of_one_manifest_are_three_lines_under_one_id() {
    let fake = Fake::clean().answering(
        "cargo clippy",
        Answer::Exits(101, String::new(), UNUSED.to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    let manifest = "crates/contexts/engine/domain/graph/Cargo.toml";
    assert_eq!(
        run.out,
        [("alpha", 15), ("beta", 16), ("gamma", 17)].map(|(name, line)| format!(
            "[cargo::unused_dependencies] {manifest}:{line}: Unused dependency `{name}`. — fix: Consider removing the dependency on `{name}`."
        ))
    );
}
