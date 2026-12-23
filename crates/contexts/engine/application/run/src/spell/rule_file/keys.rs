// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two rule files, and the keys of the tables that the declarations' readers know.

use declarations::{Holds, Keyed, PART, READ, RESERVED, VERSION};
use formats::{RuleFile, RuleKey, RuleValue};

use super::policy::policy;
use crate::impact::KEYS;

/// What the two files' schemas say of the sections and the pages that the
/// keys' meanings name.
const PAGE: &str = "as `docs/spec/documents.md` of ordy states it, whose sections, and the pages beside it, the meaning of each key names. A file that meets this schema may still be refused: section 10 of that page lists what no schema states.";

/// Returns the two rule files: the configuration at the top of a codebase,
/// and a local file beneath it.
///
/// # Examples
///
/// ```
/// let [configuration, local] = ordy_run::rule_files();
///
/// assert_eq!(configuration.format(), "configuration.v1");
/// assert_eq!(local.format(), "local-file.v1");
/// ```
#[must_use]
pub fn rule_files() -> [RuleFile; 2] {
    [
        RuleFile {
            name: "configuration",
            version: VERSION,
            title: "The configuration",
            says: format!(
                "What a codebase declares of itself: the file `ordy.toml` at its top, or the table `[tool.ordy]` of the `pyproject.toml` there, {PAGE}"
            ),
            keys: keys(Keyed::Top, None),
        },
        RuleFile {
            name: "local-file",
            version: VERSION,
            title: "A local file",
            says: format!(
                "What an `ordy.toml` in a folder beneath a codebase's top declares of the unit whose folder it stands in, {PAGE}"
            ),
            keys: keys(Keyed::Local, None),
        },
    ]
}

/// The name that stands for a template's, as the page writes one.
const TEMPLATE: Option<&str> = Some("<name>");

/// Returns the keys of the table `keyed`, where it stands in the template
/// named `template`, or in none, each but one that is refused whatever it
/// holds.
fn keys(keyed: Keyed, template: Option<&str>) -> Vec<RuleKey> {
    keyed
        .held(template)
        .filter_map(|row| {
            Some(RuleKey {
                name: row.name,
                required: row.required,
                says: row.says,
                holds: value(row.holds, template)?,
            })
        })
        .collect()
}

/// Returns what `holds` is, in the template named `template`, or in none;
/// none for what is refused whatever it holds.
fn value(holds: Holds, template: Option<&str>) -> Option<RuleValue> {
    let table = |keyed| RuleValue::Table(keys(keyed, template));
    let part = |none: &[&'static str]| RuleValue::Formed(PART.to_owned(), none.to_vec());
    let some = |item| RuleValue::SomeOf(Box::new(item));
    Some(match holds {
        Holds::Version => RuleValue::Whole(READ.to_vec()),
        Holds::Flag => RuleValue::Flag,
        Holds::Words => RuleValue::Text,
        Holds::Id => part(&RESERVED),
        Holds::OneOf(texts) => RuleValue::OneOf(texts.to_vec()),
        Holds::EachOf(texts) => RuleValue::List(Box::new(RuleValue::OneOf(texts.to_vec()))),
        Holds::SomeOf(texts) => some(RuleValue::OneOf(texts.to_vec())),
        Holds::Texts => texts(),
        Holds::Folders => some(RuleValue::Text),
        Holds::Limit => RuleValue::From(0),
        Holds::Table(keyed) => table(keyed),
        Holds::Tables(keyed) => RuleValue::List(Box::new(table(keyed))),
        Holds::Named(keyed) => RuleValue::Named(PART.to_owned(), keys(keyed, TEMPLATE)),
        Holds::Levels(keyed) => some(RuleValue::AnyOf(vec![
            RuleValue::Text,
            some(RuleValue::Text),
            table(keyed),
        ])),
        Holds::Published(keyed) => RuleValue::AnyOf(vec![
            RuleValue::Text,
            some(RuleValue::AnyOf(vec![RuleValue::Text, table(keyed)])),
        ]),
        Holds::FlagOr(keyed) => RuleValue::AnyOf(vec![RuleValue::Flag, table(keyed)]),
        Holds::Policy => RuleValue::Table(policy(KEYS)),
        Holds::Refused => return None,
    })
}

/// Returns a text, or a list of texts, one at least.
pub(super) fn texts() -> RuleValue {
    RuleValue::AnyOf(vec![
        RuleValue::Text,
        RuleValue::SomeOf(Box::new(RuleValue::Text)),
    ])
}
