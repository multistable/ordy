// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests are given: a context of a tree at `/r`, with a change of
//! it, what the stage built there, and a run of the tests on it, paths as
//! owned text, and the printed lines of findings.

use std::path::PathBuf;
use std::time::Duration;

use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::finding::Finding;
use crate::stages::python::floor::On;
use crate::stages::python::wheel::{Built, site};

/// A context of a tree at `/r`, whose changed set is unknown. Beside the
/// tool it holds the extension module's crate, which needs `handles` and whose
/// tests need `suite`, and the program's, which needs `cli`, which needs
/// `graph` for its build script alone.
pub(super) fn context() -> Context {
    let metadata = r#"{"packages":[
        {"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml","dependencies":[{"name":"graph","kind":null}]},
        {"name":"ordy-pymodule","manifest_path":"/r/crates/hosts/pymodule/Cargo.toml","dependencies":[{"name":"pyo3","kind":null},{"name":"handles","kind":null},{"name":"suite","kind":"dev"}]},
        {"name":"ordy","manifest_path":"/r/crates/hosts/ordy/Cargo.toml","dependencies":[{"name":"cli","kind":null}]},
        {"name":"cli","manifest_path":"/r/crates/faces/cli/Cargo.toml","dependencies":[{"name":"graph","kind":"build"}]},
        {"name":"graph","manifest_path":"/r/crates/graph/Cargo.toml","dependencies":[{"name":"graph","kind":"dev"}]},
        {"name":"handles","manifest_path":"/r/crates/handles/Cargo.toml","dependencies":[]},
        {"name":"suite","manifest_path":"/r/crates/suite/Cargo.toml","dependencies":[]}],
        "workspace_root":"/r","target_directory":"/r/target","version":1}"#;
    Context::from_metadata(metadata, "cargo").expect("the metadata is whole")
}

/// The same context, with a changed set of `paths`.
pub(super) fn changing(paths: &[(&str, bool)]) -> Context {
    let mut context = context();
    context.change = change(paths);
    context
}

/// What the stage built in the tree: a wheel, installed, and the program.
pub(super) fn built() -> Built {
    Built {
        site: site(&context()),
        wheel: "ordy_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl".to_owned(),
        python: "3.15.2".to_owned(),
        program: PathBuf::from("/r/target/xtask/program/debug/ordy"),
        took: Duration::from_millis(1234),
    }
}

/// A run on the environment's own Python, of what the stage built.
pub(super) fn newest(built: &Built) -> On<'_> {
    On { built, floor: None }
}

/// The printed lines of some findings.
pub(super) fn lines(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// A changed set of `paths`, each with whether the change deletes it.
pub(super) fn change(paths: &[(&str, bool)]) -> Change {
    Change::Known {
        base: "main".to_owned(),
        from: "0123456789ab".to_owned(),
        paths: paths
            .iter()
            .map(|(path, deleted)| Changed {
                path: (*path).to_owned(),
                deleted: *deleted,
            })
            .collect(),
    }
}

/// The paths as owned text.
pub(super) fn owned(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| (*file).to_owned()).collect()
}
