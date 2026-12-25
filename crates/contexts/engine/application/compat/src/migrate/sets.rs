// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract's module expressions written as the sets of a native rule, and the values that hold them, each module that compat names by the paths of its files at the head, or by `ext:` and its name where it is an external package; and the ids that a migration writes, each in the native grammar of an id, one part of lower-case letters of ASCII, digits and `-` that opens with a letter or a digit, and each once (3.2 of `docs/spec/documents.md`).

use std::collections::BTreeSet;

use declarations::{Entry, Table, Value};
use graph::{Role, Selector};

use crate::fields::Expression;
use crate::modules::Scope;
use crate::translate::expanded;

use super::Cause;
use super::drafts::{Drafted, Drafting};
use super::places::Standing;

/// What a module is written as.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Written {
    /// The selectors' texts.
    pub(super) texts: Vec<String>,
    /// The paths from the top that they name, none of an external package.
    pub(super) paths: Vec<String>,
    /// Whether they name an external package.
    pub(super) external: bool,
    /// What of an external package's name the tree itself holds, named by
    /// its path, or of a module of a root package that compat does not see.
    pub(super) standing: Vec<Standing>,
}

impl Written {
    /// Adds what `other` writes.
    pub(super) fn extend(&mut self, other: &Self) {
        self.texts.extend(other.texts.iter().cloned());
        self.paths.extend(other.paths.iter().cloned());
        self.external |= other.external;
        self.standing.extend(other.standing.iter().cloned());
    }

    /// Returns the paths that tell which folder holds the whole of it: none
    /// where it names an external package too, which no folder holds.
    pub(super) fn placing(&self) -> Vec<String> {
        if self.external {
            Vec::new()
        } else {
            self.paths.clone()
        }
    }

    /// Returns whether it writes nothing.
    pub(super) fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }
}

/// Which side of an import a set of modules stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// The importing side: the codebase's modules alone, since an external
    /// package imports nothing.
    Importing,
    /// The imported side: the external packages too.
    Imported,
}

impl Side {
    /// Returns whether `name`, a module or an external package, stands on
    /// this side.
    pub(super) fn takes<R: Role>(self, drafting: &Drafting<'_, '_, '_, R>, name: &str) -> bool {
        self == Self::Imported || drafting.modules.holds(name)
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

/// Returns whether `name`, a module outside the root packages, can be
/// written as `ext:` and its name: where the session reads external
/// packages and the name reads as a selector's. One that no file imports
/// yet is written too: the rule is kept until one does (1.16 of
/// `docs/spec/rules.md`).
pub(super) fn outside<R: Role>(drafting: &Drafting<'_, '_, '_, R>, name: &str) -> bool {
    let rooted = drafting.session.roots.iter().any(|root| {
        name.strip_prefix(root.as_str())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
    });
    let read = drafting.session.external || drafting.modules.external(name).is_some();
    !rooted && read && Selector::read(&format!("ext:{name}"), "").is_ok()
}

/// Returns the module `name` written in `scope`: by the paths of its
/// files, where a root package holds it; as `Places::beyond` writes it,
/// where it is an external package ([`outside`]); as `Places::unseen` writes
/// it, where compat does not see what the tree holds of it; else none.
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
            ..Written::default()
        });
    }
    if outside(drafting, name) {
        return Some(drafting.places.beyond(name));
    }
    let roots = &drafting.session.roots;
    drafting.places.unseen(roots, name, scope)
}

/// The globs that may stand for a pattern below the folder of its first
/// part, as [`globs`] writes them.
struct Globs {
    /// The globs, one for each kind of module that the pattern names.
    each: Vec<String>,
    /// The `__init__.py` of the packages that the pattern's last part is
    /// below, where that part is wild: a glob's `*` names that file beside
    /// them, where the pattern names no such module.
    above: Option<String>,
    /// The `__init__.py` of the packages that the pattern names, where the
    /// files of `above` may be among them, as below a `**`.
    own: Option<String>,
}

/// Returns the globs that may stand for the pattern of `rest`, its parts
/// after the first, in `scope` below the folder `top` of its first part: in
/// `Scope::Package`, the folders and the modules that its parts name; in
/// `Scope::Module`, those modules' own files and the packages'
/// `__init__.py`; with `**` in a last part, every `.py` file below. Each
/// `**` is written `*/**`, as compat's stands for one part or more and the
/// native one for any number (3.3 of `docs/spec/compat.md`, 1.10 of
/// `docs/spec/selector.md`); save a last one in `Scope::Module`, whose
/// `*.py` takes the part.
fn globs(top: &str, rest: &[&str], scope: Scope) -> Globs {
    let joined = |parts: &[&str], kept: usize| {
        let parts = parts.iter().enumerate().map(|(at, part)| match *part {
            "**" if at + kept < rest.len() => "*/**",
            part => part,
        });
        let path = std::iter::once(top).chain(parts);
        path.collect::<Vec<_>>().join("/")
    };
    let last_any = rest.last() == Some(&"**");
    let path = joined(rest, 0);
    let each = match (scope, last_any) {
        (Scope::Package, true) => vec![path.clone()],
        (Scope::Package, false) => vec![path.clone(), format!("{path}.py")],
        (Scope::Module, true) => vec![format!("{}/*.py", joined(rest, 1))],
        (Scope::Module, false) => vec![format!("{path}.py"), format!("{path}/__init__.py")],
    };
    let before = match rest.split_last() {
        Some((last, before)) if last.contains('*') => Some(before),
        Some(_) | None => None,
    };
    let deeper = before.is_some_and(|before| before.contains(&"**"));
    Globs {
        each,
        above: before.map(|before| format!("{}/__init__.py", joined(before, 0))),
        own: deeper.then(|| format!("{path}/__init__.py")),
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

/// A pattern written as globs, and why it grows less than its contract's,
/// where it does.
type Globbed = (Written, Option<Cause>);

/// The globs of a pattern below one folder: their texts, the files that they
/// name on the head, and whether one of them names none and is not written.
struct Below<'a> {
    /// The globs' texts.
    texts: Vec<String>,
    /// The files of compat's walk that they name.
    files: BTreeSet<&'a str>,
    /// Whether the glob of one kind of module names no file.
    one_kind: bool,
}

/// Returns the globs of the pattern of `rest`, its parts after the first,
/// in `scope` below the folder `top` of its first part, less the
/// `__init__.py` of the packages above what it names; none where a glob does
/// not read, or where that file is told from one that the pattern names by
/// no glob.
fn below<'a, R: Role>(
    drafting: &'a Drafting<'_, '_, '_, R>,
    (top, rest): (&str, &[&str]),
    scope: Scope,
) -> Option<Below<'a>> {
    let walked = drafting.places.walked(top);
    let naming = |glob: &str| -> Option<(String, BTreeSet<&'a str>)> {
        let text = Selector::written_path(glob);
        let selector = Selector::read(&text, "").ok()?;
        let held = walked.iter().copied();
        let held = held.filter(|path| selector.names_path(path) == Some(true));
        Some((text, held.collect()))
    };
    let globs = globs(top, rest, scope);
    let mut below = Below {
        texts: Vec::new(),
        files: BTreeSet::new(),
        one_kind: false,
    };
    for glob in &globs.each {
        let (text, held) = naming(glob)?;
        if held.is_empty() {
            below.one_kind = true;
        } else if !held.is_subset(&below.files) {
            below.files.extend(held);
            below.texts.push(text);
        }
    }
    let Some((above, held)) = globs.above.as_deref().and_then(naming) else {
        return Some(below);
    };
    if held.is_empty() || below.texts.is_empty() {
        return Some(below);
    }
    below.files.retain(|path| !held.contains(path));
    below.texts = vec![format!(
        "({} except {})",
        union(&below.texts),
        union(&[above])
    )];
    if let Some(own) = &globs.own {
        let (text, held) = naming(own)?;
        if held.is_empty() {
            return None;
        }
        below.files.extend(held);
        below.texts.push(text);
    }
    Some(below)
}

/// Returns the wild `expression` written in `scope` as a glob that names on
/// the head exactly the files that compat's expansion of it names, of
/// compat's walk: the globs of its parts from each folder of its first part,
/// less the `__init__.py` of the packages above what it names, and less each
/// other file that they name and compat does not. A glob that names no file
/// there is not written, since a path that names nothing refuses the check
/// (5.1 of `docs/spec/check.md`), so that a package added later under a
/// pattern that named modules alone on the head, or a module under one that
/// named packages alone, is not named until its glob is written: the cause
/// is then [`Cause::OneKind`]. None where it is no pattern, its first part
/// is one, a match is no module of the codebase, or no such globs name the
/// files of the expansion: it is then written module by module. Its paths
/// are the folders before its first `*`, so that a rule stands at or above
/// them and judges what the glob names later as well.
pub(super) fn globbed<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    expression: &Expression,
    scope: Scope,
) -> Option<Globbed> {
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
    let mut cause = None;
    for top in drafting.places.folders(first) {
        paths.push(before_wild(&top, rest));
        let below = below(drafting, (&top, rest), scope)?;
        globbed.extend(below.files);
        texts.extend(below.texts);
        if below.one_kind {
            cause = Some(Cause::OneKind);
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
    let written = Written {
        texts,
        paths,
        ..Written::default()
    };
    Some((written, cause))
}

/// Returns `expressions` written in `scope`, each wild one as its glob
/// where one names alike, else each module that compat expands it to; and
/// each wild one that does not grow as compat's does, with why; of the
/// modules that `keep` takes alone, where an expression's modules are not
/// all kept, its kept ones module by module.
pub(super) fn patterned<'e, R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    expressions: impl IntoIterator<Item = &'e Expression>,
    scope: Scope,
    keep: &dyn Fn(&str) -> bool,
) -> (Written, Vec<(Cause, &'e Expression)>) {
    let mut together = Written::default();
    let mut less = Vec::new();
    for expression in expressions {
        let names = drafting.modules.expand(expression);
        let kept: Vec<String> = names.iter().filter(|name| keep(name)).cloned().collect();
        if kept.is_empty() {
            continue;
        }
        let whole = kept.len() == names.len();
        if let Some((glob, cause)) = whole
            .then(|| globbed(drafting, expression, scope))
            .flatten()
        {
            together.extend(&glob);
            less.extend(cause.map(|cause| (cause, expression)));
            continue;
        }
        if expression.is_wild() {
            less.push((Cause::Expanded, expression));
        }
        for name in &kept {
            if let Some(one) = written(drafting, name, scope) {
                together.extend(&one);
            }
        }
    }
    (together, less)
}

/// Returns those of `expressions`, the values of the key `key` of
/// `drafted`, that name a module of the codebase, or an external package on
/// the side that is imported, each other one listed: a path or a glob that
/// names nothing refuses the check (5.1 of `docs/spec/check.md`), so that it
/// cannot be written ahead.
pub(super) fn naming<'e, R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (key, side, expressions): (&str, Side, &'e [Expression]),
    drafted: &mut Drafted,
) -> Vec<&'e Expression> {
    let mut naming = Vec::new();
    for expression in expressions {
        let mut names = drafting.modules.expand(expression).into_iter();
        if names.any(|name| drafting.modules.present(&name) && side.takes(drafting, &name)) {
            naming.push(expression);
        } else {
            drafted.leave(Cause::MatchesNoModule, (key, &expression.0), None);
        }
    }
    naming
}

/// Returns `set` less what `left` writes, as one selector's text.
pub(super) fn except(set: &[String], left: &[String]) -> String {
    if left.is_empty() {
        return union(set);
    }
    format!("{} except {}", union(set), union(left))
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
pub(crate) fn spelled(text: &str) -> String {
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
