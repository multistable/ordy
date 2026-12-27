// SPDX-License-Identifier: MIT OR Apache-2.0
//! The next actions of a question: each the question as it was asked, changed only where it narrows its answer or moves on to the next question, each made from what the program found and wrote, every node written as the selector that names it and every word as a shell reads it (section 5 of `docs/spec/questions.md`).

use ::run::{Found, Given, Posed, Refused};
use formats::{Chain, LISTED, NextAction, PROGRAM, Reason, Selection};

use crate::Tree;

use super::leaf::{AT, Of};
use super::word::{found, operand, selector, shell, single};

/// The options that a next action gives, each a canonical form that the
/// program wrote: the point, the sets to avoid, to keep and to drop, and
/// the commit whose files were read.
#[derive(Clone, Debug, Default)]
struct Options {
    /// The point.
    when: Option<String>,
    /// The set to avoid.
    avoiding: Option<String>,
    /// The set kept.
    only: Option<String>,
    /// The set dropped.
    exclude: Option<String>,
    /// The commit whose files were read, by its id.
    at: Option<String>,
}

impl Options {
    /// Returns the options of the question as `given` gives them, for an
    /// action that asks the same question.
    fn of(given: &Given) -> Self {
        Self {
            when: given.when.clone(),
            avoiding: given.avoiding.clone(),
            only: given.only.clone(),
            exclude: given.exclude.clone(),
            at: given.at.clone(),
        }
    }

    /// Returns the options that carry on to a question that moves on: the
    /// point, the set to avoid and the commit of `given` alone, since the
    /// sets kept and dropped narrow this answer alone.
    fn moving_on(given: &Given) -> Self {
        Self {
            when: given.when.clone(),
            avoiding: given.avoiding.clone(),
            only: None,
            exclude: None,
            at: given.at.clone(),
        }
    }

    /// Returns the options as the words of a command line, each opening
    /// with a space, each value one word that a shell reads as written;
    /// nothing where a value cannot be one.
    fn words(&self) -> Option<String> {
        let mut words = String::new();
        for (option, value) in [
            ("--when", &self.when),
            ("--avoiding", &self.avoiding),
            ("--only", &self.only),
            ("--exclude", &self.exclude),
            (AT, &self.at),
        ] {
            if let Some(value) = value {
                words.extend([" ", option, " ", &shell(value)?]);
            }
        }
        Some(words)
    }
}

/// Returns the next action that runs `words` after the program's name, for `why`.
fn action(words: &str, why: &str) -> NextAction {
    NextAction::new(format!("{PROGRAM} {words}"), why)
}

/// Returns the command line of `leaf` asked of `asked`, a selector, with
/// `to`, the second set of `why`, and `options`; nothing where a word
/// cannot be carried.
fn line(leaf: &str, asked: &str, to: Option<&str>, options: &Options) -> Option<String> {
    let to = match to {
        Some(to) => format!(" --to {}", shell(to)?),
        None => String::new(),
    };
    Some(format!("{leaf} {}{to}{}", shell(asked)?, options.words()?))
}

/// Returns the set to avoid of the route that does not pass through
/// `step`: `step`, joined with the set that was asked to be avoided where
/// one was.
fn avoiding_too(asked: Option<&str>, step: &str) -> String {
    asked.map_or_else(
        || step.to_owned(),
        |set| format!("{} union {step}", operand(set)),
    )
}

/// Returns the next actions after `why` answered `chain`, whose sets name what `found` holds.
pub(crate) fn after_why(chain: &Chain, found_sets: &Found) -> Vec<NextAction> {
    let mut next = Vec::new();
    let given = &found_sets.given;
    let moving_on = Options::moving_on(given);
    if let Some(witness) = &chain.witness {
        let (start, end) = (selector(&witness.start), selector(&witness.end));
        let step = witness.hops.first().and_then(|hop| selector(&hop.imports));
        if let (true, Some(start), Some(end), Some(step)) =
            (witness.hops.len() >= 2, &start, &end, step)
        {
            let options = Options {
                avoiding: Some(avoiding_too(given.avoiding.as_deref(), &step)),
                ..Options::of(given)
            };
            next.extend(line("why", start, Some(end), &options).map(|words| {
                action(
                    &words,
                    "Find another route, one that also avoids the chain's first step.",
                )
            }));
        }
        next.extend(
            end.and_then(|end| line("dependents", &end, None, &moving_on))
                .map(|words| action(&words, "List what can load the chain's end.")),
        );
    } else {
        let asked = found_sets.asked.as_deref().and_then(found);
        next.extend(
            asked
                .and_then(|start| line("reach", &start, None, &moving_on))
                .map(|words| action(&words, "List what the first set can load.")),
        );
        let to = found_sets.to.as_deref().and_then(found);
        next.extend(
            to.and_then(|end| line("dependents", &end, None, &moving_on))
                .map(|words| action(&words, "List what can load the second set.")),
        );
    }
    next.push(Tree::describing(Of::Why.path()));
    next
}

/// Returns the set kept by the question narrowed to the files of `kind`:
/// those files where nothing was asked to be kept, the set asked to keep,
/// `only`, intersected with them where it is any other set, and nothing
/// where it is one `kind:` alone, which keeps one kind already.
fn narrowed(only: Option<&str>, kind: &str) -> Option<String> {
    let files = format!("kind:{kind}");
    match only {
        None => Some(files),
        Some(set) if set.starts_with("kind:") && single(set) => None,
        Some(set) => Some(format!("{} intersect {files}", operand(set))),
    }
}

/// Returns the question that `of` asks again, narrowed to the files of
/// `kind`, after it answered `selection`, whose set names what `found`
/// holds: `reach` and `dependents` of one file keep the kind by `--only`,
/// and `query` intersects its selector with it; nothing where the question
/// keeps one kind already, or the set of `reach` or `dependents` is not one
/// file.
fn of_kind(of: Of, selection: &Selection, found_set: &Found, kind: &str) -> Option<String> {
    let given = &found_set.given;
    match of {
        Of::Query => {
            let set = narrowed(Some(&selection.selector), kind)?;
            line(of.path(), &set, None, &Options::of(given))
        }
        Of::Why | Of::Reach | Of::Dependents => {
            let asked = found_set.asked.as_deref().and_then(found)?;
            let options = Options {
                only: Some(narrowed(given.only.as_deref(), kind)?),
                ..Options::of(given)
            };
            line(of.path(), &asked, None, &options)
        }
    }
}

/// Returns the next actions after `of`, `reach`, `dependents` or `query`, answered `selection`, whose set names what `found` holds.
pub(crate) fn after_members(of: Of, selection: &Selection, found_set: &Found) -> Vec<NextAction> {
    let mut next = Vec::new();
    if selection.files.total() > LISTED {
        for kind in ["source", "test"] {
            next.extend(of_kind(of, selection, found_set, kind).map(|words| {
                action(
                    &words,
                    &format!("Keep only the {kind} files of the answer, which is cut at {LISTED}."),
                )
            }));
        }
    }
    next.push(Tree::describing(of.path()));
    next
}

/// Returns the command line of `posed` with the part that the refused
/// option names, `option`, given `set` in place of what was asked;
/// nothing where a word cannot be carried.
fn asked_again(of: Of, posed: &Posed, option: &str, set: &str) -> Option<String> {
    let mut given = posed.given.clone();
    let mut asked = posed.asked.clone();
    let mut to = posed.to.clone();
    match option {
        "--to" => to = Some(set.to_owned()),
        "--avoiding" => given.avoiding = Some(set.to_owned()),
        "--only" => given.only = Some(set.to_owned()),
        "--exclude" => given.exclude = Some(set.to_owned()),
        _ => set.clone_into(&mut asked),
    }
    let to = match (of, to) {
        (Of::Why, None) => return None,
        (Of::Why, Some(to)) => Some(to),
        (Of::Reach | Of::Dependents | Of::Query, _) => None,
    };
    line(of.path(), &asked, to.as_deref(), &Options::of(&given))
}

/// Returns the next actions after `refused`, where a name of a set names nothing: what was asked, asked again with that name replaced in its set by each of the names nearest to it, each line as `written` writes it of what was posed, the option that gave the set and the name; none after another refusal.
pub(crate) fn nearest(
    refused: &Refused,
    written: impl Fn(&Posed, &str, &str) -> Option<String>,
) -> Vec<NextAction> {
    let named = refused.refusal.known() == Some(Reason::NamesNothing);
    let details = refused.refusal.details();
    let option = details.get("option").and_then(|option| option.as_str());
    let (Some(posed), Some(option), true) = (&refused.posed, option, named) else {
        return Vec::new();
    };
    let why = "Ask the same question with this name of the graph in place of the one that names nothing, among the names nearest to it.";
    let lines = (refused.nearest.iter()).filter_map(|set| written(posed, option, set));
    lines.map(|words| action(&words, why)).collect()
}

/// Returns the next actions after `of` was refused as `refused` says: after a name of a set that names nothing, the same question with that name replaced in its set by each of the names nearest to it; then the description of the leaf, and the list of every leaf.
pub(crate) fn after_refusal(of: Of, refused: &Refused) -> Vec<NextAction> {
    let again = |posed: &Posed, option: &str, set: &str| asked_again(of, posed, option, set);
    let mut next = nearest(refused, again);
    next.push(Tree::describing(of.path()));
    next.push(Tree::listing());
    next
}
