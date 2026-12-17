// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which crate a section of the map, a tool's list or a dependency names: the
//! one at its place, never one of the same word elsewhere; and for a
//! dependency with no path, the member of its name only where it can be that
//! member. Each case was recorded from a real run, as those of `map.rs` are;
//! the last test alone judges one by a map changed by hand.

use xtask::finding::Exit;

use crate::fake::{MAP, heads, run};
use crate::map::{manifest, planted, replayed};

/// Returns the tree's map with the list of `[tool.replay]` as the recorded
/// cases of the tools were recorded under: `formats` alone.
pub(crate) fn as_recorded() -> String {
    MAP.1.replacen(
        "may_depend_on = [\"formats\", \"tools.ordy-model\"]",
        "may_depend_on = [\"formats\"]",
        1,
    )
}

/// A crate of the workspace that another declares by its version alone is judged as the crate it is.
///
/// Scenario: the face `cli` declares `ordy-graph = "0.1.0"` on line 16, with no path, and the root manifest patches the registry's `ordy-graph` to the workspace's own crate.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - the dependency is one `MAP-003` finding at line 16, as it would be by its path.
#[test]
fn a_crate_of_the_workspace_declared_by_its_version_is_judged_as_that_crate() {
    let case = include_str!("../cases/map/map-003-version.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[MAP-003] crates/faces/cli/Cargo.toml:16"]
    );
    assert_eq!(
        manifest(case, "crates/faces/cli/Cargo.toml").get(15),
        Some(&"ordy-graph = \"0.1.0\"")
    );
}

/// A crate's own section of the map applies at its one place, and to no crate of the same word elsewhere.
///
/// Scenario: in one stand-in, a face named `run` depends on `compat`, and a face named `parse-ruff` on `fold`; in another, a crate named `run` in the session's application depends on the engine's `compat`, the session's own `graph` on the session's own `facts`, and that `facts` on the engine's `measures`.
///
/// Expected behavior:
/// - in each stand-in, the run prints what the real run printed, and exits with findings;
/// - the face `run` is not the `run` that may depend on `compat`: `MAP-003`;
/// - the face `parse-ruff` is not the adapter that may depend on `fold`: `MAP-001`, by its row's list;
/// - the session's `run` is not the engine's: `MAP-001`;
/// - the session's `graph` has no section, so the engine's order gives it nothing: `MAP-001`;
/// - the session's `facts` is not the crate that depends on nothing of the workspace: its dependency on the engine's domain is allowed, and gives no finding.
#[test]
fn a_crate_s_own_section_applies_at_its_one_place() {
    let (faces, faces_printed) = replayed(include_str!("../cases/map/map-sections-faces.txt"));
    let (session, session_printed) =
        replayed(include_str!("../cases/map/map-sections-session.txt"));

    assert_eq!(faces.out, faces_printed);
    assert_eq!(faces.exit, Exit::Findings);
    assert_eq!(session.out, session_printed);
    assert_eq!(session.exit, Exit::Findings);
    assert_eq!(
        heads(&faces.out),
        [
            "[MAP-001] crates/faces/parse-ruff/Cargo.toml:16",
            "[MAP-003] crates/faces/run/Cargo.toml:16",
        ]
    );
    assert_eq!(
        heads(&session.out),
        [
            "[MAP-001] crates/contexts/session/application/run/Cargo.toml:16",
            "[MAP-001] crates/contexts/session/domain/graph/Cargo.toml:16",
        ]
    );
}

/// A crate asked of the registry under a tool's name is not the tool.
///
/// Scenario: a clean stand-in in which the host depends by a version on two crates named `ordy-model` and `replay`, as two tools of the workspace are. Stand-ins outside the workspace, given by a patch, answer for the registry, and cargo describes each dependency with no path.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding: a tool is never published, so a dependency with no path is never one;
/// - the case does hold them: the host declares `ordy-model = "0.2.0"` and `replay = "0.2.0"`, and the workspace holds `tools/ordy-model` and `tools/replay`.
#[test]
fn a_crate_asked_of_the_registry_under_a_tool_s_name_is_not_the_tool() {
    let case = include_str!("../cases/map/map-version-tool-names.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), Vec::<String>::new());

    let host = manifest(case, "crates/hosts/ordy/Cargo.toml");
    assert!(host.contains(&"ordy-model = \"0.2.0\""));
    assert!(host.contains(&"replay = \"0.2.0\""));
    assert!(manifest(case, "tools/ordy-model/Cargo.toml").contains(&"name = \"ordy-model\""));
    assert!(manifest(case, "tools/replay/Cargo.toml").contains(&"name = \"replay\""));
}

/// A crate's own release, asked of the registry, is not the crate.
///
/// Scenario: a clean stand-in in which `formats`, which depends on no crate of the workspace, and the face `cli` each depend in their tests on an earlier release of themselves, under the key `released`. Stand-ins outside the workspace, given by a patch, answer for the registry, and cargo describes each dependency with no path.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding: neither `MAP-005` for `formats` nor `MAP-001` for `cli`;
/// - the case does hold them: each declares `released` as its own package at `0.0.9`.
#[test]
fn a_crate_s_own_release_is_not_the_crate() {
    let case = include_str!("../cases/map/map-version-own-release.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), Vec::<String>::new());

    assert!(
        manifest(case, "crates/formats/Cargo.toml")
            .contains(&"released = { package = \"ordy-formats\", version = \"0.0.9\" }")
    );
    assert!(
        manifest(case, "crates/faces/cli/Cargo.toml")
            .contains(&"released = { package = \"ordy-cli\", version = \"0.0.9\" }")
    );
}

/// A tool's list, and the exception of the parser, each name a crate at its place.
///
/// Scenario: a stand-in in which `replay` depends on a crate named `formats` that sits in the row `utils`, and the face `cli` and `run` each depend in their tests on a crate named `parse-ruff` that sits in the session's infrastructure, judged by the tree's map with `[tool.replay]`'s list as the case was recorded under.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - `replay` is `MAP-002`: its list names the row `formats`, and the finding says where the crate it depends on sits, and where the one it may depend on does;
/// - `cli` and `run` are each `MAP-007`: the exception is the engine's parser's, and the session's has none.
#[test]
fn a_tool_s_list_and_the_parser_s_exception_name_a_crate_at_its_place() {
    let case = include_str!("../cases/map/map-sections-places.txt");
    let (fake, printed) = planted(case);

    let run = run("verify --fast", &fake.with_file(MAP.0, &as_recorded()));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-007] crates/contexts/engine/application/run/Cargo.toml:16",
            "[MAP-007] crates/faces/cli/Cargo.toml:16",
            "[MAP-002] tools/replay/Cargo.toml:16",
        ]
    );
    assert!(printed.contains(&"[MAP-002] tools/replay/Cargo.toml:16: The tool `replay` depends on `formats`, in row `utils`, and the tool `replay` may depend only on `formats`. — fix: Remove the dependency: `[tool.replay]` in `crates/map.toml` lists what `replay` may depend on.".to_owned()));
    assert!(printed.contains(&"[MAP-007] crates/faces/cli/Cargo.toml:16: `cli`, in row `faces`, depends in its tests on `parse-ruff`, in layer `infrastructure` of context `session`, and only row `hosts` may depend on layer `infrastructure`. — fix: Depend on the port that `parse-ruff` implements, and let a host pass `parse-ruff` in.".to_owned()));
}

/// A tool's finding names what the tool may depend on as the map spells it.
///
/// Scenario: the stand-in of the tools, in which `replay` depends on `fold` on line 16, is judged by the tree's map with `engine.domain.facts` put into the list of `[tool.replay]`, between `formats` and `tools.ordy-model`.
///
/// Expected behavior:
/// - the finding names the three by their places, `formats`, `engine.domain.facts` and `tools.ordy-model`: the word `facts` alone could be a crate of another context.
#[test]
fn a_tool_s_finding_names_what_the_tool_may_depend_on_by_place() {
    let map = MAP.1.replace(
        "may_depend_on = [\"formats\", \"tools.ordy-model\"]",
        "may_depend_on = [\"formats\", \"engine.domain.facts\", \"tools.ordy-model\"]",
    );
    let (fake, _) = planted(include_str!("../cases/map/map-002-tools.txt"));
    let fake = fake.with_file(MAP.0, &map);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert!(run.out.contains(&"[MAP-002] tools/replay/Cargo.toml:16: The tool `replay` depends on `fold`, in row `mechanisms`, and the tool `replay` may depend only on `formats`, `engine.domain.facts` and `tools.ordy-model`. — fix: Remove the dependency: `[tool.replay]` in `crates/map.toml` lists what `replay` may depend on.".to_owned()));
}
