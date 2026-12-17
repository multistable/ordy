// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract's module expressions written as the sets of a native rule, and the values that hold them, each module that compat names by the paths of its files at the head, or by `ext:` and its name where it is an external package; and the ids that a migration writes, each in the native grammar of an id, one part of lower-case letters of ASCII, digits and `-` that opens with a letter or a digit, and each once (3.2 of `docs/spec/documents.md`).

use std::collections::BTreeSet;

use declarations::{Entry, Table, Value};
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

/// Returns the paths of the globs that may stand for `expression` in
/// `scope` below the folder `top` of its first part: in `Scope::Package`,
/// the folders and the modules that its parts name; in `Scope::Module`,
/// those modules' own files and the packages' `__init__.py`; with `**` in
/// a last part, every `.py` file below. Each `**` is written `*/**`, as
/// compat's stands for one part or more and the native one for any number
/// (3.3 of `docs/spec/compat.md`, 1.10 of `docs/spec/selector.md`); save a
/// last one in `Scope::Module`, whose `*.py` takes the part.
fn globs(top: &str, rest: &[&str], scope: Scope) -> Vec<String> {
    let last_any = rest.last() == Some(&"**");
    let kept = usize::from(last_any && scope == Scope::Module);
    let parts = rest.iter().enumerate().map(|(at, part)| match *part {
        "**" if at + kept < rest.len() => "*/**",
        part => part,
    });
    let path = std::iter::once(top)
        .chain(parts)
        .collect::<Vec<_>>()
        .join("/");
    match (scope, last_any) {
        (Scope::Package, true) => vec![path],
        (Scope::Package, false) => vec![path.clone(), format!("{path}.py")],
        (Scope::Module, true) => vec![format!("{path}/*.py")],
        (Scope::Module, false) => vec![format!("{path}.py"), format!("{path}/__init__.py")],
    }
}

/// Returns the folder that `top` and the parts of `rest` before its first
/// wild one name: the folder that every file of the glob stands below.
fn before_wild(top: &str, rest: &[&str]) -> String {
    let fixed = rest.iter().take_while(|part| !part.contains('*'));
    std::iter::once(top)
        .chain(fixed.copied())
        .collect::<Vec<_>>()
        .join("/")
}

/// Returns the wild `expression` written in `scope` as a glob that names on
/// the head exactly the files that compat's expansion of it names, of
/// compat's walk, which is each rule's universe: the globs of its parts
/// from each folder of its first part, less each file that they name and
/// compat does not, as a package's own `__init__.py`; a glob that names no
/// file there, or none that those before it do not, is not written, since a
/// path that names nothing refuses the check (5.1 of `docs/spec/check.md`),
/// so that a package added later under a pattern that named modules alone
/// on the head, or a module under one that named packages alone, is not
/// named until its glob is written. None where it is no
/// pattern, its first part is one, a match is no module of the codebase, or
/// the globs miss a file of the expansion: it is then written module by
/// module. Its paths are the folders before its first `*`, so that a rule
/// stands at or above them and judges what the glob names later as well.
pub(super) fn globbed<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    expression: &Expression,
    scope: Scope,
) -> Option<Written> {
    let parts: Vec<&str> = expression.parts().collect();
    let (first, rest) = parts.split_first()?;
    if !expression.is_wild() || first.contains('*') {
        return None;
    }
    let names = drafting.modules.expand(expression);
    if names.is_empty() || names.iter().any(|name| !drafting.modules.holds(name)) {
        return None;
    }
    let mut expected: BTreeSet<&str> = BTreeSet::new();
    for name in &names {
        for path in drafting.places.paths(name, scope) {
            expected.extend(drafting.places.walked(&path));
        }
    }
    let mut texts = Vec::new();
    let mut paths = Vec::new();
    let mut globbed: BTreeSet<&str> = BTreeSet::new();
    for top in drafting.places.folders(first) {
        paths.push(before_wild(&top, rest));
        for glob in globs(&top, rest, scope) {
            let text = Selector::written_path(&glob);
            let selector = Selector::read(&text, "").ok()?;
            let below = drafting.places.walked(&top);
            let these: BTreeSet<&str> = below
                .into_iter()
                .filter(|path| selector.names_path(path) == Some(true))
                .collect();
            if these.is_subset(&globbed) {
                continue;
            }
            globbed.extend(these);
            texts.push(text);
        }
    }
    if !expected.is_subset(&globbed) {
        return None;
    }
    let extra: Vec<String> = globbed
        .difference(&expected)
        .map(|path| Selector::written_path(path))
        .collect();
    if !extra.is_empty() {
        texts = vec![format!("({} except {})", union(&texts), union(&extra))];
    }
    Some(Written { texts, paths })
}

/// Returns `expressions` written in `scope`, each wild one as its glob
/// where one names alike, else each module that compat expands it to, and
/// whether a wild one was written module by module; of the modules that
/// `keep` takes alone, where an expression's modules are not all kept, its
/// kept ones module by module.
pub(super) fn patterned<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    expressions: &[Expression],
    scope: Scope,
    keep: &dyn Fn(&str) -> bool,
) -> (Written, bool) {
    let mut together = Written::default();
    let mut expanded = false;
    for expression in expressions {
        let names = drafting.modules.expand(expression);
        let kept: Vec<String> = names.iter().filter(|name| keep(name)).cloned().collect();
        if kept.is_empty() {
            continue;
        }
        let whole = kept.len() == names.len();
        if let Some(glob) = whole
            .then(|| globbed(drafting, expression, scope))
            .flatten()
        {
            together.extend(&glob);
            continue;
        }
        expanded |= expression.is_wild();
        for name in &kept {
            if let Some(one) = written(drafting, name, scope) {
                together.extend(&one);
            }
        }
    }
    (together, expanded)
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

/// Returns `texts` as a set's value: a text where there is one, and else
/// an array of them.
pub(super) fn set(texts: &[String]) -> Value {
    match texts {
        [one] => Value::Text(one.clone()),
        _ => Value::List(
            texts
                .iter()
                .map(|text| (0, Value::Text(text.clone())))
                .collect(),
        ),
    }
}

/// Returns `texts` as an array of texts.
pub(super) fn texts(texts: &[String]) -> Value {
    Value::List(
        texts
            .iter()
            .map(|text| (0, Value::Text(text.clone())))
            .collect(),
    )
}

/// Returns a table of `entries`.
pub(super) fn keyed(entries: Vec<(&'static str, Value)>) -> Value {
    Value::Table(Table {
        line: 0,
        entries: entries
            .into_iter()
            .map(|(key, value)| Entry {
                key: key.to_owned(),
                line: 0,
                value,
            })
            .collect(),
    })
}
