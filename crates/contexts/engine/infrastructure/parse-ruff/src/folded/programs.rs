// SPDX-License-Identifier: MIT OR Apache-2.0
//! The programs that a file runs, as nested programs: the modules that
//! each one's code imports, read from its own facts, a module that `-m`
//! runs, and the paths that a child pytest is given. A program whose code
//! is not worked out, does not parse whole, or loads a module by its name
//! otherwise than by an import statement, is any string, which linking
//! reads as unresolved.

use std::collections::BTreeSet;

use facts::{Imported, Origin, ParseStatus, Values};

use crate::extract::{EXTRACTOR, extract};

/// Where a program's code runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Ran {
    /// In a process of its own, as `-c` runs it: it has no package, and a
    /// relative import of it loads nothing.
    Apart,
    /// In its caller's module, as `exec` runs it: a relative import of it
    /// is read from the caller's package, which is not worked out here.
    Within,
    /// In its caller's module, given no builtins: its own import
    /// statements find no `__import__` and load nothing, where it never
    /// names `__builtins__`, through which it may store one; read as
    /// [`Ran::Within`] otherwise.
    Sealed,
}

/// Returns any string, the value of what is not worked out.
pub(super) fn any() -> Values {
    Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    }
}

/// Returns the modules that `code` imports, each named from the top: the
/// module of `import a.b`, `a.b`; of `from a.b import c`, `a.b.c`, which
/// linking reads as the module `c` where there is one and else as `a.b`;
/// and of `from a.b import *`, `a.b`. None where a statement of it is not
/// read for its depth, where it calls a function that loads modules by
/// their names or runs a program of its own, or, for code that runs in its
/// caller's module, where it imports by a relative name. Code that does
/// not parse runs nothing, and imports none; code given no builtins, as
/// [`Ran::Sealed`] says, imports none by its import statements. Code is a `str`, whose
/// declaration of an encoding Python does not read, so neither is it read
/// here: the code is read as it is, its first two lines moved down by two.
fn imported(code: &str, ran: Ran) -> Option<BTreeSet<String>> {
    let mut facts = extract(code.as_bytes());
    if let ParseStatus::Encoded { .. } = facts.header.parse {
        facts = extract(format!("\n\n{code}").as_bytes());
    }
    if let ParseStatus::Invalid(_) = facts.header.parse {
        return Some(BTreeSet::new());
    }
    if !facts.whole(EXTRACTOR) || !facts.calls.is_empty() {
        return None;
    }
    if ran == Ran::Sealed && !code.contains("__builtins__") {
        return Some(BTreeSet::new());
    }
    let mut names = BTreeSet::new();
    for import in &facts.imports {
        match &import.imported {
            Imported::Module { module, .. }
            | Imported::Star {
                origin: Origin::Absolute { module },
            } => {
                names.insert(module.clone());
            }
            Imported::Name {
                origin: Origin::Absolute { module },
                name,
                ..
            } => {
                names.insert(format!("{module}.{name}"));
            }
            Imported::Name {
                origin: Origin::Relative { .. },
                ..
            }
            | Imported::Star {
                origin: Origin::Relative { .. },
            } => {
                if ran != Ran::Apart {
                    return None;
                }
            }
        }
    }
    Some(names)
}

/// Returns what a program whose code may be each of `values`, none where
/// it may be no `str`, run where `ran` says, loads: the modules that every
/// known code imports, and any string where a code is not known, is no
/// `str` or does not read whole.
pub(super) fn code(values: Option<Values>, ran: Ran) -> Values {
    let Some(Values::Known(codes)) = values else {
        return any();
    };
    let mut names = BTreeSet::new();
    for code in &codes {
        match imported(code, ran) {
            Some(each) => names.extend(each),
            None => return any(),
        }
    }
    Values::Known(names.into_iter().collect())
}

/// Returns what `python -m` loads of a module that may be each of
/// `values`: each known name followed by `.__main__`, which linking reads
/// as the package's `__main__` where the name is a package's and else as
/// the module itself, with the packages on the way; an open value as it
/// is.
pub(super) fn module(values: Values) -> Values {
    match values {
        Values::Known(names) => {
            let run: BTreeSet<String> = names
                .into_iter()
                .map(|name| format!("{name}.__main__"))
                .collect();
            Values::Known(run.into_iter().collect())
        }
        Values::Open { .. } => values,
    }
}

/// Returns what a child pytest is given among `items`, the texts that each
/// may be: each text that is no option, a test's node `file::test` cut to
/// its file, which linking reads as a path where a file or a folder bears
/// it, and `--doctest-modules`, which collects every module beneath a
/// folder; any string where an item is not worked out, since it may be a
/// path, or where none is given but options, since pytest then runs what
/// its configuration names.
pub(super) fn items(items: &[Option<Vec<String>>]) -> Values {
    let mut kept = BTreeSet::new();
    let mut given = false;
    for item in items {
        let Some(texts) = item else {
            return any();
        };
        for text in texts {
            if text == "--doctest-modules" {
                kept.insert(text.clone());
            } else if !text.starts_with('-') {
                let path = text.split("::").next().unwrap_or(text);
                kept.insert(path.trim_end_matches('/').to_owned());
                given = true;
            }
        }
    }
    if !given {
        return any();
    }
    Values::Known(kept.into_iter().collect())
}
