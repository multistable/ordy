// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a list or a tuple written as a program's arguments runs, where its
//! interpreter is Python: the code after `-c`, the module after `-m`, or
//! the arguments of pytest after `-m pytest`, as Python 3.15 reads its own
//! options. A list that runs a script by its path, or whose interpreter is
//! no Python that the text names, runs nothing that is read.

use ruff_python_ast::{Expr, ExprAttribute};

use super::{DEEPEST, Folder};
use crate::folded::scopes::How;

/// What an argument list runs.
#[derive(Clone, Copy)]
pub(crate) enum Runs<'a> {
    /// `-c` and the expression after it, the code.
    Code(&'a Expr),
    /// `-cCODE`, the code written in the option itself.
    Attached(&'a str),
    /// `-m` and the expression after it, the module, but `pytest`.
    Module(&'a Expr),
    /// `-m pytest` and each argument after it.
    Pytest(&'a [Expr]),
}

/// The options of Python's own that take the next argument as their value.
const VALUED: [&str; 3] = ["-X", "-W", "--check-hash-based-pycs"];

/// Returns the text of `expression`, where it is a string literal.
fn literal(expression: &Expr) -> Option<&str> {
    if let Expr::StringLiteral(literal) = expression {
        return Some(literal.value.to_str());
    }
    None
}

/// Returns whether `option` is Python's `-c`, alone or ending a group of
/// options that take no value, as `-Ic`: the next argument is the code.
fn code_option(option: &str) -> bool {
    option.strip_prefix('-').is_some_and(|letters| {
        letters.ends_with('c') && letters.bytes().all(|letter| letter.is_ascii_alphabetic())
    })
}

/// Returns whether some of `elements`, a list's or a tuple's, is a literal
/// option that runs code or a module, `-c`, `-m`, `-Ic` or `-cCODE`: a list
/// worth reading as a program's arguments.
pub(crate) fn may_run(elements: &[Expr]) -> bool {
    elements
        .iter()
        .filter_map(literal)
        .any(|option| option == "-m" || code_option(option) || option.starts_with("-c"))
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
    /// Returns what `elements`, the items of a list or a tuple read in the
    /// scope at `scope`, run as a program's arguments: the first item that
    /// is Python, read past Python's options, a value after each of
    /// `VALUED`, to `-c`, `-cCODE` or `-m`; none where no item is Python,
    /// or where an item that is no literal option, a script's path or an
    /// item not worked out, comes before them.
    pub(crate) fn runs(&mut self, elements: &'a [Expr], scope: usize) -> Option<Runs<'a>> {
        let interpreter = elements
            .iter()
            .position(|element| self.python(element, scope, 0))?;
        let mut rest = elements.get(interpreter + 1..)?.iter().enumerate();
        while let Some((at, element)) = rest.next() {
            let option = literal(element)?;
            let after = interpreter + 1 + at + 1;
            if code_option(option) {
                return elements.get(after).map(Runs::Code);
            }
            if let Some(code) = option.strip_prefix("-c") {
                return Some(Runs::Attached(code));
            }
            if option == "-m" {
                let module = elements.get(after)?;
                if literal(module) == Some("pytest") {
                    return Some(Runs::Pytest(elements.get(after + 1..).unwrap_or_default()));
                }
                return Some(Runs::Module(module));
            }
            if !option.starts_with('-') {
                return None;
            }
            if VALUED.contains(&option) {
                rest.next();
            }
        }
        None
    }

    /// Returns whether `element`, read in the scope at `scope`, is Python
    /// as a program to run: `sys.executable`, a string that names Python
    /// in every way that it may be, or a name that the file binds plainly
    /// to one of these alone; `depth` steps below the item first asked.
    fn python(&mut self, element: &'a Expr, scope: usize, depth: usize) -> bool {
        if depth > DEEPEST {
            return false;
        }
        if let Expr::Attribute(ExprAttribute { value, attr, .. }) = element
            && attr.id.as_str() == "executable"
            && matches!(&**value, Expr::Name(module) if module.id.as_str() == "sys")
        {
            return true;
        }
        if let Expr::Name(name) = element {
            let binders = self.scopes.binders(scope, name.id.as_str());
            let scopes = self.scopes;
            let plain: Vec<(usize, &'a Expr)> = binders
                .iter()
                .flat_map(|(binder, named)| {
                    scopes
                        .ways(*binder, named)
                        .iter()
                        .map(move |way| match way {
                            How::Plain(value) => Some((*binder, *value)),
                            How::Import(..) | How::Each(_) | How::Other => None,
                        })
                })
                .collect::<Option<Vec<_>>>()
                .unwrap_or_default();
            return !plain.is_empty()
                && binders.iter().all(|(binder, _)| !scopes.unseen(*binder))
                && plain
                    .into_iter()
                    .all(|(binder, value)| self.python(value, binder, depth + 1));
        }
        if !matches!(
            element,
            Expr::StringLiteral(_) | Expr::FString(_) | Expr::BinOp(_)
        ) {
            return false;
        }
        let ways = self.alternatives(element, scope);
        !ways.is_empty() && ways.iter().all(|way| way.known().is_some_and(names_python))
    }
}
