// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract's module expressions written as the sets of a native rule, each module that compat names by the paths of its files at the head, or by `ext:` and its name where it is an external package; and the ids that a migration writes, each in the native grammar of an id, one part of lower-case letters of ASCII, digits and `-` that opens with a letter or a digit, and each once (3.2 of `docs/spec/documents.md`).

use std::collections::BTreeSet;

use graph::{Role, Selector};

use crate::fields::Expression;
use crate::modules::Scope;
use crate::translate::expanded;

use super::drafts::Drafting;

/// What a module is written as.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Written {
    /// The selectors' texts.
    pub(super) texts: Vec<String>,
    /// The paths from the top that they name, none of an external package.
    pub(super) paths: Vec<String>,
}

impl Written {
    /// Adds what `other` writes.
    pub(super) fn extend(&mut self, other: &Self) {
        self.texts.extend(other.texts.iter().cloned());
        self.paths.extend(other.paths.iter().cloned());
    }

    /// Returns whether it writes nothing.
    pub(super) fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }
}

/// Returns the modules that `expressions` name, each once, in the order of
/// their names, as compat expands them.
pub(super) fn named<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    expressions: &[Expression],
) -> Vec<String> {
    expanded(drafting.modules, expressions)
}

/// Returns the module `name` written in `scope`: by the paths of its
/// files, where the codebase holds it; by `ext:` and its name, where it is
/// an external package that the graph holds, as compat reads one, which
/// refuses a `forbidden` contract that names one where the session reads
/// none; else none.
pub(super) fn written<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    name: &str,
    scope: Scope,
) -> Option<Written> {
    if drafting.modules.holds(name) {
        let paths = drafting.places.paths(name, scope);
        if paths.is_empty() {
            return None;
        }
        return Some(Written {
            texts: paths
                .iter()
                .map(|path| Selector::written_path(path))
                .collect(),
            paths,
        });
    }
    drafting.modules.external(name).is_some().then(|| Written {
        texts: vec![format!("ext:{name}")],
        paths: Vec::new(),
    })
}

/// Returns `names` written in `scope`, together.
pub(super) fn together<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    names: &[String],
    scope: Scope,
) -> Written {
    let mut together = Written::default();
    for name in names {
        if let Some(one) = written(drafting, name, scope) {
            together.extend(&one);
        }
    }
    together
}

/// Returns the union of `texts` as one selector's text, each path in
/// double quotes, in parentheses where it holds more than one.
pub(super) fn union(texts: &[String]) -> String {
    let quoted: Vec<String> = texts
        .iter()
        .map(|text| match text.strip_prefix("//") {
            Some(path) if !text.starts_with('"') => format!("\"//{path}\""),
            Some(_) | None => text.clone(),
        })
        .collect();
    match quoted.as_slice() {
        [one] => one.clone(),
        _ => format!("({})", quoted.join(" union ")),
    }
}

/// Returns the slug of the module `name` that tells a rule of a contract
/// from its others.
pub(super) fn slug(name: &str) -> String {
    spelled(name)
}

/// The ids that a configuration keeps for a later version.
const KEPT: [&str; 4] = ["reads", "publishes", "layers", "levels"];

/// The ids given so far.
#[derive(Debug, Default)]
pub(super) struct Ids {
    /// Each id given.
    given: BTreeSet<String>,
}

/// Returns `text` spelled in the grammar of an id: lower case, each
/// character outside it, and each run of them, one `-`, none at either
/// end; `contract` where nothing is left.
pub(super) fn spelled(text: &str) -> String {
    let mut spelled = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            spelled.push(c);
        } else if !spelled.is_empty() && !spelled.ends_with('-') {
            spelled.push('-');
        }
    }
    let spelled = spelled.trim_end_matches('-');
    if spelled.is_empty() {
        "contract".to_owned()
    } else {
        spelled.to_owned()
    }
}

impl Ids {
    /// Returns `text` spelled as an id that no id given before is, with
    /// `-2`, `-3` and so on where one is, and gives it.
    pub(super) fn give(&mut self, text: &str) -> String {
        let base = spelled(text);
        let mut id = base.clone();
        let mut count = 1_usize;
        while self.given.contains(&id) || KEPT.contains(&id.as_str()) {
            count += 1;
            id = format!("{base}-{count}");
        }
        self.given.insert(id.clone());
        id
    }
}
