// SPDX-License-Identifier: MIT OR Apache-2.0
//! The release entry that the job `publish` attaches as JSON, and the
//! schemas and the registry that it attaches beside it. The entry's step
//! reads the committed `releases/<version>.toml` with Python's own reader
//! of TOML, so that no program that the run built runs in that job, and
//! writes the one line that `cargo xtask release` prints of the same entry.
//! This file runs that step's Python, as the committed workflow holds it,
//! over entries that the command writes, and holds what it prints to the
//! command's line, byte for byte. It runs the step that puts the schemas
//! and the registry beside the entry too, over the committed ones.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use xtask::changelog::release::entry::{self, Change, Entry};
use xtask::changelog::release::version::Version;

use super::whole::{script_of_publish, text_of_publish};

/// The step of the job `publish` that writes the entry as JSON.
const STEP: &str = "Write the release entry as JSON, and sum what the release attaches";

/// The step of the job `publish` that puts the schemas and the registry
/// beside what the release attaches.
const SCHEMAS: &str = "Put the schemas and the registry beside what the release attaches";

/// Returns the Python that the step runs: the lines between its `<<'EOF'`
/// and its `EOF`, each as the shell hands it to Python.
fn python() -> String {
    let script = script_of_publish(STEP);
    let mut lines = script
        .lines()
        .skip_while(|line| !line.ends_with("<<'EOF'"))
        .skip(1)
        .take_while(|line| *line != "EOF")
        .collect::<Vec<_>>()
        .join("\n");
    lines.push('\n');
    lines
}

/// Returns what the step's Python prints of the entry whose file holds
/// `text`, written in the folder `folder`, with how Python ended.
fn printed(folder: &Path, text: &str) -> (bool, String) {
    let file = folder.join("entry.toml");
    let Ok(()) = fs::write(&file, text) else {
        return (false, format!("{} could not be written", file.display()));
    };
    let Ok(mut running) = Command::new("python3")
        .arg("-I")
        .arg("-")
        .arg(&file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    else {
        return (false, "python3 did not start".to_owned());
    };
    if let Some(mut input) = running.stdin.take() {
        let _ = input.write_all(python().as_bytes());
    }
    running.wait_with_output().map_or_else(
        |_| (false, "python3 did not end".to_owned()),
        |output| {
            (
                output.status.success(),
                String::from_utf8_lossy(if output.status.success() {
                    &output.stdout
                } else {
                    &output.stderr
                })
                .into_owned(),
            )
        },
    )
}

/// Returns the alpha `0.1.0-alpha.1` of 10 December 2026, with `changes`.
fn alpha(changes: Vec<Change>) -> Entry {
    Entry {
        version: Version {
            major: 0,
            minor: 1,
            patch: 0,
            alpha: Some(1),
        },
        day: "2026-12-10".to_owned(),
        changes,
    }
}

/// Returns a change named `name`, of the kind `kind`, that does not break,
/// on `surfaces`, saying `text`.
fn change(name: &str, kind: &str, surfaces: &[&str], text: &str) -> Change {
    Change {
        name: name.to_owned(),
        kind: kind.to_owned(),
        breaks: false,
        surfaces: surfaces
            .iter()
            .map(|surface| (*surface).to_owned())
            .collect(),
        text: text.to_owned(),
    }
}

/// The line that the job attaches is the line that the command prints of
/// the same entry, byte for byte, whatever the entry holds.
///
/// Scenario: the step's Python, as the committed workflow holds it, reads
/// in turn the files that the command writes of three entries of
/// `0.1.0-alpha.1`: one with two changes, the first of which breaks on two
/// surfaces; one with no change; and one whose change's text holds a quote,
/// a backslash, a tab, a line feed, the two characters that end a line for
/// some readers, U+2028 and U+2029, a letter and an arrow beyond ASCII, and
/// a crab beyond the first plane.
///
/// Expected behavior:
/// - the step holds Python between its `<<'EOF'` and its `EOF`;
/// - for each entry Python ends well, and prints exactly the line that
///   `entry::json` gives of it: the same keys in the same order, compact,
///   each character kept as the command keeps it, with no line feed.
#[test]
fn the_entry_that_the_release_attaches_is_the_line_that_the_command_prints() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-attached");
    let _ = fs::remove_dir_all(&folder);
    assert!(fs::create_dir_all(&folder).is_ok());
    let mut breaking = change(
        "check-command",
        "added",
        &["ordy check", "check.v0"],
        "`ordy check` checks a change.",
    );
    breaking.breaks = true;
    let entries = [
        alpha(vec![
            breaking,
            change(
                "why-format",
                "changed",
                &["chain.v0"],
                "The chain is shorter.",
            ),
        ]),
        alpha(Vec::new()),
        alpha(vec![change(
            "odd-text",
            "fixed",
            &["ordy why"],
            "A \"quote\", a back\\slash,\ta tab,\na line feed, \u{2028}, \u{2029}, é → 🦀.",
        )]),
    ];

    assert!(python().starts_with("import json\n"));
    for entry in &entries {
        assert_eq!(
            printed(&folder, &entry::written(entry)),
            (true, entry::json(entry))
        );
    }
}

/// Returns each file of `folder`, by its name, with its bytes.
fn held(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                fs::read(entry.path()).unwrap_or_default(),
            )
        })
        .collect()
}

/// Returns the lines that `script` prints, run in `folder` under bash as
/// the workflow runs a script, or none where it does not end well.
fn lines(folder: &Path, script: &str) -> Option<Vec<String>> {
    let output = Command::new("bash")
        .args(["--noprofile", "--norc", "-eo", "pipefail", "-c", script])
        .current_dir(folder)
        .output()
        .ok()?;
    output.status.success().then(|| {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_owned)
            .collect()
    })
}

/// A release attaches every committed schema and the registry's data, each
/// byte for byte under a name of its own, and each is summed and attested
/// as its archives are.
///
/// Scenario: the step that puts them beside what the release attaches runs,
/// as the committed workflow holds it, in a folder that holds a copy of the
/// repository's `crates/formats/schemas/` and `registry.v1.json`. Bash then
/// gives the files that the names of the summing step's `sha256sum` match
/// there, and those that the paths of the attesting step match.
///
/// Expected behavior:
/// - the folder of the formats holds one registry, `registry.v1.json`, and
///   no file of the copy is empty;
/// - the files put there are one `<format>.schema.json` for each
///   `<format>.json` of the folder of schemas, with its bytes, and
///   `registry.v1.json`, with the registry's data and not its schema's;
/// - each of them is among the files summed, and among those attested.
#[test]
fn each_schema_and_the_registry_are_attached_as_committed_summed_and_attested() {
    let formats = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/formats");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-schemas");
    let (copy, attached) = (root.join("crates/formats"), root.join("release-github"));
    let _ = fs::remove_dir_all(&root);
    assert!(fs::create_dir_all(copy.join("schemas")).is_ok());
    assert!(fs::create_dir_all(&attached).is_ok());
    let schemas = held(&formats.join("schemas"));
    let mut registries = held(&formats);
    registries.retain(|name, _| name.starts_with("registry.v"));
    assert!(registries.keys().eq(["registry.v1.json"]));
    let mut copied = schemas.values().chain(registries.values());
    assert!(copied.all(|bytes| !bytes.is_empty()));
    for (name, bytes) in &schemas {
        assert!(fs::write(copy.join("schemas").join(name), bytes).is_ok());
    }
    for (name, bytes) in &registries {
        assert!(fs::write(copy.join(name), bytes).is_ok());
    }
    let mut expected: BTreeMap<String, Vec<u8>> = schemas
        .iter()
        .map(|(name, bytes)| (name.replace(".json", ".schema.json"), bytes.clone()))
        .collect();
    expected.extend(registries);

    let ended = lines(&root, &script_of_publish(SCHEMAS));
    let put = held(&attached);
    let script = script_of_publish(STEP);
    let sums = script
        .lines()
        .find_map(|line| {
            line.strip_prefix("(cd release-github && sha256sum --binary ")?
                .strip_suffix(" > sha256.sum)")
        })
        .unwrap_or_default();
    let summed = lines(&attached, &format!("printf '%s\\n' {sums}")).unwrap_or_default();
    let subjects = text_of_publish("Attest each artefact's provenance", "/with/subject-path");
    let paths = subjects.replace('\n', " ");
    let attested = lines(&root, &format!("printf '%s\\n' {paths}")).unwrap_or_default();

    assert!(ended.is_some());
    assert!(put.contains_key("record.v1.schema.json"));
    assert!(
        put.keys().eq(expected.keys()),
        "{:?}",
        put.keys().collect::<Vec<_>>()
    );
    for (name, bytes) in &put {
        assert!(expected.get(name) == Some(bytes), "{name}");
        assert!(summed.contains(name), "{name} is not summed");
        assert!(
            attested.contains(&format!("release-github/{name}")),
            "{name} is not attested"
        );
    }
}
