// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every stage knows about the repository before it runs: where the root
//! and the build output are, the workspace's members, and the pins.
//!
//! It is read once, from `cargo metadata --no-deps`, which resolves nothing and
//! so needs no network.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::affected::reads::Reads;
use crate::changed::{self, Base, Change};
use crate::finding::{ToolFailure, relative};
use crate::json;
use crate::system::{Invocation, RunError, System};

/// Holds one member of the Rust workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// The crate's name.
    pub name: String,
    /// Its manifest, from the repository's root.
    pub manifest: String,
    /// What cargo builds for it, each with its source.
    pub built: Vec<Built>,
    /// The packages that its build needs, by name: each dependency of the
    /// crate and of its build script, and none that its tests alone need.
    pub needs: Vec<String>,
}

/// Holds one thing that cargo builds for a crate, as `cargo metadata` gives
/// it: a target, or the build script.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    /// Its name.
    pub name: String,
    /// Its kind, as cargo names it; `custom-build` for the build script.
    pub kind: String,
    /// Its source, from the repository's root.
    pub source: String,
}

/// Holds the version of one tool, as pinned in this crate's manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    /// The tool's name, as `[package.metadata.pins]` spells it.
    pub tool: String,
    /// The version, exactly as the tool reports it.
    pub version: String,
}

/// Holds what every stage knows before it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    /// The repository's root, which is the workspace's root.
    pub root: PathBuf,
    /// Cargo's target directory, where every stage keeps what it builds.
    pub target: PathBuf,
    /// The cargo to run: the one that started this program, else `cargo`.
    pub cargo: String,
    /// The workspace's members.
    pub packages: Vec<Package>,
    /// The pins of `[package.metadata.pins]`, sorted by tool.
    pub pins: Vec<Pin>,
    /// This crate's folder, from the root.
    pub home: String,
    /// The changed set, which `verify` reads after the rest; unknown under
    /// `--all`, so that every stage runs over the whole workspace.
    pub change: Change,
    /// Under `--all`, the change against the base, which the stages that
    /// judge a change against its base read ([`Context::against`]).
    pub measured: Option<Change>,
    /// What each crate's source reads, which is read with the changed set
    /// ([`Context::measure`]); unknown until then, so that a change given
    /// by hand affects every crate.
    pub reads: Reads,
}

impl Context {
    /// Reads the context of the repository that the current directory is in.
    ///
    /// # Errors
    ///
    /// Returns a [`ToolFailure`] of `cargo` when `cargo metadata` cannot run
    /// or prints what this program cannot read.
    pub fn load(system: &dyn System) -> Result<Self, ToolFailure> {
        let cargo = system.var("CARGO").unwrap_or_else(|| "cargo".to_owned());
        let text = described(system, &cargo, Path::new("."))?;
        Self::from_metadata(&text, &cargo).map_err(|why| unread(&why))
    }

    /// Reads the context from the text that `cargo metadata` printed.
    ///
    /// # Errors
    ///
    /// Returns what is missing when the text is not the metadata of a
    /// workspace that holds this crate.
    pub fn from_metadata(text: &str, cargo: &str) -> Result<Self, String> {
        let metadata = json::read(text)?;
        let root = path_at(&metadata, "workspace_root")?;
        let target = path_at(&metadata, "target_directory")?;
        let members = metadata
            .get("packages")
            .and_then(Value::as_array)
            .ok_or("no `packages`")?;
        let mut packages = Vec::new();
        let mut pins = Vec::new();
        let mut home = None;
        for member in members {
            let name = text_at(member, "name")?;
            let manifest = relative(&text_at(member, "manifest_path")?, &root);
            if name == env!("CARGO_PKG_NAME") {
                pins = read_pins(member);
                home = Some(
                    manifest
                        .trim_end_matches("Cargo.toml")
                        .trim_end_matches('/')
                        .to_owned(),
                );
            }
            packages.push(Package {
                name,
                manifest,
                built: read_built(member, &root),
                needs: read_needs(member),
            });
        }
        let home = home.ok_or("no member named `xtask`")?;
        Ok(Self {
            root,
            target,
            cargo: cargo.to_owned(),
            packages,
            pins,
            home,
            change: Change::Unknown("The changed set was not read.".to_owned()),
            measured: None,
            reads: Reads::unmeasured(),
        })
    }

    /// Reads the change against `base` and, with it, what each crate's
    /// source reads ([`crate::affected::reads`]): the one way in which a
    /// context comes to judge a change. A context that is given a change by
    /// hand has read no source, and that change affects every crate.
    ///
    /// # Errors
    ///
    /// Returns a [`ToolFailure`] of `git` when the change cannot be read.
    pub fn measure(&mut self, system: &dyn System, base: &Base) -> Result<(), ToolFailure> {
        self.change = changed::read(system, &self.root, base)?;
        self.reads = crate::affected::reads::read(self, system);
        Ok(())
    }

    /// Reads the change against `base` and what each crate's source reads,
    /// whatever the change holds: for `--all`, which judges everything, a
    /// read that no change of the run touches among it.
    ///
    /// # Errors
    ///
    /// Returns a [`ToolFailure`] of `git` when the change cannot be read.
    pub fn measure_whole(&mut self, system: &dyn System, base: &Base) -> Result<(), ToolFailure> {
        self.change = changed::read(system, &self.root, base)?;
        self.reads = crate::affected::reads::whole(self, system);
        Ok(())
    }

    /// Returns the change as the stages that judge it against its base read
    /// it: the one measured under `--all`, else the changed set.
    #[must_use]
    pub fn against(&self) -> &Change {
        self.measured.as_ref().unwrap_or(&self.change)
    }

    /// Returns the pinned version of `tool`, if it has one.
    #[must_use]
    pub fn pin(&self, tool: &str) -> Option<&str> {
        self.pins
            .iter()
            .find(|pin| pin.tool == tool)
            .map(|pin| pin.version.as_str())
    }

    /// Returns this crate's manifest, from the root: where the pins live.
    #[must_use]
    pub fn manifest(&self) -> String {
        format!("{}/Cargo.toml", self.home)
    }

    /// Returns a folder under the target directory that belongs to `verify`.
    #[must_use]
    pub fn scratch(&self, name: &str) -> PathBuf {
        self.target.join("xtask").join(name)
    }
}

/// Returns what cargo builds for a member, each target and the build
/// script with its source from `root`, by the path that it leads to; one
/// that names no source is left out.
fn read_built(member: &Value, root: &Path) -> Vec<Built> {
    let targets = member.get("targets").and_then(Value::as_array);
    targets
        .into_iter()
        .flatten()
        .filter_map(|target| {
            let kind = target.get("kind")?.as_array()?.first()?.as_str()?;
            Some(Built {
                name: text_at(target, "name").ok()?,
                kind: kind.to_owned(),
                source: plain(&relative(&text_at(target, "src_path").ok()?, root)),
            })
        })
        .collect()
}

/// Returns the packages that a member's build needs, by name: each of its
/// dependencies but those of its tests, which cargo calls `dev`.
fn read_needs(member: &Value) -> Vec<String> {
    let dependencies = member.get("dependencies").and_then(Value::as_array);
    dependencies
        .into_iter()
        .flatten()
        .filter(|one| one.get("kind").and_then(Value::as_str) != Some("dev"))
        .filter_map(|one| text_at(one, "name").ok())
        .collect()
}

/// Returns `path` with each `.` taken out and each `..` taken with the
/// folder before it: cargo gives a target's source as the manifest spells
/// it, `crates/a/../shared.rs` for one beside the crate's folder.
fn plain(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "." => {}
            ".." if parts.last().is_some_and(|last| !matches!(*last, "" | "..")) => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// Returns the pins of `[package.metadata.pins]` of a member, sorted by
/// tool.
fn read_pins(member: &Value) -> Vec<Pin> {
    let Some(table) = member
        .get("metadata")
        .and_then(|metadata| metadata.get("pins"))
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let mut pins: Vec<Pin> = table
        .iter()
        .filter_map(|(tool, version)| {
            version.as_str().map(|version| Pin {
                tool: tool.clone(),
                version: version.to_owned(),
            })
        })
        .collect();
    // Sorted here, since `serde_json`'s map keeps the manifest's order when a
    // crate of the workspace builds it with `preserve_order`.
    pins.sort_by(|left, right| left.tool.cmp(&right.tool));
    pins
}

/// What to do when cargo cannot describe the workspace.
const DESCRIBE: &str = "Run `cargo metadata --format-version 1 --no-deps` alone, and correct the manifest that it names.";

/// Returns what `cargo metadata --no-deps` prints of the workspace that `cwd`
/// is in: its one description, which every reader of the workspace asks for.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `cargo` when it cannot run or fails.
pub fn described(system: &dyn System, cargo: &str, cwd: &Path) -> Result<String, ToolFailure> {
    let invocation = Invocation::new(
        cargo,
        &["metadata", "--format-version", "1", "--no-deps"],
        cwd,
    );
    let output = system.run(&invocation).map_err(|error| match error {
        RunError::NotFound => ToolFailure::new(
            "cargo",
            "The program `cargo` was not found on `PATH`.",
            "Install the Rust toolchain with `rustup`, and put `cargo` on `PATH`.",
        ),
        RunError::Refused(why) => ToolFailure::new(
            "cargo",
            &format!("`cargo` could not start: {why}"),
            DESCRIBE,
        ),
    })?;
    if !output.succeeded() {
        let message = format!("`cargo metadata` failed: {}", output.last_words());
        return Err(ToolFailure::new("cargo", &message, DESCRIBE));
    }
    Ok(output.stdout)
}

/// Returns cargo's failure for a description that cannot be read; `why` says
/// what it lacks.
#[must_use]
pub fn unread(why: &str) -> ToolFailure {
    ToolFailure::new(
        "cargo",
        &format!("What `cargo metadata` printed cannot be read: {why}"),
        DESCRIBE,
    )
}

fn path_at(value: &Value, key: &str) -> Result<PathBuf, String> {
    text_at(value, key).map(PathBuf::from)
}

/// Returns the string at `key` of a JSON object, or what is missing.
pub(crate) fn text_at(value: &Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("no `{key}`"))
}

#[cfg(test)]
mod tests {
    use super::{Context, Pin};
    use std::path::Path;

    const METADATA: &str = r#"{"packages":[{"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml",
        "metadata":{"pins":{"uv":"0.13.6","reuse":"6.3.0"}}}],
        "workspace_root":"/r","target_directory":"/r/target","version":1}"#;

    /// The metadata gives the root, the members and the pins.
    ///
    /// Scenario: the context is read from a description of a workspace at `/r` whose one member is `xtask`, with its manifest at `/r/tools/xtask/Cargo.toml` and two pins, `uv` at `0.13.6` and then `reuse` at `6.3.0`.
    ///
    /// Expected behavior:
    /// - the root is `/r`;
    /// - the member's manifest is given from the root, `tools/xtask/Cargo.toml`;
    /// - the tool's folder is `tools/xtask`, and its manifest `tools/xtask/Cargo.toml`;
    /// - the pins are sorted by tool: `reuse` at `6.3.0`, then `uv` at `0.13.6`;
    /// - the pin of `uv` is `0.13.6`, and `rustc` has none.
    #[test]
    fn the_metadata_gives_the_root_the_members_and_the_pins() {
        let context = Context::from_metadata(METADATA, "cargo").expect("the metadata is whole");

        assert_eq!(context.root, Path::new("/r"));
        assert_eq!(context.packages[0].manifest, "tools/xtask/Cargo.toml");
        assert_eq!(context.home, "tools/xtask");
        assert_eq!(context.manifest(), "tools/xtask/Cargo.toml");
        assert_eq!(
            context.pins,
            [
                Pin {
                    tool: "reuse".to_owned(),
                    version: "6.3.0".to_owned()
                },
                Pin {
                    tool: "uv".to_owned(),
                    version: "0.13.6".to_owned()
                },
            ]
        );
        assert_eq!(context.pin("uv"), Some("0.13.6"));
        assert_eq!(context.pin("rustc"), None);
    }

    /// Metadata without this crate is refused.
    ///
    /// Scenario: the context is read from a description that gives the root and the target directory, and holds no member.
    ///
    /// Expected behavior:
    /// - the reading is refused with `` no member named `xtask` ``.
    #[test]
    fn metadata_without_this_crate_is_refused() {
        let text = r#"{"packages":[],"workspace_root":"/r","target_directory":"/r/target"}"#;

        assert_eq!(
            Context::from_metadata(text, "cargo"),
            Err("no member named `xtask`".to_owned())
        );
    }

    /// A text that is not JSON is refused.
    ///
    /// Scenario: the context is read from the one word `warning`.
    ///
    /// Expected behavior:
    /// - the reading is refused, and what it says opens with `it is not JSON (`.
    #[test]
    fn text_that_is_not_json_is_refused() {
        let refused = Context::from_metadata("warning", "cargo").expect_err("not JSON");

        assert!(refused.starts_with("it is not JSON ("));
    }
}
