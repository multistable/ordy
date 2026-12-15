// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests give and expect, written short: a source read into its
//! facts, and the values of the facts.

use std::num::NonZeroU32;

use facts::{Body, Clause, Facts, Guard, Imported, Origin, Place, Within};
use ordy_parse_ruff::{Ruff, extract};
use ports::Parser as _;

/// Returns what `read` gives, run on a thread whose stack is the one that
/// the parser states, as the engine's readers are: the extractor reads on
/// the thread that calls it, and spends the depth of a text there. A
/// reading that stops, or a thread that the system refuses, stops the test.
pub(crate) fn on_the_parser_s_stack<T: Send>(read: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        let reading = std::thread::Builder::new()
            .stack_size(Ruff.stack())
            .spawn_scoped(scope, read);
        match reading.map(std::thread::ScopedJoinHandle::join) {
            Ok(Ok(read)) => read,
            Ok(Err(stopped)) => std::panic::resume_unwind(stopped),
            Err(refused) => std::panic::resume_unwind(Box::new(format!(
                "The system gives no thread of the parser's stack: {refused}."
            ))),
        }
    })
}

/// Returns the facts of the file whose bytes are `bytes`, read on the
/// parser's stack.
pub(crate) fn extracted(bytes: &[u8]) -> Facts {
    on_the_parser_s_stack(|| extract(bytes))
}

/// Returns the facts of the file whose text is `source`.
pub(crate) fn read(source: &str) -> Facts {
    extracted(source.as_bytes())
}

/// Returns `count` as a line, a column or a level of dots: 1 for 0, which
/// none of them is.
fn counted(count: u32) -> NonZeroU32 {
    NonZeroU32::new(count).unwrap_or(NonZeroU32::MIN)
}

/// Returns the place at `line` and `column`, neither of them 0.
pub(crate) fn at(line: u32, column: u32) -> Place {
    Place {
        line: counted(line),
        column: counted(column),
    }
}

/// Returns the module `name` that `import` names, with no alias.
pub(crate) fn module(name: &str) -> Imported {
    Imported::Module {
        module: name.to_owned(),
        alias: None,
    }
}

/// Returns the module `name` that `import` names, bound to `alias`.
pub(crate) fn module_as(name: &str, alias: &str) -> Imported {
    Imported::Module {
        module: name.to_owned(),
        alias: Some(alias.to_owned()),
    }
}

/// Returns the name `name` that `from` imports from `origin`, with no alias.
pub(crate) fn from(origin: Origin, name: &str) -> Imported {
    Imported::Name {
        origin,
        name: name.to_owned(),
        alias: None,
    }
}

/// Returns the name `name` that `from` imports from `origin`, bound to `alias`.
pub(crate) fn from_as(origin: Origin, name: &str, alias: &str) -> Imported {
    Imported::Name {
        origin,
        name: name.to_owned(),
        alias: Some(alias.to_owned()),
    }
}

/// Returns the module `name`, named from the top.
pub(crate) fn absolute(name: &str) -> Origin {
    Origin::Absolute {
        module: name.to_owned(),
    }
}

/// Returns the module `level` dots up, then `name` if one is given.
pub(crate) fn relative(level: u32, name: Option<&str>) -> Origin {
    Origin::Relative {
        level: counted(level),
        module: name.map(str::to_owned),
    }
}

/// One import as a test states it: an import of the facts, with the bodies
/// and the guards that its statement stands in written out, from the
/// outside in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stated {
    /// What the import names.
    pub(crate) imported: Imported,
    /// Where its statement starts.
    pub(crate) place: Place,
    /// What its statement stands in, from the outside in.
    pub(crate) within: Vec<Within>,
    /// Whether its statement is written `lazy`.
    pub(crate) lazy: bool,
    /// Where its bound name is first used while its module loads.
    pub(crate) used_while_loading: Option<Place>,
}

/// Returns an import of `imported` whose statement starts at `line` and
/// `column`, in `within`, not lazy, whose bound name is not used while its
/// module loads.
pub(crate) fn import(imported: Imported, line: u32, column: u32, within: Vec<Within>) -> Stated {
    Stated {
        imported,
        place: at(line, column),
        within,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns what `facts` hold around a statement whose innermost enclosure
/// is `innermost`, from the outside in.
pub(crate) fn around(facts: &Facts, innermost: Option<u32>) -> Vec<Within> {
    facts.within(innermost).into_iter().cloned().collect()
}

/// Returns each import of `facts`, as a test states one.
pub(crate) fn imports(facts: &Facts) -> Vec<Stated> {
    facts
        .imports
        .iter()
        .map(|import| Stated {
            imported: import.imported.clone(),
            place: import.place,
            within: around(facts, import.within),
            lazy: import.lazy,
            used_while_loading: import.used_while_loading,
        })
        .collect()
}

/// Returns the body of the class `name`.
pub(crate) fn class(name: &str) -> Within {
    Within::Body(Body::Class {
        name: name.to_owned(),
    })
}

/// Returns the body of the function `name`.
pub(crate) fn function(name: &str) -> Within {
    Within::Body(Body::Function {
        name: name.to_owned(),
    })
}

/// Returns the body of the method `name`.
pub(crate) fn method(name: &str) -> Within {
    Within::Body(Body::Method {
        name: name.to_owned(),
    })
}

/// Returns `guard`, as one of what a statement stands in.
pub(crate) const fn guard(guard: Guard) -> Within {
    Within::Guard(guard)
}

/// Returns the guard of the clause `clause` of a `try` statement.
pub(crate) const fn tried(clause: Clause) -> Within {
    Within::Guard(Guard::Try(clause))
}

/// Returns, for each import of `facts`, the module that `import` names or
/// the name that `from` imports, and what its statement stands in.
pub(crate) fn stands(facts: &Facts) -> Vec<(String, Vec<Within>)> {
    facts
        .imports
        .iter()
        .map(|import| {
            let named = match &import.imported {
                Imported::Module { module, .. } => module.clone(),
                Imported::Name { name, .. } => name.clone(),
                Imported::Star { .. } => "*".to_owned(),
            };
            (named, around(facts, import.within))
        })
        .collect()
}

/// Returns, for each import of `facts`, where its bound name is first used
/// while its module loads.
pub(crate) fn used(facts: &Facts) -> Vec<Option<Place>> {
    facts
        .imports
        .iter()
        .map(|import| import.used_while_loading)
        .collect()
}
