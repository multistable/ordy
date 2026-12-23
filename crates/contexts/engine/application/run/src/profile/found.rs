// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots that a graph was read under with the stated roots dropped, the projects passed over and each project with its own roots, and what its import statements name outside it, each in its own order.

use std::collections::BTreeMap;

use graph::standard_library;

/// How a root was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// It was given.
    Given,
    /// A project's file states it: the path of that file.
    Stated(String),
    /// It was inferred from a project's files.
    Inferred,
}

/// A root that a graph was read under, with how it was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    /// The root: the path of a folder from the top, or `.` for the top.
    pub folder: String,
    /// How it was found.
    pub source: Source,
}

/// Why a project, or a `pyproject.toml` that founds none, was passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its file is of a form that this version does not read, and this says which thing makes it one, in the words of what read it.
    Form(String),
    /// Its file is invalid, and this says why, in the words of what read it.
    Invalid(String),
    /// The `pyproject.toml` stands at a path through a link, where it founds no project: this is the path at which the tree lists the file whose bytes it holds.
    Link(String),
}

/// A `pyproject.toml` passed over, by its path, with why: a project's, or one at a path through a link, which founds no project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passed {
    /// The path of the `pyproject.toml`.
    pub file: String,
    /// Why it was passed over.
    pub why: Why,
}

/// A root that a project's file states, dropped: the codebase holds no file at the path judged for it, and the project keeps its other stated roots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dropped {
    /// The root: the path of a folder from the top.
    pub folder: String,
    /// The path of the `pyproject.toml` that states it.
    pub file: String,
    /// The path judged for the root, where it is not the root itself.
    pub judged: Option<String>,
}

/// A project with its own roots as the roots were found, each with the source by which this project found it, the roots that its file states and that are dropped, and why it was passed over; or a `pyproject.toml` at a path through a link, which founds no project and has no root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The path of the `pyproject.toml`; none for the top that holds none.
    pub file: Option<String>,
    /// The project's own roots, in its order: those that its file states and that are not dropped, or those inferred, its folder and then its `src` where a file stands under it; none for a file at a path through a link.
    pub used: Vec<Root>,
    /// The roots that its file states and that are dropped, in the order stated.
    pub dropped: Vec<Dropped>,
    /// Why it was passed over; none where it was not.
    pub why: Option<Why>,
}

impl Project {
    /// Returns the project's folder as the projects are ordered by it: none for the top, whether it holds a file or not, and else the path of its file less the file's name.
    fn folder(&self) -> Option<&str> {
        let file = self.file.as_deref()?;
        file.rsplit_once('/').map(|(folder, _)| folder)
    }

    /// Returns whether this is a `pyproject.toml` at a path through a link, which founds no project.
    const fn linked(&self) -> bool {
        matches!(self.why, Some(Why::Link(_)))
    }
}

/// Holds the roots that a graph was read under, in their order; the stated roots dropped, in the order of their files' paths and then in the order stated; the projects passed over, in the order of their files' paths, each once; and each project with its own roots, the top first and then in the order of the projects' folders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roots {
    used: Vec<Root>,
    dropped: Vec<Dropped>,
    passed: Vec<Passed>,
    by_project: Vec<Project>,
}

impl Roots {
    /// Returns the roots `used`, in the order given, and the projects `passed` over, each once and in the order of their files' paths, whatever order they are given in.
    #[must_use]
    pub fn new(used: Vec<Root>, passed: impl IntoIterator<Item = Passed>) -> Self {
        let passed: BTreeMap<String, Passed> = passed
            .into_iter()
            .map(|passed| (passed.file.clone(), passed))
            .collect();
        Self {
            used,
            dropped: Vec::new(),
            passed: passed.into_values().collect(),
            by_project: Vec::new(),
        }
    }

    /// Returns these roots with the stated roots `dropped`, in the order of their files' paths, and of one file in the order given.
    #[must_use]
    pub fn with_dropped(self, dropped: impl IntoIterator<Item = Dropped>) -> Self {
        let mut dropped: Vec<Dropped> = dropped.into_iter().collect();
        dropped.sort_by(|before, after| before.file.cmp(&after.file));
        Self { dropped, ..self }
    }

    /// Returns these roots with `projects`, each project with its own roots, the top first and then in the order of the projects' folders, whatever order they are given in: the order in which the roots are found, project by project. A `pyproject.toml` at a path through a link stands by its own folder, and after the top where that is its folder.
    #[must_use]
    pub fn with_by_project(self, projects: impl IntoIterator<Item = Project>) -> Self {
        let mut by_project: Vec<Project> = projects.into_iter().collect();
        by_project.sort_by(|before, after| {
            (before.folder(), before.linked()).cmp(&(after.folder(), after.linked()))
        });
        Self { by_project, ..self }
    }

    /// Returns each project with its own roots, the top first and then in the order of the projects' folders.
    #[must_use]
    pub fn by_project(&self) -> &[Project] {
        &self.by_project
    }

    /// Returns the stated roots dropped, in their order.
    #[must_use]
    pub fn dropped(&self) -> &[Dropped] {
        &self.dropped
    }

    /// Returns the roots, in their order.
    #[must_use]
    pub fn used(&self) -> &[Root] {
        &self.used
    }

    /// Returns the projects passed over, in the order of their files' paths.
    #[must_use]
    pub fn passed(&self) -> &[Passed] {
        &self.passed
    }
}

/// An external package, by its import root, with how many statements name it and whether it is of the standard library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// The package's import root.
    pub name: String,
    /// How many statements name it.
    pub statements: u64,
    /// Whether its import root is of the standard library, as `graph` judges the name.
    pub standard_library: bool,
}

/// Holds what the import statements of a graph name outside it, counted by statement: the statements that name external packages and each package with its own count and its mark, the most named first, how many of the packages are of the standard library and how many statements name one, and the missing imports, by statement and by name; and how many module names several files of the graph bear.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Imports {
    external: u64,
    packages: Vec<Package>,
    library_statements: u64,
    missing_statements: u64,
    missing_names: u64,
    several_names: u64,
}

impl Imports {
    /// Returns what the statements name outside the graph: `external` statements name an external package, each of `packages` by its import root with how many statements name it, kept the most named first and of as many in the order of their names, each marked where its import root is of the standard library, which changes no count and no order; `missing_statements` write missing imports, `missing_names` of them, one for each file, name and hop word.
    #[must_use]
    pub fn new(
        external: u64,
        packages: impl IntoIterator<Item = (String, u64)>,
        missing_statements: u64,
        missing_names: u64,
    ) -> Self {
        let mut packages: Vec<(String, u64)> = packages
            .into_iter()
            .collect::<BTreeMap<String, u64>>()
            .into_iter()
            .collect();
        packages.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
        let packages = packages
            .into_iter()
            .map(|(name, statements)| Package {
                standard_library: standard_library(&name),
                name,
                statements,
            })
            .collect();
        Self {
            external,
            packages,
            library_statements: 0,
            missing_statements,
            missing_names,
            several_names: 0,
        }
    }

    /// Returns these imports with `names` as how many module names more than one file of the graph bears, each name once.
    #[must_use]
    pub fn with_several(self, names: u64) -> Self {
        Self {
            several_names: names,
            ..self
        }
    }

    /// Returns how many module names more than one file of the graph bears.
    #[must_use]
    pub const fn several_names(&self) -> u64 {
        self.several_names
    }

    /// Returns these imports with `statements` as how many statements name an external package of the standard library, a statement that names several of them counted once.
    #[must_use]
    pub fn with_standard_library(self, statements: u64) -> Self {
        Self {
            library_statements: statements,
            ..self
        }
    }

    /// Returns how many of the external packages are of the standard library: of every package, by its import root.
    #[must_use]
    pub fn standard_library_packages(&self) -> u64 {
        let marked = self
            .packages
            .iter()
            .filter(|package| package.standard_library);
        u64::try_from(marked.count()).unwrap_or(u64::MAX)
    }

    /// Returns how many statements name an external package of the standard library.
    #[must_use]
    pub const fn standard_library_statements(&self) -> u64 {
        self.library_statements
    }

    /// Returns how many statements name an external package.
    #[must_use]
    pub const fn external(&self) -> u64 {
        self.external
    }

    /// Returns the external packages, each by its import root with how many statements name it and whether it is of the standard library, the most named first.
    #[must_use]
    pub fn packages(&self) -> &[Package] {
        &self.packages
    }

    /// Returns how many statements write a missing import.
    #[must_use]
    pub const fn missing_statements(&self) -> u64 {
        self.missing_statements
    }

    /// Returns how many missing imports the codebase as read keeps, one for each file, name and hop word.
    #[must_use]
    pub const fn missing_names(&self) -> u64 {
        self.missing_names
    }
}
