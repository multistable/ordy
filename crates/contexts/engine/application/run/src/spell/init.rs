// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a draft of a folder that declares nothing: what the engine answers of it in the published language, and the configuration that the caller writes (`docs/spec/init.md`).

use formats::{DraftedUnit, PROGRAM, Shown};
use graph::Selector;

use super::migrate::refused;
use super::refused::Refused;
use crate::drafted::Draft;
use crate::engine::{Asked, Engine};
use crate::migrated::Text;

/// What a draft answers in the published language, with the file that it writes.
pub struct Drafting {
    /// What the command returns: the first units.
    pub draft: formats::Draft,
    /// The configuration to write, with its whole text: none for a draft of no unit.
    pub texts: Vec<Text>,
}

/// Returns `draft` in the published language, as the program at `version` writes it, its units in the order of their names.
fn spelled(draft: &Draft, version: &str) -> formats::Draft {
    let units = draft.units.iter().map(|unit| DraftedUnit {
        name: unit.name.clone(),
        matched: Selector::written_path(&unit.path),
        reads: unit.reads.len(),
        publishes: unit.publishes.len(),
    });
    let mut units: Vec<DraftedUnit> = units.collect();
    units.sort_by(|one, other| one.name.cmp(&other.name));
    formats::Draft {
        producer: format!("{PROGRAM} {version}"),
        file: draft.file.clone(),
        reads: units.iter().map(|unit| unit.reads).sum(),
        publishes: units.iter().map(|unit| unit.publishes).sum(),
        units: Shown::of(units),
    }
}

/// Returns what `engine` answers of the draft of the folder that `asked` names, spelled in the published language as the program at `version` writes it, with the configuration that the caller writes.
///
/// # Errors
///
/// The refusal, in the published language: those of [`native`](crate::native()) that the folder and what stands give, `two_configurations`, `invalid_configuration` and `unknown_key` among them; `already_declared`; `output_exists`; `unwritable_output` where the file is not written; and `unbuilt_graph` where a check would not keep the draft. A refusal is handed in a box, since it is larger than an error is carried.
pub fn init(engine: &dyn Engine, asked: &Asked, version: &str) -> Result<Drafting, Box<Refused>> {
    match engine.draft(asked) {
        Ok(draft) => Ok(Drafting {
            draft: spelled(&draft, version),
            texts: draft.texts,
        }),
        Err(undrafted) => Err(Box::new(refused(asked.folder(), undrafted))),
    }
}
