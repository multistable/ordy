// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repositories in the prepared tree in which `ordy rules migrate` or `ordy init` writes nothing, each refused for a reason of its own.

use std::path::Path;

use crate::projects::repository;

/// The contract that each repository of [`MOVING`] holds: `lib.one` never imports `lib.two`, which a migration writes as a unit in `ordy.toml` and a rule in `lib/ordy.toml`.
const APART: &str = "[importlinter]\nroot_package = lib\n\n[importlinter:contract:apart]\nname = One never imports two\ntype = forbidden\nsource_modules =\n    lib.one\nforbidden_modules =\n    lib.two\n";

/// The repositories whose contract, [`APART`], is not migrated, each with what it holds besides: `moved`, a configuration that declares a unit, and no rule that a contract of import-linter says, which a freezing refuses; `stood`, an empty local file where the migration makes one; `unparsed`, a file that the grammar refuses, and `unfrozen`, one beside a rule, which a freezing refuses for it; `blocked`, a rule by which `git` ignores the files that it makes; `doubled`, two configurations; `jumbled`, one that is no TOML; and `miskeyed`, one that holds a key that no version knows.
const MOVING: [(&str, &[(&str, &str)]); 8] = [
    ("moved", &[("ordy.toml", "[[units]]\nmatch = \"//lib\"\n")]),
    ("stood", &[("lib/ordy.toml", "")]),
    ("unparsed", &[("lib/bad.py", "def (\n")]),
    (
        "unfrozen",
        &[
            ("lib/bad.py", "def (\n"),
            (
                "ordy.toml",
                "[[forbid]]\nid = \"a\"\nfrom = \"//lib/one.py\"\nto = \"//lib/two.py\"\nwhy = \"Apart.\"\n",
            ),
        ],
    ),
    ("blocked", &[(".gitignore", "ordy.toml\n")]),
    (
        "doubled",
        &[("ordy.toml", ""), ("pyproject.toml", "[tool.ordy]\n")],
    ),
    ("jumbled", &[("ordy.toml", "[\n")]),
    ("miskeyed", &[("ordy.toml", "[impact]\nnope = 1\n")]),
];

/// Makes in `room` each repository of [`MOVING`], as the user whose home is `home`, and `linked`, one like them whose `ordy.toml` is a link to a file that declares nothing; returns whether `git` made every one.
///
/// # Errors
///
/// Where a file cannot be written or `git` cannot be started.
pub(super) fn moving(room: &Path, home: &Path) -> std::io::Result<bool> {
    let mut made = true;
    let linked = ("linked", &[("settings/ordy.toml", "")][..]);
    for (name, besides) in MOVING.into_iter().chain([linked]) {
        let held = [
            (".importlinter", APART),
            ("lib/__init__.py", ""),
            ("lib/one.py", ""),
            ("lib/two.py", ""),
        ];
        made &= repository(&room.join(name), home, &[&held[..], besides].concat())?;
    }
    let link = room.join("linked").join("ordy.toml");
    std::os::unix::fs::symlink("settings/ordy.toml", link)?;
    Ok(made)
}
