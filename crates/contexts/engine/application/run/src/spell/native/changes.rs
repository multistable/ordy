// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of a rule change: what a change removed, changed, declined or added to of what the base's rule files declare, each where it stands (2.5 of `docs/spec/record.md`, 3.12 of `docs/spec/check.md`).

use declarations::{Added, Altered, Part, RuleChange, Taken};
use formats::{Place, RuleChanges, Shown};

use crate::check::{self, Named};

/// Returns `changes`, what a check found that its change did to what the
/// base's rule files declare, as a record's `rule_changes`, naming as many
/// as `named` says: none where the change altered nothing that the base
/// declares, as a record says nothing of what holds no item.
pub(in crate::spell) fn spelled(changes: &check::RuleChanges, named: Named) -> Option<RuleChanges> {
    let (unread, listed) = match changes {
        check::RuleChanges::Listed(listed) if listed.is_empty() => return None,
        check::RuleChanges::Listed(listed) => (false, listed.as_slice()),
        check::RuleChanges::Unread => (true, [].as_slice()),
    };
    let total = u64::try_from(listed.len()).unwrap_or(u64::MAX);
    let items = listed.iter().take(named.most()).map(change).collect();
    Some(RuleChanges {
        unread,
        changes: Shown::naming(total, items),
    })
}

/// Returns `change` in the published language.
fn change(change: &RuleChange) -> formats::RuleChange {
    let says = match change.altered {
        Altered::Removed => formats::Altered::Removed,
        Altered::Changed(_) => formats::Altered::Changed,
        Altered::Declined => formats::Altered::Declined,
        Altered::Added(_) => formats::Altered::Added,
    };
    formats::RuleChange {
        says,
        code: change.code.clone(),
        name: change.key().map(str::to_owned),
        place: Place {
            file: change.place.file.clone(),
            line: u64::from(change.place.line),
        },
        message: message(change),
    }
}

/// Returns what the place of `part`, whose code is `code`, is, as a
/// message names it.
fn named(part: &Part, code: &str) -> String {
    match part {
        Part::Top => "the configuration".to_owned(),
        Part::Rule(id) => format!("the rule `{id}`"),
        Part::Units => format!("the `[[units]]` of `{code}`"),
        Part::Template(name) => format!("the template `{name}`"),
        Part::TemplateRule(name, id) => format!("the rule `{id}` of the template `{name}`"),
        Part::Local(file) => format!("the local file `{file}`"),
        Part::LocalRule(file, id) => format!("the rule `{id}` of the local file `{file}`"),
    }
}

/// Returns the message of `change`: what the change did there, as one line
/// that stands alone.
fn message(change: &RuleChange) -> String {
    let of = named(&change.of, &change.code);
    match &change.altered {
        Altered::Removed => format!("The base declares {of} here, and the head does not."),
        Altered::Changed(key) => format!("The `{key}` of {of} differs from the base's."),
        Altered::Declined => format!(
            "The configuration declines the default rule `{}`, which the base does not.",
            change.code
        ),
        Altered::Added(Added::Grant { key, text, to }) if to.is_empty() => {
            format!("The `{key}` of {of} grants `{text}`, which the base's does not.")
        }
        Altered::Added(Added::Grant { key, text, to }) => format!(
            "The `{key}` of {of} grants `{text}` to `{}`, which the base's does not.",
            to.join("`, `")
        ),
        Altered::Added(Added::Open) => format!("{} is open, which the base's is not.", upper(&of)),
        Altered::Added(Added::Aside(aside)) => {
            let what = match aside.taken {
                Taken::Exception => "An exception",
                Taken::Accept { .. } => "An accept",
            };
            format!(
                "{what} of `{}` from `{}` to `{}`, which the base does not declare, is added.",
                aside.rule, aside.from, aside.to
            )
        }
    }
}

/// Returns `words` with their first letter upper-case.
fn upper(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
