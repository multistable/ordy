// SPDX-License-Identifier: MIT OR Apache-2.0
//! A drawn codebase given to `link`, as files with their facts, and to the reference model, as its own codebase: the hop word of each statement, read by a table of this file from where it stands, the name that each import binds, and the names that each file binds by a definition.

use std::num::NonZeroU32;

use facts::{
    Body, Catches, Catching, Change, Clause, ContentId, Defined, Definition, Enclosure, Extent,
    Extractor, Facts, Guard, Header, Names, ParseStatus, Place, Within,
};
use model::graph::Loads;
use model::written::{Caught, Found, Rooted, package};
use model::{Imported, Origin};
use ordy_graph::{Kind, LazyMode};

use super::{Layout, Stands, Statement, Written};

/// Returns the module that `imported`, written in the file at `path`,
/// names from the top: `a.b.c` for `import a.b.c`, `a.b` for `from a.b
/// import c`, and a relative name read from the file's package; none
/// where a relative name names nothing.
pub(crate) fn asked(imported: &Imported, path: &str, codebase: &model::Codebase) -> Option<String> {
    let origin = match imported {
        Imported::Module { module } => return Some(module.clone()),
        Imported::Name { origin, .. } | Imported::Star { origin } => origin,
    };
    match origin {
        Origin::Absolute { module } => Some(module.clone()),
        Origin::Relative { level, module } => {
            let package = package(path, codebase)?;
            let mut parts: Vec<&str> = package.split('.').collect();
            let dropped = usize::try_from(level.get()).ok()?.checked_sub(1)?;
            let kept = parts.len().checked_sub(dropped).filter(|kept| *kept > 0)?;
            parts.truncate(kept);
            parts.extend(module.as_deref());
            Some(parts.join("."))
        }
    }
}

/// The place of a drawn list of lazy modules, and of a use: the first
/// line.
const PLACE: Place = Place {
    line: NonZeroU32::MIN,
    column: NonZeroU32::MIN,
};

/// Returns the place of each definition of the file at `file` of a drawn
/// codebase: the first line for one file, above every import, which
/// stand on the lines 2 to 10, and the line 11 for the next, under them
/// all, so that a `from` statement of a package's file finds the name
/// bound in the one and not in the other (2.24).
fn defined_on(file: usize) -> Place {
    let line = if file.is_multiple_of(2) { 1 } else { 11 };
    Place {
        line: NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN),
        column: NonZeroU32::MIN,
    }
}

/// Returns the innermost of `chain` as its index among `enclosures`, to
/// which each body and guard of the chain is added once, after the one
/// that it stands in, none of them the enclosure at `apart`; none for a
/// chain of nothing.
fn enclosed(
    enclosures: &mut Vec<Enclosure>,
    chain: Vec<Within>,
    apart: Option<u32>,
) -> Option<u32> {
    let mut inside = None;
    for within in chain {
        let enclosure = Enclosure { within, inside };
        let held = (0..)
            .zip(enclosures.iter())
            .position(|(at, held)| *held == enclosure && Some(at) != apart);
        let at = held.unwrap_or_else(|| {
            enclosures.push(enclosure);
            enclosures.len().saturating_sub(1)
        });
        inside = u32::try_from(at).ok();
    }
    inside
}

/// The enclosures of one file's facts, each held once, and the main
/// guard's index among them once a statement stands in one: the body of a
/// top-level `if` held apart from that of any other.
#[derive(Default)]
struct Held {
    /// The enclosures, in the order that statements first stand in them.
    enclosures: Vec<Enclosure>,
    /// The index of the main guard, where a statement stands in one.
    main: Option<u32>,
}

impl Held {
    /// Returns the index of the innermost enclosure that a statement that
    /// stands at `stands` stands in, held once; none at the top level.
    fn stands(&mut self, stands: Stands) -> Option<u32> {
        if stands != Stands::Main {
            return enclosed(&mut self.enclosures, stands.within(), self.main);
        }
        let enclosures = &mut self.enclosures;
        let main = self.main.get_or_insert_with(|| {
            enclosures.push(Enclosure {
                within: Within::Guard(Guard::If),
                inside: None,
            });
            u32::try_from(enclosures.len().saturating_sub(1)).unwrap_or(u32::MAX)
        });
        Some(*main)
    }
}

impl Statement {
    /// Returns the import as a file's facts hold it, with what it stands
    /// in among `held`.
    fn as_facts(&self, held: &mut Held) -> facts::Import {
        let origin = |origin: &Origin| match origin {
            Origin::Absolute { module } => facts::Origin::Absolute {
                module: module.clone(),
            },
            Origin::Relative { level, module } => facts::Origin::Relative {
                level: *level,
                module: module.clone(),
            },
        };
        let alias = self.alias.map(str::to_owned);
        let imported = match &self.imported {
            Imported::Module { module } => facts::Imported::Module {
                module: module.clone(),
                alias,
            },
            Imported::Name { origin: from, name } => facts::Imported::Name {
                origin: origin(from),
                name: name.clone(),
                alias,
            },
            Imported::Star { origin: from } => facts::Imported::Star {
                origin: origin(from),
            },
        };
        facts::Import {
            imported,
            place: Place {
                line: self.line,
                column: NonZeroU32::MIN,
            },
            within: held.stands(self.stands),
            lazy: self.lazy,
            used_while_loading: self.used.then_some(PLACE),
        }
    }

    /// Returns the hop word of the statement, as 2.6 of the graph page
    /// reads where it stands: for types only in the body of an `if
    /// TYPE_CHECKING:`; else later in a function or a method, or in a main
    /// guard; else at
    /// import, or later where its bound name is not used while its module
    /// loads and it is lazy: written `lazy`, or made lazy by the run's
    /// mode or its file's list, outside a class body, the `try` clause
    /// and a star import, which Python keeps eager.
    fn loads(&self) -> Loads {
        match self.stands {
            Stands::TypeChecking
            | Stands::FunctionUnderTypeChecking
            | Stands::TypeCheckingInFunction => Loads::ForTypes,
            Stands::Function | Stands::Method | Stands::ClassInFunction | Stands::Main => {
                Loads::Later
            }
            Stands::Top | Stands::If | Stands::With | Stands::Class | Stands::Try => {
                let kept_eager = matches!(self.stands, Stands::Class | Stands::Try)
                    || matches!(self.imported, Imported::Star { .. });
                let lazy = self.lazy || (self.made_lazy && !kept_eager);
                if lazy && !self.used {
                    Loads::Later
                } else {
                    Loads::AtImport
                }
            }
        }
    }

    /// Returns the import as the model takes it, with its hop word, the
    /// line on which its statement starts, the name that it binds at the
    /// top level of its file, and whether it is caught: in the `try`
    /// clause of the file at the place `file`, where that clause catches
    /// (2.60).
    pub(crate) fn as_modelled(&self, file: usize) -> model::Import {
        model::Import {
            imported: self.imported.clone(),
            loads: self.loads(),
            statement: None,
            line: self.line,
            binds: self.binds().map(str::to_owned),
            caught: if self.stands == Stands::Try {
                Written::catches(file)
            } else {
                Caught::Nothing
            },
        }
    }

    /// Returns the name that the import binds in its module, where it
    /// stands where a statement binds one: its alias, else the first part
    /// of `import a.b`, else the name imported.
    fn binds(&self) -> Option<&str> {
        let written = match &self.imported {
            Imported::Module { module } => module.split('.').next(),
            Imported::Name { name, .. } => Some(name.as_str()),
            Imported::Star { .. } => None,
        };
        self.stands
            .binds_in_the_module()
            .then_some(self.alias.or(written))
            .flatten()
    }
}

/// Returns the root `root` and those after it, `more`, as one project
/// gives them: stated where there are several, and inferred where there
/// is one, by `stated` and `inferred`.
fn rooted<R>(
    roots: &[String],
    stated: impl Fn(String, Vec<String>) -> R,
    inferred: impl Fn(String) -> R,
) -> Option<R> {
    let (first, more) = roots.split_first()?;
    Some(if more.is_empty() {
        inferred(first.clone())
    } else {
        stated(first.clone(), more.to_vec())
    })
}

impl Written {
    /// Returns what is found of the codebase's roots, as the model holds
    /// it: the roots given, or each project with the roots that it gives.
    pub(crate) fn found(&self) -> Found {
        let stated = |root, more| Rooted::Stated {
            root,
            more,
            dropped: Vec::new(),
        };
        let inferred = |root| Rooted::Inferred {
            roots: vec![root],
            dropped: Vec::new(),
        };
        match &self.layout {
            Layout::Given(roots) => Found::Given(roots.clone()),
            Layout::Projects(projects) => Found::Projects(
                projects
                    .iter()
                    .filter_map(|(folder, roots)| {
                        Some((folder.clone(), rooted(roots, stated, inferred)?))
                    })
                    .collect(),
            ),
        }
    }

    /// Returns what is found of the codebase's roots, as `link` takes it.
    pub(crate) fn found_to_link(&self) -> ordy_graph::Found {
        let stated = |root, more| ordy_graph::Rooted::Stated {
            root,
            more,
            dropped: Vec::new(),
        };
        let inferred = |root| ordy_graph::Rooted::Inferred {
            roots: vec![root],
            dropped: Vec::new(),
        };
        match &self.layout {
            Layout::Given(roots) => ordy_graph::Found::Given(roots.clone()),
            Layout::Projects(projects) => ordy_graph::Found::Projects(
                projects
                    .iter()
                    .filter_map(|(folder, roots)| {
                        Some((folder.clone(), rooted(roots, stated, inferred)?))
                    })
                    .collect(),
            ),
        }
    }

    /// Marks each import that the run's lazy mode, or its file's list of
    /// lazy modules, makes lazy: under the mode `all` every one, and else
    /// one whose module, from the top, its file lists.
    pub(super) fn mark_lazy(&mut self) {
        let bare = self.defined();
        let all = self.lazy == LazyMode::All;
        for ((path, imports), listed) in self.paths.iter().zip(&mut self.imports).zip(&self.listed)
        {
            for import in imports {
                let module = asked(&import.imported, path, &bare);
                let listed = listed.as_ref().zip(module);
                import.made_lazy =
                    all || listed.is_some_and(|(list, module)| list.contains(&module));
            }
        }
    }

    /// Returns each file's facts, in the order of the paths: its imports,
    /// and its definitions that stand in no function or method, whose
    /// bodies' names a file's facts leave out.
    pub(crate) fn facts(&self) -> Vec<Facts> {
        let in_function = |within: &[Within]| {
            within.iter().any(|around| {
                matches!(
                    around,
                    Within::Body(Body::Function { .. } | Body::Method { .. })
                )
            })
        };
        let definitions = |file: usize, held: &mut Held| {
            let drawn = self.definitions.get(file).map(Vec::as_slice);
            drawn
                .unwrap_or_default()
                .iter()
                .filter(|(_, stands)| !in_function(&stands.within()))
                .map(|(name, stands)| Definition {
                    defined: Defined::Assignment,
                    name: (*name).to_owned(),
                    place: defined_on(file),
                    within: held.stands(*stands),
                })
                .collect()
        };
        let lists = |file: usize| {
            let listed = self.listed.get(file).cloned().flatten();
            let set = |names| Names {
                place: PLACE,
                guards: Vec::new(),
                change: Change::Sets,
                names,
                extent: Extent::Whole,
            };
            listed.map(set).into_iter().collect()
        };
        self.imports
            .iter()
            .enumerate()
            .map(|(file, imports)| {
                let mut held = Held::default();
                let imports = imports
                    .iter()
                    .map(|import| import.as_facts(&mut held))
                    .collect();
                let definitions = definitions(file, &mut held);
                let catching = catching(file, &held.enclosures);
                let Held { enclosures, main } = held;
                Facts {
                    header: Header {
                        extractor: Extractor::new(1),
                        content: ContentId::of(b""),
                        parse: ParseStatus::Valid,
                        caps: Vec::new(),
                    },
                    enclosures,
                    definitions,
                    imports,
                    lazy_modules: lists(file),
                    all: Vec::new(),
                    strings: Vec::new(),
                    chains: Vec::new(),
                    fixtures: Vec::new(),
                    requests: Vec::new(),
                    pytest_plugins: Vec::new(),
                    pragmas: Vec::new(),
                    folded: Vec::new(),
                    catching,
                    installs: Self::installs(file),
                    main_guards: main.into_iter().collect(),
                    calls: Vec::new(),
                    pragmas_within: Vec::new(),
                    named_guards: Vec::new(),
                }
            })
            .collect()
    }

    /// Returns which failures the `try` clause of the file at the place
    /// `file` among the paths catches: none for a file at a place that is
    /// a multiple of three, every one, as a handler of `ImportError`
    /// catches, for the next, and those that raise `ModuleNotFoundError`
    /// alone for the one after.
    pub(crate) const fn catches(file: usize) -> Caught {
        match file % 3 {
            0 => Caught::Nothing,
            1 => Caught::ImportError,
            _ => Caught::ModuleNotFoundError,
        }
    }

    /// Returns whether the file at the place `file` among the paths
    /// installs names (2.62): one at a place that is 3 past a multiple of
    /// four, so that no draw moves.
    pub(crate) const fn installs(file: usize) -> bool {
        file % 4 == 3
    }

    /// Returns the kind drawn for the file at `path`: a test file under a
    /// folder `b`, and a source file otherwise.
    pub(crate) fn kind(path: &str) -> Kind {
        if path.contains("b/") {
            Kind::Test
        } else {
            Kind::Source
        }
    }

    /// Returns the codebase with no import, as the model takes it: its
    /// files, what is found of its roots, and each name that a file binds
    /// at its top level by a definition, `__path__` among them, by which
    /// an `__init__.py` extends its path.
    fn defined(&self) -> model::Codebase {
        let binds = self.paths.iter().zip(&self.definitions).enumerate();
        let binds = binds.flat_map(|(file, (path, definitions))| {
            let bound = definitions
                .iter()
                .filter(|(_, stands)| stands.binds_in_the_module());
            let line = defined_on(file).line;
            bound.map(move |(name, _)| model::Bound::on_line(path, name, line))
        });
        model::Codebase {
            files: self.paths.clone(),
            found: self.found(),
            imports: Vec::new(),
            binds: binds.collect(),
            installs: self
                .paths
                .iter()
                .enumerate()
                .filter(|(file, _)| Self::installs(*file))
                .map(|(_, path)| path.clone())
                .collect(),
        }
    }

    /// Returns the codebase as the model takes it: each name that a file
    /// binds at its top level by a definition, and each import with its
    /// hop word and with the name that it binds there.
    pub(crate) fn modelled(&self) -> model::Codebase {
        let mut codebase = self.defined();
        codebase.imports = self
            .paths
            .iter()
            .zip(&self.imports)
            .enumerate()
            .flat_map(|(file, (path, imports))| {
                imports
                    .iter()
                    .map(move |import| (path.clone(), import.as_modelled(file)))
            })
            .collect();
        codebase
    }
}

/// Returns the `try` clauses among `enclosures`, those of the file at the
/// place `file`, each catching as [`Written::catches`] says.
fn catching(file: usize, enclosures: &[Enclosure]) -> Vec<Catching> {
    let attempt = Within::Guard(Guard::Try(Clause::Try { finally: false }));
    let catches = match Written::catches(file) {
        Caught::Nothing => return Vec::new(),
        Caught::ModuleNotFoundError => Catches::ModuleNotFoundError,
        Caught::ImportError => Catches::ImportError,
    };
    enclosures
        .iter()
        .zip(0..)
        .filter(|(enclosure, _)| enclosure.within == attempt)
        .map(|(_, clause)| Catching { clause, catches })
        .collect()
}
