// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repositories in the prepared tree whose contract `ordy rules migrate` does not migrate, each refused for a reason of its own.

use std::path::Path;

use crate::projects::repository;

/// The contract that each repository of [`MOVING`] holds: `lib.one` never imports `lib.two`, which a migration writes as a unit in `ordy.toml` and a rule in `lib/ordy.toml`.
const APART: &str = "[importlinter]\nroot_package = lib\n\n[importlinter:contract:apart]\nname = One never imports two\ntype = forbidden\nsource_modules =\n    lib.one\nforbidden_modules =\n    lib.two\n";

/// The repositories whose contract, [`APART`], is not migrated, each with what it holds besides: `moved`, a configuration that declares a unit, and no rule that a contract of import-linter says, which a freezing refuses; `stood`, an empty local file where the migration makes one; `blocked`, a rule by which `git` ignores the files that it makes; `doubled`, two configurations; `jumbled`, one that is no TOML; and `miskeyed`, one that holds a key that no version knows.
const MOVING: [(&str, &[(&str, &str)]); 6] = [
    ("moved", &[("ordy.toml", "[[units]]\nmatch = \"//lib\"\n")]),
    ("stood", &[("lib/ordy.toml", "")]),
    ("blocked", &[(".gitignore", "ordy.toml\n")]),
    (
        "doubled",
        &[("ordy.toml", ""), ("pyproject.toml", "[tool.ordy]\n")],
    ),
    ("jumbled", &[("ordy.toml", "[\n")]),
    ("miskeyed", &[("ordy.toml", "[impact]\nnope = 1\n")]),
];

/// Makes in `room` each repository of [`MOVING`], as the user whose home is `home`; returns whether `git` made every one.
///
/// # Errors
///
/// Where a file cannot be written or `git` cannot be started.
pub(super) fn moving(room: &Path, home: &Path) -> std::io::Result<bool> {
    let mut made = true;
    for (name, besides) in MOVING {
        let held = [
            (".importlinter", APART),
            ("lib/__init__.py", ""),
            ("lib/one.py", ""),
            ("lib/two.py", ""),
        ];
        made &= repository(&room.join(name), home, &[&held[..], besides].concat())?;
    }
    Ok(made)
}
