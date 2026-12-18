// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of the findings of the declarations of local files: a local file in a folder that is no unit, what speaks of pairs with no end in its unit, and a `[tool.ordy]` beneath the top (15.1, 15.4 and 15.5 of `docs/spec/rules.md`).

use formats::{BENEATH_THE_TOP, NOT_A_UNIT, OUTSIDE};

use super::declared::Told;

/// Returns the words of a local file, `file`, that stands in `folder`,
/// which is no unit (15.1 of `docs/spec/rules.md`).
pub(super) fn not_a_unit(file: &str, folder: &str) -> Told {
    (
        NOT_A_UNIT,
        Some(folder.to_owned()),
        format!(
            "The local file `{file}` stands in `{folder}`, which is no unit, so it declares nothing."
        ),
        "Make its folder a unit with a `match` of a `[[units]]` in the configuration at the top, or move the file into the folder of the unit that it governs.",
    )
}

/// Returns the words of what speaks of pairs with no end in the unit
/// `unit`: `text`, of a local file's `publishes`, or the rule `code` where
/// there is none (15.4, 15.5 of `docs/spec/rules.md`).
pub(super) fn outside(code: &str, text: Option<&str>, unit: &str) -> Told {
    match text {
        Some(text) => (
            OUTSIDE,
            Some(text.to_owned()),
            format!(
                "`{text}`, of the `publishes` of a local file of the unit `{unit}`, names no file of the unit, so it speaks of pairs with no end there."
            ),
            "Publish a path inside the unit, from the file's folder, or take the entry out: what another unit publishes stands in that unit's own file.",
        ),
        None => (
            OUTSIDE,
            None,
            format!(
                "The rule `{code}` speaks for the unit `{unit}`, and no end of it, an acyclic rule's members or a forbid's first set or second, holds only files of the unit, so it is not judged."
            ),
            "Name the unit's own files, from its folder, in the rule's `members`, `from` or `to`, by paths, units and kinds, or declare the rule where the files that it judges stand.",
        ),
    }
}

/// Returns the words of the `[tool.ordy]` of `file`, a `pyproject.toml`
/// beneath the top, which is not read (15.1 of `docs/spec/rules.md`).
pub(super) fn beneath_the_top(file: &str) -> Told {
    (
        BENEATH_THE_TOP,
        Some(file.to_owned()),
        format!(
            "The `[tool.ordy]` of `{file}` stands beneath the top, where a configuration is read from an `ordy.toml` alone, so it is not read."
        ),
        "Move its keys, without `tool.ordy`, into an `ordy.toml` in the same folder.",
    )
}
