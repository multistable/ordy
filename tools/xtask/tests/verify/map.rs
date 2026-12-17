// SPDX-License-Identifier: MIT OR Apache-2.0
//! The map lint, each of its ids with a stand-in workspace that must fail,
//! and one clean stand-in that holds every exception and must pass. Each case
//! under `cases/map/` holds what cargo printed in that workspace, what
//! `verify --fast` printed there, and its manifests; the fake machine answers
//! with them, and the run must print what the real one printed. Which crate
//! a section of the map or a dependency names is in `map/places.rs`, what
//! the stage does around the judgments in `map/stage.rs`, and that each
//! wrapper of ours that `deny.toml` names is placed in `map/wrappers.rs`.

mod places;
mod stage;
mod wrappers;

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, MAP, Run, exits, heads, run};

/// The command line whose answer a case of the dependencies' policy records.
const DENY: &str =
    "cargo deny --offline --format json --config deny.toml check licenses bans sources";

/// Returns the fake machine of a recorded case, and what `verify --fast`
/// printed in it. A case is a comment that says what it is, then sections,
/// each `=== <title>` and its body: what `cargo metadata` printed, what
/// `verify --fast` printed, what cargo-deny printed on standard error with
/// its exit in the title, and each file under its path: the manifests, and
/// the policy that the run was made under.
pub(crate) fn planted(case: &str) -> (Fake, Vec<String>) {
    let mut fake = Fake::clean();
    let mut printed = Vec::new();
    for section in case.split("=== ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if title == "cargo metadata --format-version 1 --no-deps" {
            fake = fake.answering("cargo metadata", exits(0, body));
        } else if title == "verify --fast" {
            printed = body.lines().map(str::to_owned).collect();
        } else if let Some(code) = title
            .strip_prefix(DENY)
            .and_then(|rest| rest.strip_prefix(": exit "))
        {
            let code = code.parse().unwrap_or(1);
            fake = fake.answering(DENY, Answer::Exits(code, String::new(), body.to_owned()));
        } else {
            fake = fake.with_file(&format!("/r/{title}"), body);
        }
    }
    (fake, printed)
}

/// Runs `verify --fast` on a recorded case; returns the run, and what the
/// real run printed.
pub(crate) fn replayed(case: &str) -> (Run, Vec<String>) {
    let (fake, printed) = planted(case);

    let run = run("verify --fast", &fake);

    (run, printed)
}

/// The lines of a recorded manifest, from a case's text.
pub(crate) fn manifest<'c>(case: &'c str, path: &str) -> Vec<&'c str> {
    case.split(&format!("=== {path}\n"))
        .nth(1)
        .and_then(|rest| rest.split("=== ").next())
        .unwrap_or_default()
        .lines()
        .collect()
}

/// MAP-001: a crate depends only on what its row, its layer and the map of contexts give it.
///
/// Scenario: a stand-in workspace where `graph` depends on `facts`, on `run` and on `rules`; `rules` on `impact`; `run` on the face `cli` and on the session's `session`; `compat` on `run`; `session` on the engine's `ports`; the session's `transcripts` on the engine's `run`; the face `cli` on `fold`; and `ports`, in its tests, on `run`. Each dependency sits from line 16 of its manifest, in the order given.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - every dependency but `graph` on `facts` is one `MAP-001` finding at its own line: an upward one from `graph` to `run` (line 17), `graph` on `rules` (line 18), `rules` on `impact`, the engine on a face and on the session, a crate of its own layer that the map does not name, the session's domain on a layer above it, the session on a layer of the engine that the map of contexts does not give it, a face on a row that its row's list does not hold, and an upward one in tests.
#[test]
fn map_001_a_crate_depends_only_on_what_its_row_its_layer_and_the_contexts_give() {
    let (run, printed) = replayed(include_str!("cases/map/map-001.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-001] crates/contexts/engine/application/compat/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/application/run/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/application/run/Cargo.toml:17",
            "[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:17",
            "[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:18",
            "[MAP-001] crates/contexts/engine/domain/rules/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/ports/ports/Cargo.toml:16",
            "[MAP-001] crates/contexts/session/domain/session/Cargo.toml:16",
            "[MAP-001] crates/contexts/session/infrastructure/transcripts/Cargo.toml:16",
            "[MAP-001] crates/faces/cli/Cargo.toml:16",
        ]
    );
}

/// MAP-001 gives, for each kind of refusal, the list that refused it.
///
/// Scenario: the recorded lines of the same stand-in are read for what each says after "and".
///
/// Expected behavior:
/// - the engine on the session: the engine depends on nothing of another context;
/// - the session on the engine's application: of another context the session may depend only on the engine's ports and domain;
/// - a layer with an empty list, and a layer with a list of its own, each named with what the crate's own section adds;
/// - a face on `mechanisms`: its row's own list;
/// - `ports` on `run` in its tests: the same words as outside tests, with "in its tests".
#[test]
fn map_001_names_the_list_that_refused_each_dependency() {
    let (_, printed) = planted(include_str!("cases/map/map-001.txt"));
    let said = |head: &str| -> String {
        printed
            .iter()
            .find_map(|line| line.strip_prefix(head))
            .and_then(|rest| rest.split(" — fix: ").next())
            .unwrap_or_default()
            .to_owned()
    };

    assert_eq!(
        said("[MAP-001] crates/contexts/engine/application/run/Cargo.toml:17: "),
        "`run`, in layer `application` of context `engine`, depends on `session`, in layer `domain` of context `session`, and context `engine` depends on nothing of another context."
    );
    assert_eq!(
        said("[MAP-001] crates/contexts/session/infrastructure/transcripts/Cargo.toml:16: "),
        "`transcripts`, in layer `infrastructure` of context `session`, depends on `run`, in layer `application` of context `engine`, and of another context, context `session` may depend only on `engine.ports` and `engine.domain`."
    );
    assert_eq!(
        said("[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:17: "),
        "`graph`, in layer `domain` of context `engine`, depends on `run`, in layer `application` of context `engine`, and layer `domain` may depend on no other layer and on no row; `graph` may also depend on `facts` and `spelling`."
    );
    assert_eq!(
        said("[MAP-001] crates/contexts/engine/application/run/Cargo.toml:16: "),
        "`run`, in layer `application` of context `engine`, depends on `cli`, in row `faces`, and layer `application` may depend only on `ports`, `domain`, `formats`, `mechanisms` and `utils`; `run` may also depend on `compat`."
    );
    assert_eq!(
        said("[MAP-001] crates/faces/cli/Cargo.toml:16: "),
        "`cli`, in row `faces`, depends on `fold`, in row `mechanisms`, and row `faces` may depend only on `contexts`, `formats` and `utils`."
    );
    assert_eq!(
        said("[MAP-001] crates/contexts/engine/ports/ports/Cargo.toml:16: "),
        "`ports`, in layer `ports` of context `engine`, depends in its tests on `run`, in layer `application` of context `engine`, and layer `ports` may depend only on `domain` and `utils`."
    );
}

/// MAP-001: the one order of the domain holds from each side.
///
/// Scenario: a stand-in workspace where `graph` depends on `measures` and on `impact`, `measures` on `rules`, and `impact` on `rules` and on `measures`: each a crate of the domain that the order puts after it, or beside it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - each of the five dependencies is one `MAP-001` finding at its own line, so `impact` on `rules` is refused as `rules` on `impact` is.
#[test]
fn map_001_the_domain_s_order_holds_from_each_side() {
    let (run, printed) = replayed(include_str!("cases/map/map-001-order.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:17",
            "[MAP-001] crates/contexts/engine/domain/impact/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/domain/impact/Cargo.toml:17",
            "[MAP-001] crates/contexts/engine/domain/measures/Cargo.toml:16",
        ]
    );
}

/// MAP-001 names both crates, their places and the list that refused the dependency.
///
/// Scenario: the recorded lines of `rules` on `impact` and of `graph` on `rules` are read.
///
/// Expected behavior:
/// - `rules` on `impact` says that the map names `measures`, `graph` and `facts` for `rules`, and so not `impact`;
/// - `graph` on `rules` says that the map names `facts` and `spelling` for `graph`.
#[test]
fn map_001_says_which_crates_of_its_own_layer_the_map_names() {
    let (_, printed) = planted(include_str!("cases/map/map-001.txt"));

    assert!(printed.contains(&"[MAP-001] crates/contexts/engine/domain/rules/Cargo.toml:16: `rules`, in layer `domain` of context `engine`, depends on `impact`, in layer `domain` of context `engine`, and a crate depends on a crate of its own layer only where its `may_also_depend_on` in `crates/map.toml` names that crate, and that of `rules` names `measures`, `graph` and `facts`. — fix: Remove the dependency, or move what `rules` needs into a crate that it may depend on. `crates/map.toml` says what each row, context and layer may depend on.".to_owned()));
    assert!(printed.iter().any(|line| line.starts_with("[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:18: `graph`, in layer `domain` of context `engine`, depends on `rules`,") && line.contains("and that of `graph` names `facts` and `spelling`.")));
}

/// The clean stand-in gives no finding, with every exception of the map in it.
///
/// Scenario: a stand-in workspace of twenty-one crates, each in the folder that the map gives it: the domain in its one order, `run` on `compat`, `parse-ruff` on `fold`, `recordings-files` on `formats`, the session on the engine's domain and ports, a face on `run` and `formats`, a host on everything below it, `replay` on `formats`, a crate of each row and layer that may depend on `utils` on `paths`, and `run` on `ports-suites`, a crate of the ports whose word holds `-suite` and does not end with it; and in tests alone, `run` and the face `cli` on `parse-ruff`, four crates on `ports-suite`, `ports` itself among them, and two on the tool `model`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding;
/// - the case does hold the exceptions: `parse-ruff` is declared under `[dev-dependencies]` of `run` and of `cli`;
/// - and it holds the tree's own way of naming a crate of the workspace: the host declares `cli.workspace = true`.
#[test]
fn the_clean_stand_in_with_every_exception_gives_no_finding() {
    let case = include_str!("cases/map/map-control.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), Vec::<String>::new());

    for path in [
        "crates/contexts/engine/application/run/Cargo.toml",
        "crates/faces/cli/Cargo.toml",
    ] {
        let lines = manifest(case, path);
        let tests = lines
            .iter()
            .position(|line| *line == "[dev-dependencies]")
            .unwrap_or(lines.len());
        assert!(
            lines
                .iter()
                .skip(tests)
                .any(|line| line.starts_with("parse-ruff = ")),
            "{path}"
        );
    }
    assert!(manifest(case, "crates/hosts/ordy/Cargo.toml").contains(&"cli.workspace = true"));
}

/// MAP-002: a crate in no row's folder, in no layer, in an unlisted tool's folder, or not named for its folder.
///
/// Scenario: a stand-in workspace with a crate in `crates/glossary`, one in `crates/contexts/engine/store`, one in `tools/helper`, and `ordy-path` in `crates/utils/paths`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - each is one `MAP-002` finding on the first line of its own manifest;
/// - the face `cli`, which sits in its row's folder under its own name, gives none.
#[test]
fn map_002_a_crate_in_no_row_layer_or_tool_and_a_folder_not_named_for_it() {
    let (run, printed) = replayed(include_str!("cases/map/map-002-places.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-002] crates/contexts/engine/store/Cargo.toml:1",
            "[MAP-002] crates/glossary/Cargo.toml:1",
            "[MAP-002] crates/utils/paths/Cargo.toml:1",
            "[MAP-002] tools/helper/Cargo.toml:1",
        ]
    );
}

/// MAP-002: the list of members and the folders agree.
///
/// Scenario: the root manifest names `crates/formats` on line 11, the pattern `crates/utils/*` on line 12 and `./crates/formats` again on line 13, and the disk holds a crate in `crates/faces/cli` that no entry names.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - the pattern is a finding on line 12 of the root manifest, and the repeat on line 13;
/// - the crate that no entry names is a finding on its own manifest.
#[test]
fn map_002_members_names_a_crate_twice_by_a_pattern_and_misses_one() {
    let (run, printed) = replayed(include_str!("cases/map/map-002-members.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-002] Cargo.toml:12",
            "[MAP-002] Cargo.toml:13",
            "[MAP-002] crates/faces/cli/Cargo.toml:1",
        ]
    );
}

/// MAP-002: a tool depends only on what the map lists, and nothing depends on a tool outside tests.
///
/// Scenario: `replay` depends on `fold`, which its list does not hold, and in its tests on `model`, which it does not hold either, by the tree's map with `[tool.replay]`'s list as the case was recorded under; the host depends on `replay`; `graph` depends on `model` outside its tests; and `measures` depends on `model` in its tests while it has an example.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - each is one `MAP-002` finding where its manifest declares the dependency: line 16, and line 19 for the tests of `replay`;
/// - the finding on `measures` says that Cargo gives its example the tests' dependency.
#[test]
fn map_002_the_tools_depend_only_on_what_the_map_lists_and_nothing_depends_on_them() {
    let case = include_str!("cases/map/map-002-tools.txt");
    let (fake, printed) = planted(case);

    let run = run(
        "verify --fast",
        &fake.with_file(MAP.0, &places::as_recorded()),
    );

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-002] crates/contexts/engine/domain/graph/Cargo.toml:16",
            "[MAP-002] crates/contexts/engine/domain/measures/Cargo.toml:16",
            "[MAP-002] crates/hosts/ordy/Cargo.toml:16",
            "[MAP-002] tools/replay/Cargo.toml:16",
            "[MAP-002] tools/replay/Cargo.toml:19",
        ]
    );
    assert!(printed.contains(&"[MAP-002] crates/contexts/engine/domain/measures/Cargo.toml:16: `measures` depends in its tests on `model`, the tool in `tools/ordy-model`, and Cargo gives its example `demo` that dependency too, while a crate depends on that tool in its tests alone. — fix: Move the example `demo` to a crate whose tests do not depend on `model`, or remove it.".to_owned()));
}

/// MAP-003: of a context, a face depends on a crate of its application alone, and of the engine's on `run` alone.
///
/// Scenario: the face `cli` depends on the domain crate `graph` on line 16, on `compat` on line 17, and in its tests on `ports` on line 20; the host depends on `compat` on line 16; and so does `runner`, a crate of the engine's application whose word opens with `run`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - the face's three dependencies are each one `MAP-003` finding at its line, in tests too;
/// - the one on `compat` says that only the crate at `engine.application.run` may depend on it, and how to reach it;
/// - the host's dependency on `compat`, and that of `runner`, are refused in the same words under `MAP-001`: a host is given every layer of a context, and `runner` is not `run`.
#[test]
fn map_003_a_face_never_depends_on_a_domain_crate_nor_on_compat() {
    let case = include_str!("cases/map/map-003.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-001] crates/contexts/engine/application/runner/Cargo.toml:16",
            "[MAP-003] crates/faces/cli/Cargo.toml:16",
            "[MAP-003] crates/faces/cli/Cargo.toml:17",
            "[MAP-003] crates/faces/cli/Cargo.toml:20",
            "[MAP-001] crates/hosts/ordy/Cargo.toml:16",
        ]
    );
    assert!(printed.contains(&"[MAP-003] crates/faces/cli/Cargo.toml:17: `cli`, in row `faces`, depends on `compat`, in layer `application` of context `engine`, and only `engine.application.run` may depend on `compat`. — fix: Remove the dependency, and reach what `cli` needs of `compat` through `engine.application.run`.".to_owned()));
    assert!(printed.contains(&"[MAP-001] crates/hosts/ordy/Cargo.toml:16: `ordy`, in row `hosts`, depends on `compat`, in layer `application` of context `engine`, and only `engine.application.run` may depend on `compat`. — fix: Remove the dependency, and reach what `ordy` needs of `compat` through `engine.application.run`.".to_owned()));
}

/// MAP-004: `facts` depends on no crate of the workspace.
///
/// Scenario: `facts` depends on `fold` on line 16, and in its tests on the tool `model` on line 19.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - each is one `MAP-004` finding at its line: the tests' too, though any other crate may depend on `model` there.
#[test]
fn map_004_facts_depends_on_no_crate_of_the_workspace_in_its_tests_either() {
    let (run, printed) = replayed(include_str!("cases/map/map-004.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-004] crates/contexts/engine/domain/facts/Cargo.toml:16",
            "[MAP-004] crates/contexts/engine/domain/facts/Cargo.toml:19",
        ]
    );
}

/// MAP-005: `formats`, and every crate of `mechanisms` and of `utils`, depends on no crate of the workspace.
///
/// Scenario: `formats` and `fold` each depend on the crate `paths` of `utils`; `fold` also depends on `formats`, declared on line 17 as `formats.workspace = true`, through the root manifest's own table; `clock`, of `utils` too, depends on `paths` in its tests; `timer` declares `paths` twice, for `cfg(unix)` on line 16 and for `cfg(windows)` on line 19; and `stamp` declares it three times, on lines 16, 19 and 22, under targets that its manifest spells otherwise than cargo prints them: `cfg(target_os="linux")`, `cfg(all(unix,not(target_os="macos")))` and `cfg( unix )`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - each is one `MAP-005` finding at the line that declares it: line 16, and line 17 for the one declared through the workspace's table;
/// - the two declarations of `timer` are two findings, each on its own line;
/// - the three of `stamp` are three findings, each on its own line, though no table of its manifest carries cargo's spelling of the target.
#[test]
fn map_005_formats_mechanisms_and_utils_depend_on_no_crate_of_the_workspace() {
    let case = include_str!("cases/map/map-005.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-005] crates/formats/Cargo.toml:16",
            "[MAP-005] crates/mechanisms/fold/Cargo.toml:16",
            "[MAP-005] crates/mechanisms/fold/Cargo.toml:17",
            "[MAP-005] crates/utils/clock/Cargo.toml:16",
            "[MAP-005] crates/utils/stamp/Cargo.toml:16",
            "[MAP-005] crates/utils/stamp/Cargo.toml:19",
            "[MAP-005] crates/utils/stamp/Cargo.toml:22",
            "[MAP-005] crates/utils/timer/Cargo.toml:16",
            "[MAP-005] crates/utils/timer/Cargo.toml:19",
        ]
    );
    let timer = manifest(case, "crates/utils/timer/Cargo.toml");
    assert_eq!(timer.get(14), Some(&"[target.'cfg(unix)'.dependencies]"));
    assert_eq!(timer.get(17), Some(&"[target.'cfg(windows)'.dependencies]"));
    let stamp = manifest(case, "crates/utils/stamp/Cargo.toml");
    assert_eq!(
        stamp.get(14),
        Some(&"[target.'cfg(target_os=\"linux\")'.dependencies]")
    );
    assert_eq!(
        stamp.get(17),
        Some(&"[target.'cfg(all(unix,not(target_os=\"macos\")))'.dependencies]")
    );
    assert_eq!(stamp.get(20), Some(&"[target.'cfg( unix )'.dependencies]"));
    assert!(case.contains(r#""target":"cfg(all(unix, not(target_os = \"macos\")))""#));
    assert_eq!(
        manifest(case, "crates/mechanisms/fold/Cargo.toml").get(16),
        Some(&"formats.workspace = true")
    );
}

/// MAP-007: only a host depends on `infrastructure`, and the exception holds in tests alone.
///
/// Scenario: `run` and the face `cli` each depend on `parse-ruff` outside their tests; `compat` depends on it in its tests, and so does `runner`, whose word opens with `run`, and `ports-suite` on `tree-git` in its tests, none of which the exception names; and the face `python` depends on `parse-ruff` in its tests while it has an example.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - each is one `MAP-007` finding at line 16 of its manifest;
/// - the findings on `parse-ruff` say whose tests alone may depend on it, and the example's says that Cargo gives it the tests' dependency.
#[test]
fn map_007_only_a_host_depends_on_infrastructure() {
    let case = include_str!("cases/map/map-007.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-007] crates/contexts/engine/application/compat/Cargo.toml:16",
            "[MAP-007] crates/contexts/engine/application/run/Cargo.toml:16",
            "[MAP-007] crates/contexts/engine/application/runner/Cargo.toml:16",
            "[MAP-007] crates/contexts/engine/ports/ports-suite/Cargo.toml:16",
            "[MAP-007] crates/faces/cli/Cargo.toml:16",
            "[MAP-007] crates/faces/python/Cargo.toml:16",
        ]
    );
    assert!(printed.contains(&"[MAP-007] crates/faces/cli/Cargo.toml:16: `cli`, in row `faces`, depends on `parse-ruff`, in layer `infrastructure` of context `engine`, and only row `hosts` may depend on layer `infrastructure`. The tests of the crate `run` of context `engine` and of a crate of row `faces` alone may depend on `parse-ruff`. — fix: Depend on the port that `parse-ruff` implements, and let a host pass `parse-ruff` in.".to_owned()));
    assert!(printed.contains(&"[MAP-007] crates/faces/python/Cargo.toml:16: `python` depends in its tests on `parse-ruff`, and Cargo gives its example `demo` that dependency too, while only tests may reach `parse-ruff`. — fix: Move the example `demo` to a crate whose tests do not depend on `parse-ruff`, or remove it.".to_owned()));
}

/// MAP-012: `ports-suite` is only ever a test's dependency.
///
/// Scenario: `run` and the host each depend on `ports-suite` outside their tests, and `compat` in its build script; so does the session's domain crate, which could not depend on it in its tests either; `ports` depends on it in its tests while it has an example; and `ports-suite` itself depends on `ports`, its own port, and on `trees`, another.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - `run`, the host and `compat` are each one `MAP-012` finding at line 16 of its manifest, though each may depend on it in its tests; the one of `compat` says "in its build script";
/// - `ports` is `MAP-012` too: Cargo gives its example the tests' dependency;
/// - the session's crate is `MAP-001`: moving the dependency to its tests would not mend it;
/// - the suite's dependency on a port that is not its own is `MAP-001`, at line 17, and its dependency on its own port is none.
#[test]
fn map_012_a_suite_is_only_ever_a_test_s_dependency() {
    let case = include_str!("cases/map/map-012.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-012] crates/contexts/engine/application/compat/Cargo.toml:16",
            "[MAP-012] crates/contexts/engine/application/run/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/ports/ports-suite/Cargo.toml:17",
            "[MAP-012] crates/contexts/engine/ports/ports/Cargo.toml:16",
            "[MAP-001] crates/contexts/session/domain/session/Cargo.toml:16",
            "[MAP-012] crates/hosts/ordy/Cargo.toml:16",
        ]
    );
    assert!(printed.contains(&"[MAP-012] crates/contexts/engine/application/compat/Cargo.toml:16: `compat` depends in its build script on `ports-suite`, a suite by its name, and a suite is only ever a test's dependency. — fix: Move `ports-suite` from `[build-dependencies]` to `[dev-dependencies]`.".to_owned()));
    assert!(printed.contains(&"[MAP-012] crates/contexts/engine/ports/ports/Cargo.toml:16: `ports` depends in its tests on `ports-suite`, and Cargo gives its example `demo` that dependency too, while a suite is only ever a test's dependency. — fix: Move the example `demo` to a crate whose tests do not depend on `ports-suite`, or remove it.".to_owned()));
}

/// A dependency declared under another key than its crate's name is found at that key.
///
/// Scenario: line 16 of the recorded manifest of `cli` declares the crate `ordy-graph` under the key `graph`.
///
/// Expected behavior:
/// - the finding is at line 16, and names the crate by its word, `graph`.
#[test]
fn a_renamed_dependency_is_found_at_its_own_key() {
    let case = include_str!("cases/map/map-003.txt");
    let (_, printed) = planted(case);

    assert!(printed.iter().any(|line| line.starts_with(
        "[MAP-003] crates/faces/cli/Cargo.toml:16: `cli`, in row `faces`, depends on `graph`,"
    )));
    assert_eq!(
        manifest(case, "crates/faces/cli/Cargo.toml").get(15),
        Some(
            &"graph = { path = \"../../contexts/engine/domain/graph\", package = \"ordy-graph\" }"
        )
    );
}
