// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `profile` returns: the profile that the application hands it, or the refusal.

use ::run::{Engine, Posed};
use formats::{NextAction, Outcome, PROGRAM, Refusal};
use serde_json::{Map, Value};

use crate::profile::args::{AT, CUT, asked, snapshot};
use crate::profile::leaf::PATH;
use crate::profile::snapshot::write;
use crate::question::{nearest, word::shell};
use crate::{Asking, Ran, Tree};

/// Returns the next action that asks the profile of `top`, the repository's top that the application found as the system gives it, when a command line can carry it as it is written: of letters and digits of ASCII, `/`, `.`, `_` and `-` alone, with no part that opens with `-`; so a top cut short, which ends with `…`, is never offered.
fn at_the_top(top: &str) -> Option<NextAction> {
    let plain = !top.is_empty()
        && top
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "/._-".contains(letter))
        && top.split('/').all(|part| !part.starts_with('-'));
    plain.then(|| {
        NextAction::new(
            format!("{PROGRAM} {PATH} {top}"),
            "Count what the graph of the repository's top holds.",
        )
    })
}

/// Returns the command line of the profile whose cut `posed` holds, at the commit that it was read at, with the set that `option` gave replaced by `set`; nothing where a word cannot be carried.
fn cut_again(posed: &Posed, option: &str, set: &str) -> Option<String> {
    let at = (posed.given.at.as_ref()).map_or_else(String::new, |at| format!(" {AT} {at}"));
    let mut sets = [posed.asked.as_str(), posed.to.as_deref()?];
    *sets.get_mut(CUT.iter().position(|name| *name == option)?)? = set;
    let [from, to] = [shell(sets[0])?, shell(sets[1])?];
    Some(format!("{PATH}{at} {} {from} {} {to}", CUT[0], CUT[1]))
}

/// Runs `profile` over `engine`, with what `asking` hands it, the program's version and the leaf's own words as they were given, and with the `args` that those words gave.
///
/// It asks the application the profile of the graph that the words name,
/// for the program at that version, and returns what comes back as it is:
/// the published profile, or the refusal. Where `--snapshot` names a file,
/// it asks for the graph's snapshot beside the profile and writes it there
/// first, and a file that it cannot make there is the refusal (2.1 of
/// `docs/spec/profile.md`). A cut given one set alone is refused as missing
/// the other (1.12). After either, the next actions
/// describe the leaf and list the tree; after an `inside_repository`, the
/// profile of the repository's top comes first, where the application
/// hands the top as found, its links resolved, and a command line can
/// carry it as it is written; after `names_nothing`, the same profile with each nearest name, as [`nearest`] says, none where a folder was given.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Ran {
    let mut next = vec![Tree::describing(PATH), Tree::listing()];
    let asked = match asked(asking.words, asking.options) {
        Ok(asked) => asked,
        Err(option) => {
            let refusal = Refusal::missing_option(option);
            return (
                Outcome::Refusal {
                    args: Some(args),
                    refusal,
                },
                next,
            );
        }
    };
    let answer = match snapshot(asking.options) {
        None => ::run::profile(engine, &asked, asking.version).map(|profile| (profile, None)),
        Some(file) => ::run::snapshot(engine, &asked, asking.version)
            .map(|(profile, bytes)| (profile, write(file, &bytes).err().map(|refused| *refused))),
    };
    let outcome = match answer {
        Ok((_, Some(refusal))) => Outcome::Refusal {
            args: Some(args),
            refusal,
        },
        Ok((profile, None)) => Outcome::Result {
            args,
            result: profile.value(),
        },
        Err(refused) => {
            if asking.words.is_empty() {
                next.splice(0..0, nearest(&refused, cut_again));
            }
            let ::run::Refused { refusal, found, .. } = *refused;
            next.splice(0..0, found.as_deref().and_then(at_the_top));
            Outcome::Refusal {
                args: Some(args),
                refusal,
            }
        }
    };
    (outcome, next)
}
