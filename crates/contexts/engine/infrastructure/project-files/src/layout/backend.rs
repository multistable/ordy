// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which build backend a project's file names, and what that backend's keys state (1.23 of `docs/spec/graph.md`).

use ports::{Beside, Reading};

use super::folders::one;
use super::keys::{Table, Why, at, misread, quoted};
use super::{flit, hatchling, maturin, poetry, setuptools};
use crate::value::Value;

/// The backend of a file that names none, as pip and uv build it (1.23).
const SETUPTOOLS: &str = "setuptools.build_meta";

/// Returns what the backend that `file` names states (1.23 to 1.31), each reading given only what it asks of the tree: setuptools' what stands `beside` the project's file, and flit-core's the tree's `paths`.
///
/// # Errors
///
/// Where the file is invalid (1.30).
fn read(folder: &str, file: &Table, paths: &[String], beside: &[Beside]) -> Result<Reading, Why> {
    let backend_at = ["build-system", "build-backend"];
    let backend = match at(file, &backend_at)? {
        None => SETUPTOOLS,
        Some(Value::Text(backend)) => backend.as_str(),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(misread(&backend_at)),
    };
    match backend {
        "setuptools.build_meta" | "setuptools.build_meta:__legacy__" => {
            setuptools::reading(folder, file, beside)
        }
        "hatchling.build" => hatchling::reading(folder, file),
        "flit_core.buildapi" => flit::reading(folder, file, paths),
        "uv_build" => one(
            folder,
            file,
            &["tool", "uv", "build-backend", "module-root"],
        ),
        "poetry.core.masonry.api" => poetry::reading(folder, file),
        "pdm.backend" => one(folder, file, &["tool", "pdm", "build", "package-dir"]),
        "maturin" => maturin::reading(folder, file),
        other => Ok(Reading::NotRead(format!(
            "the build backend `{}` is not read",
            quoted(other)
        ))),
    }
}

/// Returns what the project at `folder` states of its roots, read from `file`, the table of its `pyproject.toml`; `paths` are the paths of every file that stands in the tree as it is read through its links, from its top, and `beside` each file and each link that stands in the project's folder beside its file (1.23 to 1.31).
///
/// The backend is the file's `build-system.build-backend`, setuptools'
/// where it names none; the keys of that backend's own table are read and
/// no others. Every key that a backend reads is judged before any is
/// stated: one that is invalid makes the file invalid, with why,
/// whatever its other keys give, and one of a form that is not read makes
/// it not read.
pub(crate) fn stated(folder: &str, file: &Table, paths: &[String], beside: &[Beside]) -> Reading {
    read(folder, file, paths, beside).unwrap_or_else(Reading::Invalid)
}
