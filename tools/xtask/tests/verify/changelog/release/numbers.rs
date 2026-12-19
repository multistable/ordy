// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree's own manifests, held to the numbering that
//! `docs/versioning.md` states: the hosts alone take the workspace's
//! version, every other crate states `0.0.N` with one N, the tool states
//! `0.0.0`, and the Python package states the program's version in its
//! three places.
//!
//! The members are read from the root's manifest, and each text is one
//! that this file embeds ([`HELD`]), so that a change to any of them is a
//! change to what this crate is built from. A crate that joins the
//! workspace fails the test below until its manifest is embedded here.

use toml::de::{DeTable, DeValue};
use xtask::changelog::release::numbers::located;
use xtask::changelog::release::program::{inherits, value_at};

/// The folder of the hosts, the crates that take the workspace's version.
const HOSTS: &str = "crates/hosts/";

/// The texts that these tests read, each by its path from the repository's
/// top: the root's manifest, the manifest of each member, and the Python
/// package's two files that state the program's version.
const HELD: [(&str, &str); 30] = [
    ("Cargo.toml", include_str!("../../../../../../Cargo.toml")),
    (
        "crates/contexts/engine/application/compat/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/application/compat/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/application/run/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/application/run/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/domain/declarations/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/domain/declarations/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/domain/facts/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/domain/facts/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/domain/graph/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/domain/graph/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/domain/impact/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/domain/impact/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/domain/rules/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/domain/rules/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/infrastructure/cache-disk/Cargo.toml",
        include_str!(
            "../../../../../../crates/contexts/engine/infrastructure/cache-disk/Cargo.toml"
        ),
    ),
    (
        "crates/contexts/engine/infrastructure/parse-ruff/Cargo.toml",
        include_str!(
            "../../../../../../crates/contexts/engine/infrastructure/parse-ruff/Cargo.toml"
        ),
    ),
    (
        "crates/contexts/engine/infrastructure/project-files/Cargo.toml",
        include_str!(
            "../../../../../../crates/contexts/engine/infrastructure/project-files/Cargo.toml"
        ),
    ),
    (
        "crates/contexts/engine/infrastructure/recordings-files/Cargo.toml",
        include_str!(
            "../../../../../../crates/contexts/engine/infrastructure/recordings-files/Cargo.toml"
        ),
    ),
    (
        "crates/contexts/engine/infrastructure/tree-git/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/infrastructure/tree-git/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/ports/ports-suite/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/ports/ports-suite/Cargo.toml"),
    ),
    (
        "crates/contexts/engine/ports/ports/Cargo.toml",
        include_str!("../../../../../../crates/contexts/engine/ports/ports/Cargo.toml"),
    ),
    (
        "crates/faces/cli/Cargo.toml",
        include_str!("../../../../../../crates/faces/cli/Cargo.toml"),
    ),
    (
        "crates/faces/python/Cargo.toml",
        include_str!("../../../../../../crates/faces/python/Cargo.toml"),
    ),
    (
        "crates/formats/Cargo.toml",
        include_str!("../../../../../../crates/formats/Cargo.toml"),
    ),
    (
        "crates/hosts/ordy/Cargo.toml",
        include_str!("../../../../../../crates/hosts/ordy/Cargo.toml"),
    ),
    (
        "crates/hosts/pymodule/Cargo.toml",
        include_str!("../../../../../../crates/hosts/pymodule/Cargo.toml"),
    ),
    (
        "crates/mechanisms/fold/Cargo.toml",
        include_str!("../../../../../../crates/mechanisms/fold/Cargo.toml"),
    ),
    (
        "crates/utils/encoded/Cargo.toml",
        include_str!("../../../../../../crates/utils/encoded/Cargo.toml"),
    ),
    (
        "crates/utils/handles/Cargo.toml",
        include_str!("../../../../../../crates/utils/handles/Cargo.toml"),
    ),
    (
        "crates/utils/spelling/Cargo.toml",
        include_str!("../../../../../../crates/utils/spelling/Cargo.toml"),
    ),
    (
        "crates/utils/written/Cargo.toml",
        include_str!("../../../../../../crates/utils/written/Cargo.toml"),
    ),
    (
        "python/pyproject.toml",
        include_str!("../../../../../../python/pyproject.toml"),
    ),
    (
        "python/src/ordy/version.py",
        include_str!("../../../../../../python/src/ordy/version.py"),
    ),
    (
        "tools/ordy-model/Cargo.toml",
        include_str!("../../../../../ordy-model/Cargo.toml"),
    ),
    (
        "tools/replay/Cargo.toml",
        include_str!("../../../../../replay/Cargo.toml"),
    ),
    (
        "tools/xtask/Cargo.toml",
        include_str!("../../../../Cargo.toml"),
    ),
];

/// Returns the text of the file at `path`, from the repository's top; none
/// when this file embeds no such text.
fn text(path: &str) -> Option<String> {
    HELD.iter()
        .find(|(held, _)| *held == path)
        .map(|(_, text)| (*text).to_owned())
}

/// Returns the text that the manifest at `path` states at `keys`, one key inside the other.
fn stated(path: &str, keys: &[&str]) -> Option<String> {
    let manifest = text(path)?;
    let document = DeTable::parse(&manifest).ok()?;
    let value = value_at(document.get_ref(), keys)?;
    if let DeValue::String(stated) = value.get_ref() {
        Some(stated.to_string())
    } else {
        None
    }
}

/// Returns the manifest of each member of the workspace, from the top, in the order of the root's `members`.
fn manifests() -> Vec<String> {
    let root = text("Cargo.toml").unwrap_or_default();
    let Ok(document) = DeTable::parse(&root) else {
        return Vec::new();
    };
    let Some(DeValue::Array(members)) =
        value_at(document.get_ref(), &["workspace", "members"]).map(toml::Spanned::get_ref)
    else {
        return Vec::new();
    };
    members
        .iter()
        .filter_map(|member| {
            if let DeValue::String(folder) = member.get_ref() {
                Some(format!("{folder}/Cargo.toml"))
            } else {
                None
            }
        })
        .collect()
}

/// The hosts alone take the workspace's version, every other crate states one `0.0.N`, and the tool states `0.0.0`.
///
/// Scenario: the members of the workspace are read from the root's manifest, each member's manifest from the texts that this file embeds, and the numbers of the tree as `cargo xtask release` reads them.
///
/// Expected behavior:
/// - the manifests that this file embeds beside the root's are exactly those of the root's members;
/// - the root lists the program, `crates/hosts/ordy`, and three members outside `crates/`, the tool, then the reference model and the comparers, each numbered as a crate that is no host;
/// - the numbers read, with no finding, which holds the Python package's three places to the program's version and every requirement of the workspace on a crate of its own to one N; that N is 1 or more;
/// - the files that state a number are the root's manifest, the manifest of each crate that is no host and the Python package's two files, in the order of their paths;
/// - a member takes the workspace's version when it lies under `crates/hosts/`, and in no other case;
/// - each crate under `crates/` that is no host states that one `0.0.N`, and the tool states `0.0.0`.
#[test]
fn the_hosts_alone_take_the_workspace_s_version_and_every_other_crate_states_one_n() {
    const PROGRAM: &str = "crates/hosts/ordy/Cargo.toml";
    let manifests = manifests();
    let mut members: Vec<&str> = manifests.iter().map(String::as_str).collect();
    members.sort_unstable();
    let embedded: Vec<&str> = HELD
        .iter()
        .map(|(path, _)| *path)
        .filter(|path| path.ends_with("/Cargo.toml"))
        .collect();
    assert_eq!(
        members, embedded,
        "the manifest of each member is embedded in `HELD`, and no other"
    );
    let tools: Vec<&str> = manifests
        .iter()
        .map(String::as_str)
        .filter(|path| !path.starts_with("crates/"))
        .collect();
    assert!(manifests.iter().any(|path| path == PROGRAM));
    assert_eq!(
        tools,
        [
            "tools/xtask/Cargo.toml",
            "tools/ordy-model/Cargo.toml",
            "tools/replay/Cargo.toml"
        ]
    );
    let others: Vec<&str> = manifests
        .iter()
        .map(String::as_str)
        .filter(|path| *path != PROGRAM && *path != tools[0])
        .collect();

    let numbers = located(&others, tools[0], &text).unwrap();

    let internal = numbers.internal.map(|number| format!("0.0.{number}"));
    assert!(numbers.internal.is_some_and(|number| number >= 1));
    let mut numbered = vec!["Cargo.toml"];
    numbered.extend(others.iter().filter(|path| !path.starts_with(HOSTS)));
    numbered.extend(["python/pyproject.toml", "python/src/ordy/version.py"]);
    numbered.sort_unstable();
    assert_eq!(numbers.paths(), numbered);
    for path in &manifests {
        let host = path.starts_with(HOSTS);
        assert_eq!(inherits(&text(path).unwrap_or_default()), host, "{path}");
        if !host && path.starts_with("crates/") {
            assert_eq!(stated(path, &["package", "version"]), internal, "{path}");
        }
    }
    assert_eq!(
        stated(tools[0], &["package", "version"]),
        Some("0.0.0".to_owned())
    );
}
