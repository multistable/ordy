// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree's own map, read as it stands.

use super::planted::MAP;
use crate::map::read::read;
use crate::map::table::{DependedOn, Holds, Within};

/// Each row, context and layer keeps the one sentence that a hub's map takes for it.
///
/// Scenario: the tree's own map is read.
///
/// Expected behavior:
/// - the row `hosts`, the context `session` and the layer `ports` each give their `says` line as the map states it;
/// - no row, context or layer has an empty one.
#[test]
fn each_row_context_and_layer_keeps_its_says_line() {
    let table = read(MAP).unwrap_or_default();

    let row = table.row("hosts").map(|(_, row)| row.says.as_str());
    let context = table
        .contexts
        .iter()
        .find(|context| context.name == "session")
        .map(|context| context.says.as_str());
    let layer = table.layer("ports").map(|(_, layer)| layer.says.as_str());
    assert_eq!(
        row,
        Some("The programs: each composes, and holds no logic.")
    );
    assert_eq!(
        context,
        Some("The supporting context: it reads the engine, and never changes an answer.")
    );
    assert_eq!(
        layer,
        Some(
            "The traits that application calls and infrastructure implements, with an in-memory form of each."
        )
    );
    assert!(
        table.rows.iter().all(|row| !row.says.is_empty())
            && table
                .contexts
                .iter()
                .all(|context| !context.says.is_empty())
            && table.layers.iter().all(|layer| !layer.says.is_empty())
    );
}

/// The tree's own map reads, and holds what the workspace's design states.
///
/// Scenario: `crates/map.toml` as committed is read.
///
/// Expected behavior:
/// - it holds six rows, two contexts, four layers, twenty-two crates with a section of their own and three tools;
/// - the row `contexts` holds the contexts.
#[test]
fn the_tree_s_map_reads_whole() {
    let table = read(MAP).expect("the tree's map reads");

    assert_eq!(table.rows.len(), 6);
    assert_eq!(table.contexts.len(), 2);
    assert_eq!(table.layers.len(), 4);
    assert_eq!(table.crates.len(), 22);
    assert_eq!(table.tools.len(), 3);
    assert_eq!(
        table
            .contexts_row()
            .map(|row| (row.name.as_str(), row.holds)),
        Some(("contexts", Holds::Contexts))
    );
}

/// The tree's own map holds each crate's section at its one place.
///
/// Scenario: `crates/map.toml` as committed is read.
///
/// Expected behavior:
/// - the twenty-two sections are each at one crate's place, read in the order of their places, and no other;
/// - `facts` alone depends on nothing of the workspace, and each other crate of the domain may also depend on exactly the crates before it in the one order: `graph` on `facts`, and on `spelling` of the row `utils` too; `measures` and `impact` on `graph` and `facts`; `rules` on `measures`, `graph` and `facts`; `declarations` on `rules` and `graph`, and on `spelling`;
/// - `run` may also depend on `compat`, `parse-ruff` on `fold` and `recordings-files` on `formats`.
#[test]
fn the_tree_s_map_holds_each_crate_s_section_at_its_place() {
    let table = read(MAP).expect("the tree's map reads");

    assert_eq!(
        table
            .crates
            .iter()
            .map(|own| (own.at.as_str(), own.alone, own.may_also_depend_on.join(" ")))
            .collect::<Vec<_>>(),
        [
            ("engine.application.compat", false, String::new()),
            (
                "engine.application.run",
                false,
                "engine.application.compat".to_owned()
            ),
            (
                "engine.domain.declarations",
                false,
                "engine.domain.rules engine.domain.graph utils.spelling".to_owned()
            ),
            ("engine.domain.facts", true, String::new()),
            (
                "engine.domain.graph",
                false,
                "engine.domain.facts utils.spelling".to_owned()
            ),
            (
                "engine.domain.impact",
                false,
                "engine.domain.graph engine.domain.facts".to_owned()
            ),
            (
                "engine.domain.measures",
                false,
                "engine.domain.graph engine.domain.facts".to_owned()
            ),
            (
                "engine.domain.rules",
                false,
                "engine.domain.measures engine.domain.graph engine.domain.facts".to_owned()
            ),
            ("engine.infrastructure.cache-disk", false, String::new()),
            (
                "engine.infrastructure.parse-ruff",
                false,
                "mechanisms.fold".to_owned()
            ),
            ("engine.infrastructure.project-files", false, String::new()),
            (
                "engine.infrastructure.recordings-files",
                false,
                "formats".to_owned()
            ),
            ("engine.infrastructure.tree-git", false, String::new()),
            ("engine.infrastructure.tree-worktree", false, String::new()),
            ("engine.infrastructure.worker-process", false, String::new()),
            ("engine.ports.ports", false, String::new()),
            ("engine.ports.ports-suite", false, String::new()),
            ("faces.python", false, String::new()),
            ("mechanisms.fold", false, String::new()),
            ("utils.encoded", false, String::new()),
            ("utils.handles", false, String::new()),
            ("utils.spelling", false, String::new()),
        ]
    );
}

/// Each crate and each tool that the map names keeps the one sentence of what it holds.
///
/// Scenario: the tree's own map is read.
///
/// Expected behavior:
/// - the crate `facts` of the engine's domain, the crate `fold` of the row `mechanisms`, whose section holds nothing else, and the tool `ordy-model` each give their `says` line as the map states it;
/// - no crate's section and no tool's has an empty one.
#[test]
fn each_crate_and_each_tool_that_the_map_names_keeps_its_says_line() {
    let table = read(MAP).unwrap_or_default();

    assert_eq!(
        table
            .own("engine.domain.facts")
            .and_then(|own| own.says.as_deref()),
        Some(
            "What one file says, from its bytes alone, and nothing of where the file stands or of any other file."
        )
    );
    assert_eq!(
        table
            .own("mechanisms.fold")
            .and_then(|own| own.says.as_deref()),
        Some("The values that a string may take, as closed formal machinery.")
    );
    assert_eq!(
        table.tool("ordy-model").map(|tool| tool.says.as_str()),
        Some(
            "The reference model: the plainest reading of the specification, which every fast path is tested against."
        )
    );
    assert!(
        table
            .crates
            .iter()
            .all(|own| own.says.as_deref().is_some_and(|says| !says.is_empty()))
            && table.tools.iter().all(|tool| !tool.says.is_empty())
    );
}

/// The line of the tool `xtask` in the map is the first line of the tool's own hub.
///
/// Scenario: the tree's own map is read, and the tool's hub, `tools/xtask/AGENTS.md`, beside it.
///
/// Expected behavior:
/// - the map's `says` of the tool `xtask` is the hub's first line, word for word.
#[test]
fn the_line_of_the_tool_xtask_is_the_first_line_of_its_hub() {
    let table = read(MAP).unwrap_or_default();
    let hub = include_str!("../../../../AGENTS.md");

    assert_eq!(
        table.tool("xtask").map(|tool| tool.says.as_str()),
        hub.lines().next()
    );
}

/// The tree's own map holds its two exceptions, its three tools and the map of contexts.
///
/// Scenario: `crates/map.toml` as committed is read.
///
/// Expected behavior:
/// - `run` alone may depend on `compat`, and the tests of `run` and of the row `faces` alone on `parse-ruff`; no other section states either;
/// - the engine depends on no layer of another context, and the session on two;
/// - the three tools, read in the order of their names, are `ordy-model`, `replay` and `xtask`: a member may depend on `ordy-model` in its tests alone, nothing depends on the other two, and `replay` alone depends on a crate, `formats`, and on a tool, by its place `tools.ordy-model`.
#[test]
fn the_tree_s_map_holds_its_exceptions_its_tools_and_the_map_of_contexts() {
    let table = read(MAP).expect("the tree's map reads");

    assert_eq!(
        table
            .own("engine.application.compat")
            .map(|own| own.depended_on_only_by.join(" ")),
        Some("engine.application.run".to_owned())
    );
    assert_eq!(
        table
            .crates
            .iter()
            .filter(|own| !own.depended_on_only_by.is_empty() || !own.tests_of.is_empty())
            .count(),
        2
    );
    assert_eq!(
        table.own("engine.infrastructure.parse-ruff").map(|own| own
            .tests_of
            .iter()
            .map(Within::spelled)
            .collect::<Vec<_>>()
            .join(" ")),
        Some("engine.application.run faces".to_owned())
    );
    assert_eq!(
        table
            .contexts
            .iter()
            .map(|context| (context.name.as_str(), context.may_depend_on.len()))
            .collect::<Vec<_>>(),
        [("engine", 0), ("session", 2)]
    );
    assert_eq!(
        table
            .tools
            .iter()
            .map(|tool| (
                tool.name.as_str(),
                tool.depended_on,
                tool.may_depend_on.join(" ")
            ))
            .collect::<Vec<_>>(),
        [
            ("ordy-model", DependedOn::InTestsAlone, String::new()),
            (
                "replay",
                DependedOn::Never,
                "formats tools.ordy-model".to_owned()
            ),
            ("xtask", DependedOn::Never, String::new()),
        ]
    );
}
