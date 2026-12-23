// SPDX-License-Identifier: MIT OR Apache-2.0
//! The file that may hold a repository's contracts, as it was read, and the options read from it (2.1 to 2.9 of `docs/spec/compat.md`).

use ports::Tool;

use crate::ini::Ini;
use crate::options::Options;

/// The files that import-linter reads its contracts from, in the order it
/// looks for them in a folder: the first that holds its section is read.
pub const FILES: [&str; 4] = [
    "setup.cfg",
    ".importlinter",
    "pyproject.toml",
    "importlinter.toml",
];

/// A file that may hold the contracts, as it was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    /// An INI file's text.
    Ini(String),
    /// A TOML file's table of import-linter's options: `[tool.importlinter]`,
    /// or the file's own top where another file than `pyproject.toml` names
    /// the root packages there; none where it has neither.
    Toml(Option<Tool>),
}

/// Returns the options that `given` holds, none where it holds no section
/// or table of import-linter's.
///
/// # Errors
///
/// Why the file is refused: as Python's `configparser` refuses it, or as
/// import-linter 2.18 refuses its options, a TOML file's `contracts` that
/// is no array of tables, a boolean of the session that does not read, or
/// a file that holds no contract.
pub fn options(given: &Given) -> Result<Option<Options>, String> {
    let options = match given {
        Given::Ini(text) => {
            let ini = Ini::read(text).map_err(|unread| unread.0)?;
            Options::of_ini(&ini).map_err(|unread| unread.0)?
        }
        Given::Toml(tool) => tool.as_ref().map(Options::of_toml).transpose()?.flatten(),
    };
    options.map(Options::checked).transpose()
}
