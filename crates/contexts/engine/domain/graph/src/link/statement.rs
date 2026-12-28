// SPDX-License-Identifier: MIT OR Apache-2.0
//! One import of a file as it is written: where it stands and when it loads, what it binds, and the dotted name that it is looked up by, read from the module name of its file (2.6, 2.18, 2.21 and 2.23 of `docs/spec/graph.md`).

use facts::{Facts, Import, Imported, Origin, Raised, Within};

use super::codebase::LazyMode;
use super::hop::{Made, MainGuard, hop_word};
use super::lazy::LazyModules;
use super::names::Named;
use crate::edge::Loads;
use crate::name::is_dotted;

/// One import of a file, as it is written: what it names is looked up
/// once the module names are known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Statement<'given> {
    /// The import, as the file's facts hold it.
    pub(super) import: &'given Import,
    /// The hop word of where the statement stands.
    pub(super) loads: Loads,
    /// The name that the statement binds in its file, where it binds one.
    pub(super) binds: Option<&'given str>,
    /// Whether the import is a star import.
    pub(super) star: bool,
    /// Whether the statement stands in the body of a class, a function or
    /// a method, where it binds no name of its module.
    pub(super) in_a_body: bool,
    /// Where the statement starts in its file, which the imports of one
    /// statement share: what the statement is known by (2.18).
    pub(super) at: (u32, u32),
    /// Whether the statement stands in a `try` clause that catches its
    /// failure, with no body of a function or a method between the two,
    /// as its file's facts say, where the failure raises
    /// `ModuleNotFoundError` and where it raises a plain `ImportError`
    /// (2.60).
    pub(super) caught: [bool; 2],
}

/// What an import asks, written in a file of one module name: the dotted
/// name that it is looked up by, and the name that it imports from a
/// module, where it is `from a.b import c`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Asked<'given> {
    /// The dotted name looked up: the whole name of `import a.b.c`, the
    /// module of a star, and `a.b.c` for `from a.b import c` (2.21).
    pub(super) name: String,
    /// The name imported, `c`, of `from a.b import c`.
    pub(super) from: Option<&'given str>,
}

/// Returns the dotted name that `origin` names, written in a file whose
/// module name is `named`: the name itself where it is written from the
/// top; and for a relative name the file's package, less one part fewer
/// than the level's count, and then what follows the dots (2.23). `Err`
/// holds the dots and the module named after them, where the file has no
/// package or the level leaves no part of it.
pub(super) fn from_the_top(origin: &Origin, named: Option<&Named<'_>>) -> Result<String, String> {
    match origin {
        Origin::Absolute { module } => Ok(module.clone()),
        Origin::Relative { level, module } => {
            let dots = usize::try_from(level.get()).unwrap_or(usize::MAX);
            let written = || format!("{}{}", ".".repeat(dots), module.as_deref().unwrap_or(""));
            let package = named.and_then(Named::package).ok_or_else(written)?;
            let kept = package
                .len()
                .checked_sub(dots.saturating_sub(1))
                .filter(|kept| *kept > 0);
            let mut name: Vec<&str> = package
                .get(..kept.ok_or_else(written)?)
                .ok_or_else(written)?
                .to_vec();
            name.extend(module.as_deref());
            Ok(name.join("."))
        }
    }
}

/// Returns whether the dotted name that `imported` writes, after `import`
/// or after `from` and any dots of a level, is whole: none of its parts is
/// empty. The grammar refuses a name with an empty part, as `import a.b.`
/// and `from .a..b import c` write, and reads what it can of the statement,
/// so that a file that is not admitted may hold one: it names no module,
/// and the statement is not read (2.34).
pub(super) fn whole(imported: &Imported) -> bool {
    match imported {
        Imported::Module { module, .. } => is_dotted(module),
        Imported::Name { origin, .. } | Imported::Star { origin } => match origin {
            Origin::Absolute { module } => is_dotted(module),
            Origin::Relative { module, .. } => module.as_deref().is_none_or(is_dotted),
        },
    }
}

/// Returns the dot that joins a name to `written`, a relative name as it
/// is written: none after its dots alone.
fn dot(written: &str) -> &'static str {
    if written.ends_with('.') { "" } else { "." }
}

/// Returns what `imported` asks, written in a file whose module name is
/// `named`, or that has none (2.21, 2.23). `Err` holds a relative name
/// that names nothing, as it is written: its dots, the module named
/// after them and the name imported, which its missing import is kept
/// by (2.27).
pub(super) fn asked<'given>(
    imported: &'given Imported,
    named: Option<&Named<'_>>,
) -> Result<Asked<'given>, String> {
    match imported {
        Imported::Module { module, .. } => Ok(Asked {
            name: module.clone(),
            from: None,
        }),
        Imported::Star { origin } => Ok(Asked {
            name: from_the_top(origin, named)?,
            from: None,
        }),
        Imported::Name { origin, name, .. } => {
            let module = from_the_top(origin, named)
                .map_err(|written| format!("{written}{}{name}", dot(&written)))?;
            Ok(Asked {
                name: format!("{module}.{name}"),
                from: Some(name),
            })
        }
    }
}

/// What the imports of one file are read with: the file's facts, its
/// module name, the modules that it lists as lazy, and the codebase's
/// lazy mode.
pub(super) struct Reader<'file, 'given> {
    /// The file's facts, which hold what each statement stands in.
    pub(super) facts: &'given Facts,
    /// The file's module name, where it has one.
    pub(super) named: Option<&'file Named<'given>>,
    /// The modules that the file lists as lazy.
    pub(super) lazy: &'file LazyModules<'given>,
    /// The lazy mode of the codebase's runs.
    pub(super) mode: LazyMode,
}

impl Reader<'_, '_> {
    /// Returns whether the run's lazy mode, or the file's list of lazy
    /// modules, makes `import` lazy: the list holds the module that the
    /// statement names, `a.b.c` for `import a.b.c` and `a.b` for `from
    /// a.b import c`, a relative name read from the file's package.
    fn makes_lazy(&self, import: &Import) -> Made {
        let module = match &import.imported {
            Imported::Module { module, .. } => Some(module.clone()),
            Imported::Name { origin, .. } | Imported::Star { origin } => {
                from_the_top(origin, self.named).ok()
            }
        };
        let listed = module.is_some_and(|module| self.lazy.holds(&module, import.place));
        if self.mode == LazyMode::All || listed {
            Made::Lazy
        } else {
            Made::AsWritten
        }
    }
}

impl<'given> Statement<'given> {
    /// Returns the name that the statement binds at the top level of its
    /// file, where it makes one there (2.24): none for a statement in
    /// the body of a class, a function or a method, and none in the body
    /// of an `if TYPE_CHECKING:`.
    pub(super) fn makes(&self) -> Option<&'given str> {
        let at_the_top = !self.in_a_body && self.loads != Loads::ForTypes;
        self.binds.filter(|_| at_the_top)
    }

    /// Returns `import` as it is written in the file of `reader`: with
    /// the hop word of where its statement stands, read under the lazy
    /// mode and the file's list of lazy modules (2.6).
    pub(super) fn read(import: &'given Import, reader: &Reader<'_, 'given>) -> Self {
        let within = reader.facts.within(import.within);
        Self {
            import,
            loads: hop_word(
                import,
                &within,
                if reader.facts.in_main_guard(import.within) {
                    MainGuard::Within
                } else {
                    MainGuard::Outside
                },
                reader.makes_lazy(import),
            ),
            binds: import.binds(),
            star: matches!(import.imported, Imported::Star { .. }),
            at: (import.place.line.get(), import.place.column.get()),
            in_a_body: within
                .iter()
                .any(|around| matches!(around, Within::Body(_))),
            caught: [Raised::ModuleNotFoundError, Raised::ImportError]
                .map(|raised| reader.facts.caught(import.within, raised)),
        }
    }
}
