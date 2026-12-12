// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a program's arguments run, written as a list or a tuple, lists and
//! tuples joined by `+`, or passed to a call that runs a program one by one
//! or as a list after the program's path, where their interpreter is
//! Python: the code of `-c`, the module of `-m`, or pytest's arguments
//! after `-m pytest`, each option read as Python 3.15 reads its own. A
//! program that the text names as another than Python runs nothing that is
//! read, unless Python is named after it, as a wrapper names it; a program
//! that it does not work out is read as Python. A script or the standard
//! input run instead runs nothing that is read, and an option that is not
//! worked out leaves what the arguments run unread.

use std::collections::HashMap;

use ruff_python_ast::{Expr, ExprAttribute};

use super::{DEEPEST, Folder};
use crate::folded::scopes::{Found, How, Name, Unseen};

/// A text that a program's arguments give: an item to fold, or the text
/// written after an option in the option itself.
#[derive(Clone)]
pub(crate) enum Item<'a> {
    /// An item, folded as a string's value is.
    Written(&'a Expr),
    /// A text written in an option, as `-cCODE` writes `CODE`.
    Text(String),
}

/// What a program's arguments run.
pub(crate) enum Runs<'a> {
    /// `-c` and its code.
    Code(Item<'a>),
    /// `-m` and its module, but pytest.
    Module(Item<'a>),
    /// `-m pytest` and each item after it.
    Pytest(Vec<&'a Expr>),
    /// An option that is not worked out, or arguments that a call passes
    /// where the program's own name may stand anywhere, which may run
    /// anything.
    Unread,
}

/// What an item of a program's arguments is as the program to run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Program {
    /// Python, as the text names it.
    Python,
    /// Another program, as the text names it.
    Other,
    /// Not worked out: read as Python.
    Unknown,
}

/// The names that a reading of programs is following, each by the scope
/// that binds it, and what each name read is. A name met again while its
/// own bindings are read is not worked out, which every name that reads it
/// then is too, so that each answer, once read, is the same whatever the
/// order of the reading.
#[derive(Default)]
struct Kinds<'a> {
    /// The names whose bindings are being read.
    open: Vec<(usize, Name<'a>)>,
    /// What each name read is.
    read: HashMap<(usize, Name<'a>), Program>,
}

/// Returns the text of `expression`, where it is a string literal.
fn literal(expression: &Expr) -> Option<&str> {
    if let Expr::StringLiteral(literal) = expression {
        return Some(literal.value.to_str());
    }
    None
}

/// Returns whether `option` is an option of Python's that runs code or a
/// module: `-c` or `-m`, alone, ending a group of options that take no
/// value, as `-Ic` or `-sm`, or with its code or its module written after
/// it, as `-cCODE`, `-mMOD` or `-scCODE`.
pub(crate) fn opens_a_program(option: &str) -> bool {
    let Some(letters) = option
        .strip_prefix('-')
        .filter(|rest| !rest.starts_with('-'))
    else {
        return false;
    };
    for letter in letters.chars() {
        if matches!(letter, 'c' | 'm') {
            return true;
        }
        if matches!(letter, 'X' | 'W') || !letter.is_ascii_alphabetic() {
            return false;
        }
    }
    false
}

/// Returns whether some of `items`, a program's arguments, is a literal
/// option that runs code or a module, or is an attribute or a name
/// `executable`: arguments worth reading.
pub(crate) fn may_run(items: &[&Expr]) -> bool {
    items.iter().any(|item| {
        literal(item).is_some_and(opens_a_program)
            || matches!(item, Expr::Attribute(ExprAttribute { attr, .. }) if attr.id.as_str() == "executable")
            || matches!(item, Expr::Name(name) if name.id.as_str() == "executable")
    })
}

/// Returns whether `text` names Python as a program: `python`, with a
/// version of digits and dots or none, after the last `/` or `\`, and
/// `.exe` or nothing after it.
fn names_python(text: &str) -> bool {
    let base = text.rsplit(['/', '\\']).next().unwrap_or(text);
    let base = base.strip_suffix(".exe").unwrap_or(base);
    base.strip_prefix("python").is_some_and(|version| {
        version
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'.')
    })
}

impl<'a> Folder<'a, '_> {
    /// Returns what `items`, a program's arguments read in the scope at
    /// `scope`, run: from the first item that names Python, as a wrapper
    /// such as `uv run python` names it too, or else the first item, the
    /// program, where it is not worked out, and past the items after it that name
    /// Python too, as a program's own name repeats it, Python's options are
    /// read, a group of letters as each letter, `-X` and `-W` with their
    /// values, to `-c` and its code or `-m` and its module, pytest where
    /// that is `pytest`. None where no item may be Python, or where a
    /// script, the file itself by `__file__` among them, the standard input,
    /// `--help` or `--version` comes before either; unread where an option
    /// is not worked out.
    pub(crate) fn runs(&mut self, items: &[&'a Expr], scope: usize) -> Option<Runs<'a>> {
        let mut known = Kinds::default();
        let kinds: Vec<Program> = items
            .iter()
            .map(|item| self.program(item, scope, 0, &mut known))
            .collect();
        let first = (kinds.first() == Some(&Program::Unknown)).then_some(0);
        let interpreter = kinds
            .iter()
            .position(|kind| *kind == Program::Python)
            .or(first)?;
        // A starred item that ends the arguments may hold every one of them.
        if interpreter + 1 == items.len()
            && items
                .get(interpreter)
                .is_some_and(|item| item.is_starred_expr())
        {
            return Some(Runs::Unread);
        }
        let mut at = interpreter + 1;
        while kinds.get(at) == Some(&Program::Python) {
            at += 1;
        }
        while let Some(item) = items.get(at) {
            at += 1;
            if self.the_file_itself(item, scope) {
                return None;
            }
            let Some(option) = self.one_text(item, scope) else {
                return Some(Runs::Unread);
            };
            if option == "--check-hash-based-pycs" {
                at += 1;
                continue;
            }
            if option.starts_with("--") && !matches!(option.as_str(), "--" | "--help" | "--version")
            {
                continue;
            }
            let letters = option
                .strip_prefix('-')
                .filter(|letters| !letters.is_empty() && !letters.starts_with('-'))?;
            for (place, letter) in letters.char_indices() {
                let rest = letters.get(place + letter.len_utf8()..).unwrap_or_default();
                if matches!(letter, 'X' | 'W') {
                    at += usize::from(rest.is_empty());
                    break;
                }
                if matches!(letter, 'h' | 'V' | '?') {
                    return None;
                }
                if !matches!(letter, 'c' | 'm') {
                    continue;
                }
                let given = if rest.is_empty() {
                    at += 1;
                    Item::Written(items.get(at - 1)?)
                } else {
                    Item::Text(rest.to_owned())
                };
                if letter == 'c' {
                    return Some(Runs::Code(given));
                }
                let named = match &given {
                    Item::Written(module) => self.one_text(module, scope),
                    Item::Text(text) => Some(text.clone()),
                };
                if named.as_deref() == Some("pytest") {
                    return Some(Runs::Pytest(items.get(at..).unwrap_or_default().to_vec()));
                }
                return Some(Runs::Module(given));
            }
        }
        None
    }

    /// Returns whether `item`, read in the scope at `scope`, is `__file__`
    /// where the file binds that name nowhere, and nothing may bind its
    /// names unseen: the path of the file itself,
    /// which a program run so runs as a script, loading what the file loads.
    fn the_file_itself(&self, item: &Expr, scope: usize) -> bool {
        matches!(item, Expr::Name(name) if name.id.as_str() == "__file__")
            && self.scopes.unseen == Unseen::Nothing
            && self
                .scopes
                .named(scope, "__file__")
                .is_some_and(|named| matches!(self.scopes.lookup(scope, &named), Found::Unbound))
    }

    /// Returns the one text that `item`, read in the scope at `scope`, is
    /// in every way that it may be; none where it is not worked out.
    fn one_text(&mut self, item: &'a Expr, scope: usize) -> Option<String> {
        if let Some(text) = literal(item) {
            return Some(text.to_owned());
        }
        if item.is_starred_expr() {
            return None;
        }
        let ways = self.alternatives(item, scope);
        let first = ways.first()?.known()?.to_owned();
        ways.iter()
            .all(|way| way.known() == Some(first.as_str()))
            .then_some(first)
    }

    /// Returns what `item`, read in the scope at `scope`, is as the program
    /// to run: Python where it is `sys.executable`, a string that names
    /// Python in every way that it may be, or a name that the file binds
    /// plainly to such alone; another program where it is a string, or a
    /// name bound plainly to strings, known in every way and none naming
    /// Python; and not worked out otherwise, a name met again while its own
    /// bindings are read among them. Each name is read once (`known`), and
    /// the reading stops at its first binding not worked out. `depth` steps
    /// below the item first asked.
    fn program(
        &mut self,
        item: &'a Expr,
        scope: usize,
        depth: usize,
        known: &mut Kinds<'a>,
    ) -> Program {
        if depth > DEEPEST {
            return Program::Unknown;
        }
        if let Expr::Attribute(ExprAttribute { value, attr, .. }) = item
            && attr.id.as_str() == "executable"
            && matches!(&**value, Expr::Name(module) if module.id.as_str() == "sys")
        {
            return Program::Python;
        }
        if let Expr::Name(name) = item {
            let binders = self.scopes.binders(scope, name.id.as_str());
            if binders.is_empty() {
                return Program::Unknown;
            }
            let mut kind = None;
            for (binder, named) in binders {
                let found = self.program_bound(binder, named, depth, known);
                if found == Program::Unknown || kind.is_some_and(|kind| kind != found) {
                    return Program::Unknown;
                }
                kind = Some(found);
            }
            return kind.unwrap_or(Program::Unknown);
        }
        if !matches!(
            item,
            Expr::StringLiteral(_) | Expr::FString(_) | Expr::BinOp(_)
        ) {
            return Program::Unknown;
        }
        let ways = self.alternatives(item, scope);
        let texts: Option<Vec<&str>> = ways.iter().map(|way| way.known()).collect();
        let Some(texts) = texts.filter(|texts| !texts.is_empty()) else {
            return Program::Unknown;
        };
        if texts.iter().all(|text| names_python(text)) {
            Program::Python
        } else if texts.iter().any(|text| names_python(text)) {
            Program::Unknown
        } else {
            Program::Other
        }
    }

    /// Returns what the name `named`, as the scope at `binder` binds it, is
    /// as the program to run (`program`): what each of its plain bindings
    /// is where they are all one, read once; not worked out where it may be
    /// bound unseen, otherwise than plainly, or while its own bindings are
    /// read.
    fn program_bound(
        &mut self,
        binder: usize,
        named: Name<'a>,
        depth: usize,
        known: &mut Kinds<'a>,
    ) -> Program {
        let key = (binder, named);
        if let Some(kind) = known.read.get(&key) {
            return *kind;
        }
        if known.open.contains(&key) || self.scopes.unseen(binder) {
            return Program::Unknown;
        }
        let scopes = self.scopes;
        let ways = scopes.ways(binder, &key.1);
        known.open.push(key.clone());
        let mut kind = None;
        for way in ways {
            let How::Plain(value) = way else {
                kind = Some(Program::Unknown);
                break;
            };
            let found = self.program(value, binder, depth + 1, known);
            if found == Program::Unknown || kind.is_some_and(|kind| kind != found) {
                kind = Some(Program::Unknown);
                break;
            }
            kind = Some(found);
        }
        known.open.pop();
        let kind = kind.unwrap_or(Program::Unknown);
        known.read.insert(key, kind);
        kind
    }
}
