// SPDX-License-Identifier: MIT OR Apache-2.0
//! Small codebases of two to four projects, drawn: the projects' names and the order in which the codebase lists them, how they are rooted, what each root holds of one first part and of one part under it, and one import statement for each file that asks.

use std::num::NonZeroU32;

use crate::graph::Loads;
use crate::laws::Random;

use super::super::super::{Bound, Codebase, Found, Import, Imported, Origin, Rooted};

/// How the projects of a drawn codebase are rooted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layout {
    /// Each project gives one root, its own folder.
    Plain,
    /// One project gives two roots, in an order of its own.
    TwoRoots,
    /// One project gives its own folder and a root of another project.
    Shared,
    /// One project stands inside another's folder.
    Inside,
}

/// What a root holds of a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holds {
    /// Nothing.
    Nothing,
    /// A folder with no `__init__.py`.
    Folder,
    /// A module.
    Module,
    /// A regular package.
    Regular,
    /// A package whose `__init__.py` extends its path.
    Extends,
}

/// What a root holds of the first part, by its weights.
const FIRST: [Holds; 12] = [
    Holds::Nothing,
    Holds::Folder,
    Holds::Folder,
    Holds::Module,
    Holds::Module,
    Holds::Regular,
    Holds::Regular,
    Holds::Regular,
    Holds::Extends,
    Holds::Extends,
    Holds::Extends,
    Holds::Extends,
];

/// What a package of the first part holds of the part under it, by its
/// weights.
const UNDER: [Holds; 12] = [
    Holds::Nothing,
    Holds::Nothing,
    Holds::Nothing,
    Holds::Nothing,
    Holds::Folder,
    Holds::Folder,
    Holds::Module,
    Holds::Module,
    Holds::Regular,
    Holds::Regular,
    Holds::Extends,
    Holds::Extends,
];

/// One drawn codebase.
#[derive(Clone, Debug)]
pub(super) struct Drawn {
    /// How its projects are rooted.
    pub(super) layout: Layout,
    /// Each project, by its folder, with the roots that it gives in its
    /// own order, in the order in which the codebase lists them.
    pub(super) projects: Vec<(String, Vec<String>)>,
    /// The files.
    pub(super) files: Vec<String>,
    /// Each file's one import statement, for the files that hold one.
    pub(super) imports: Vec<(String, Imported)>,
    /// Each name that a file binds at its top level.
    pub(super) binds: Vec<Bound>,
}

/// Returns `import <module>`.
fn module(module: &str) -> Imported {
    Imported::Module {
        module: module.to_owned(),
    }
}

/// Returns `from <module> import <name>`, a star for the name `*`.
fn name(module: &str, name: &str) -> Imported {
    let origin = Origin::Absolute {
        module: module.to_owned(),
    };
    if name == "*" {
        return Imported::Star { origin };
    }
    Imported::Name {
        origin,
        name: name.to_owned(),
    }
}

/// Returns `from <dots><module> import <name>`, of `level` dots.
fn relative(level: u32, module: &str, name: &str) -> Imported {
    Imported::Name {
        origin: Origin::Relative {
            level: NonZeroU32::new(level).unwrap(),
            module: (!module.is_empty()).then(|| module.to_owned()),
        },
        name: name.to_owned(),
    }
}

/// The first line of a drawn file, on which its statement starts: a name
/// bound on it is read as bound before the statement.
const LINE_ONE: NonZeroU32 = NonZeroU32::MIN;

/// The line below it: a name bound there is bound after the statement.
const LINE_TWO: NonZeroU32 = NonZeroU32::MIN.saturating_add(1);

/// Returns the name that `imported` binds at the top level of its file,
/// as Python binds it: the first part of `import a.b`, the name that a
/// `from` statement imports, and none for a star.
fn bound(imported: &Imported) -> Option<String> {
    match imported {
        Imported::Module { module } => module.split('.').next().map(str::to_owned),
        Imported::Name { name, .. } => Some(name.clone()),
        Imported::Star { .. } => None,
    }
}

/// Returns one statement of a file that stands at the top of a root, of
/// a codebase of `roots` roots; where `layout` has one project inside
/// another, one in three asks the inner project's package by its name
/// under the outer project's root.
fn at_the_top(random: &mut Random, roots: usize, layout: Layout) -> Imported {
    if layout == Layout::Inside && random.one_in(3) {
        return name("inner.p", "x");
    }
    let only = format!("only{}", random.below(roots));
    let under = format!("p.s.y{}", random.below(roots));
    match random.below(14) {
        0 => module("p"),
        1 => module("p.x"),
        2 => module("p.s"),
        3 => module("p.s.x"),
        4 => module(&format!("p.{only}")),
        5 => module("p.zz"),
        6 => name("p", "x"),
        7 => name("p", "s"),
        8 => name("p.s", "x"),
        9 => name("p", "zz"),
        10 => name("p", &only),
        11 => module("zz"),
        12 => name("p", "*"),
        _ => module(&under),
    }
}

/// Returns one statement of a file that stands inside the first part.
fn inside(random: &mut Random) -> Imported {
    match random.below(5) {
        0 => relative(1, "", "x"),
        1 => relative(1, "s", "x"),
        2 => relative(1, "", "s"),
        3 => relative(2, "", "p"),
        _ => relative(1, "", "zz"),
    }
}

impl Drawn {
    /// Puts into this codebase what the root `root`, the one at the
    /// place `at`, holds: the first part `p` as one of the five things,
    /// what stands in it, the part `s` under it as one of the five, and
    /// the files that ask.
    fn fill(&mut self, random: &mut Random, root: &str, at: usize, roots: usize) {
        let holds = *random.pick(&FIRST).unwrap();
        let layout = self.layout;
        let file = |drawn: &mut Self, path: String, asks: Option<Imported>| {
            drawn.imports.extend(asks.map(|asks| (path.clone(), asks)));
            drawn.files.push(path);
        };
        file(
            self,
            format!("{root}/u0.py"),
            Some(at_the_top(random, roots, layout)),
        );
        if random.one_in(2) {
            file(
                self,
                format!("{root}/u1.py"),
                Some(at_the_top(random, roots, layout)),
            );
        }
        let package = format!("{root}/p");
        match holds {
            Holds::Nothing => return,
            Holds::Module => return file(self, format!("{package}.py"), None),
            Holds::Folder => {}
            Holds::Regular | Holds::Extends => {
                let init = format!("{package}/__init__.py");
                let asks = match random.below(8) {
                    0 | 1 => Some(relative(1, "", "x")),
                    2 => Some(module("p")),
                    3..=5 => Some(name("p", "x")),
                    _ => None,
                };
                if holds == Holds::Extends {
                    self.binds.push(Bound::on_line(&init, "__path__", LINE_ONE));
                }
                if random.one_in(4) {
                    let line = if random.one_in(2) { LINE_ONE } else { LINE_TWO };
                    self.binds.push(Bound::on_line(&init, "x", line));
                }
                file(self, init, asks);
            }
        }
        file(self, format!("{package}/only{at}.py"), None);
        if !random.one_in(3) {
            file(self, format!("{package}/x.py"), None);
        }
        if random.one_in(3) {
            file(self, format!("{package}/r.py"), Some(inside(random)));
        }
        let under = *random.pick(&UNDER).unwrap();
        let below = format!("{package}/s");
        match under {
            Holds::Nothing => return,
            Holds::Module => return file(self, format!("{below}.py"), None),
            Holds::Folder => {}
            Holds::Regular | Holds::Extends => {
                let init = format!("{below}/__init__.py");
                if under == Holds::Extends {
                    self.binds.push(Bound::on_line(&init, "__path__", LINE_ONE));
                }
                file(self, init, None);
            }
        }
        file(self, format!("{below}/y{at}.py"), None);
        if !random.one_in(4) {
            file(self, format!("{below}/x.py"), None);
        }
        if random.one_in(4) {
            let asks = if random.one_in(2) {
                relative(2, "", "x")
            } else {
                relative(1, "", "x")
            };
            file(self, format!("{below}/t.py"), Some(asks));
        }
    }

    /// Returns each root that a project gives, once, in the order in
    /// which the projects are listed.
    pub(super) fn roots(&self) -> Vec<&String> {
        let mut roots: Vec<&String> = Vec::new();
        for root in self.projects.iter().flat_map(|(_, roots)| roots) {
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
        roots
    }

    /// Returns the own project of `file`, by its place: the deepest
    /// project that the file stands under.
    pub(super) fn own(&self, file: &str) -> Option<usize> {
        let holds = |(_, (folder, _)): &(usize, &(String, Vec<String>))| {
            file.starts_with(&format!("{folder}/"))
        };
        let projects = self.projects.iter().enumerate().filter(holds);
        let deepest = projects.max_by_key(|(_, (folder, _))| folder.len());
        deepest.map(|(at, _)| at)
    }

    /// Returns the codebase of whose roots `found` is found, each
    /// statement at import on the first line of its file.
    pub(super) fn codebase(&self, found: Found) -> Codebase {
        let import = |(file, imported): &(String, Imported)| {
            let import = Import {
                imported: imported.clone(),
                loads: Loads::AtImport,
                statement: None,
                line: NonZeroU32::MIN,
                binds: bound(imported),
                caught: crate::written::Caught::Nothing,
            };
            (file.clone(), import)
        };
        Codebase {
            files: self.files.clone(),
            found,
            imports: self.imports.iter().map(import).collect(),
            binds: self.binds.clone(),
            installs: Vec::new(),
        }
    }

    /// Returns the codebase with no root given: each project with the
    /// roots that it gives, in the order in which they are listed.
    pub(super) fn by_projects(&self) -> Codebase {
        let rooted = |(folder, roots): &(String, Vec<String>)| {
            let mut roots = roots.iter().cloned();
            let rooted = Rooted::Stated {
                root: roots.next().unwrap_or_default(),
                more: roots.collect(),
                dropped: Vec::new(),
            };
            (folder.clone(), rooted)
        };
        self.codebase(Found::Projects(self.projects.iter().map(rooted).collect()))
    }
}

/// Returns one drawn codebase: two to four projects under names drawn
/// from four and listed in a drawn order, rooted in one of the four
/// layouts, each root holding what [`Drawn::fill`] draws.
pub(super) fn drawn(random: &mut Random) -> Drawn {
    let mut names = ["pa", "pb", "pc", "pd"];
    random.shuffle(&mut names);
    let count = [2, 3, 3, 4][random.below(4)];
    let layout = match random.below(8) {
        0 => Layout::TwoRoots,
        1 => Layout::Shared,
        2 | 3 => Layout::Inside,
        _ => Layout::Plain,
    };
    let own = |name: &str| (name.to_owned(), vec![name.to_owned()]);
    let mut projects: Vec<(String, Vec<String>)> =
        names.iter().take(count).map(|name| own(name)).collect();
    let first = names[0];
    match layout {
        Layout::Plain => {}
        Layout::TwoRoots => {
            let mut roots = vec![format!("{first}/src"), format!("{first}/lib")];
            random.shuffle(&mut roots);
            projects[0].1 = roots;
        }
        Layout::Shared => {
            let at = random.below(2);
            projects[1].1.insert(at, first.to_owned());
        }
        Layout::Inside => projects[1] = own(&format!("{first}/inner")),
    }
    random.shuffle(&mut projects);
    let mut drawn = Drawn {
        layout,
        projects,
        files: Vec::new(),
        imports: Vec::new(),
        binds: Vec::new(),
    };
    let roots: Vec<String> = drawn.roots().into_iter().cloned().collect();
    for (at, root) in roots.iter().enumerate() {
        drawn.fill(random, root, at, roots.len());
    }
    drawn
}
