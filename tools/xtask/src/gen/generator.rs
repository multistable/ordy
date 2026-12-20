// SPDX-License-Identifier: MIT OR Apache-2.0
//! A generator: what runs it, what to do when it refuses, and every
//! generator of the repository, with the ids of what `gen` finds.

use crate::context::Context;
use crate::stages::{CARGO_INSTALL, Tool, cargo};
use crate::system::Invocation;

/// The id of a stale generated file.
pub const OWN: &str = "gen";

/// The id of a change that an older reader could not read.
pub const LINT: &str = "OUT-003";

/// What to do when a generator that judges a folder finds that a file that a person writes, an `ordy.toml`, may be refused where it was read: its schema is given by the keys that the engine reads, and not by the generator's own sources.
pub const MEND_KEYS: &str = "Undo the change to a key of `ordy.toml`, in `crates/contexts/engine/domain/declarations/src/keys/` or, for the table `impact`, in `crates/contexts/engine/application/run/src/impact/keys.rs`, by which a file that was read is refused, one of the kinds that `docs/versioning.md` lists, then run `cargo xtask gen`";

/// Holds one generator: what runs it, and what to do when it refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Generator {
    /// The crate whose example it is, which also names it in notes
    /// ([`Generator::name`]).
    pub package: &'static str,
    /// The example of that crate that writes the files.
    pub example: &'static str,
    /// What to do when it judges a change a break of a reader, as an
    /// instruction; [`MEND_KEYS`] is that of a file refused.
    pub mend: &'static str,
    /// The folder, from the root, of the committed files that `verify`
    /// judges against the folder before the change where a change touches
    /// it, through this generator's `--against`, in the stage `schemas`;
    /// none for a generator that judges none.
    pub judges: Option<&'static str>,
}

/// Every generator of the repository. A later one is one more item.
pub const GENERATORS: &[Generator] = &[
    Generator {
        package: "ordy-formats",
        example: "schemas",
        mend: "Undo the change under `crates/formats/src/` that an older reader cannot read, one of the kinds that 3.3 of `docs/spec/output.md` lists, then run `cargo xtask gen`",
        judges: Some("crates/formats/schemas/"),
    },
    Generator {
        package: "ordy-cli",
        example: "rule-files",
        mend: "Run `cargo xtask gen`, which writes the schema of each `ordy.toml` from the keys that the engine reads, and commit what it writes",
        judges: None,
    },
    Generator {
        package: "xtask",
        example: "hubs",
        mend: "Run `cargo xtask gen`, which writes each hub's first line and map from the parts under it, and commit what it writes",
        judges: None,
    },
    Generator {
        package: "xtask",
        example: "changelog",
        mend: "Run `cargo xtask gen`, which writes `CHANGELOG.md` from the entries under `releases/`, and commit what it writes",
        judges: None,
    },
];

impl Generator {
    /// Returns the command that runs this generator in `mode` at the root,
    /// with cargo's messages as JSON, so that a build that fails is the
    /// compiler's finding.
    #[must_use]
    pub fn invocation(&self, context: &Context, mode: &[&str]) -> Invocation {
        let mut args = vec![
            "run",
            "--quiet",
            "--message-format",
            "json",
            "-p",
            self.package,
            "--example",
            self.example,
            "--",
        ];
        args.extend_from_slice(mode);
        cargo(context, &args)
    }

    /// Returns the name that notes and findings give this generator among
    /// `generators`: its crate, and its example after it when another
    /// generator is an example of the same crate.
    #[must_use]
    pub fn name(&self, generators: &[Self]) -> String {
        if generators
            .iter()
            .filter(|other| other.package == self.package)
            .count()
            > 1
        {
            format!("{} {}", self.package, self.example)
        } else {
            self.package.to_owned()
        }
    }

    /// Returns the tool that a failed run of this generator names; it is
    /// started by cargo, so cargo's install is the one that a missing program
    /// needs.
    #[must_use]
    pub fn tool(&self) -> Tool {
        Tool::new(self.package, CARGO_INSTALL)
    }
}
