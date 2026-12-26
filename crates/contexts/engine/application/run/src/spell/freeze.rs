// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a freezing of a folder's declarations: what the engine answers of it in the published language, and the flat file that the caller writes (`docs/spec/migrate.md`).

use compat::{Listed, Listing};
use formats::{ListedRule, PROGRAM, Refusal, Shown, echo};

use super::refused::Refused;
use crate::engine::{Asked, Engine};
use crate::flat::{Frozen, Unfrozen};
use crate::migrated::Text;

/// What a freezing answers in the published language, with the file that it makes.
pub struct Freezing {
    /// What the command returns: of each list the first items.
    pub frozen: formats::Frozen,
    /// Each file that the freezing makes, with its whole text: the flat file.
    pub texts: Vec<Text>,
}

/// Returns each of `listed` written as `listing` says, in the published language.
fn of(listed: &[Listed], listing: Listing) -> Shown<ListedRule> {
    Shown::of(
        listed
            .iter()
            .filter(|listed| listed.listing == listing)
            .map(|listed| ListedRule {
                id: listed.id.clone(),
                file: listed.place.file.clone(),
                line: listed.place.line.max(1),
                why: listed.why.clone(),
            })
            .collect(),
    )
}

/// Returns `frozen` in the published language, as the program at `version` writes it.
fn spelled(frozen: &Frozen, version: &str) -> formats::Frozen {
    formats::Frozen {
        producer: format!("{PROGRAM} {version}"),
        file: frozen.file.clone(),
        contracts: frozen.contracts,
        left_out: of(&frozen.listed, Listing::LeftOut),
        widened: of(&frozen.listed, Listing::Widened),
        narrowed: of(&frozen.listed, Listing::Narrowed),
    }
}

/// How many of what was left out a refusal names at most.
const SHOWN_LEFT_OUT: usize = 10;

/// Returns what a refusal says of `listed` where nothing freezes: how many were left out, and the first of them, each with why, its id and its file cut as a caller's text is.
fn left_out(listed: &[Listed]) -> Shown<ListedRule> {
    let all = of(listed, Listing::LeftOut);
    let first = all.items().iter().take(SHOWN_LEFT_OUT);
    let named = first.map(|item| ListedRule {
        id: echo(&item.id),
        file: echo(&item.file),
        ..item.clone()
    });
    Shown::naming(all.total(), named.collect())
}

/// Returns the refusal of a freezing of the folder `folder`, as it was asked.
fn refused(folder: &str, unfrozen: Unfrozen) -> Refused {
    match unfrozen {
        Unfrozen::Unread(unjudged) => Refused::unjudged(folder, unjudged),
        Unfrozen::NoConfiguration { .. } => {
            Refused::alone(Refusal::no_configuration(&echo(folder)))
        }
        Unfrozen::NothingToFreeze { listed, .. } => {
            let refusal = Refusal::nothing_to_freeze(&echo(folder), left_out(&listed));
            Refused::alone(refusal)
        }
        Unfrozen::UnreadFile { file, why } => {
            Refused::alone(Refusal::unread_file(&echo(&file), &echo(&why)))
        }
        Unfrozen::OutputExists { file } => Refused::alone(Refusal::output_exists(&echo(&file))),
    }
}

/// Returns what `engine` answers of the freezing of the declarations of the folder that `asked` names into the flat file at `out`, a path from its top, spelled in the published language as the program at `version` writes it, with the file that it makes.
///
/// # Errors
///
/// The refusal, in the published language: those of [`native`](crate::native()) that what stands gives, `two_configurations`, `invalid_configuration` and `unknown_key` among them; `no_configuration`; `unread_file`; `nothing_to_freeze`; and `output_exists`. A refusal is handed in a box, since it is larger than an error is carried.
pub fn freeze(
    engine: &dyn Engine,
    asked: &Asked,
    out: &str,
    version: &str,
) -> Result<Freezing, Box<Refused>> {
    match engine.freeze(asked, out) {
        Ok(frozen) => Ok(Freezing {
            frozen: spelled(&frozen, version),
            texts: frozen.texts,
        }),
        Err(unfrozen) => Err(Box::new(refused(asked.folder(), unfrozen))),
    }
}
