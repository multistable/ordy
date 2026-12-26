// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the compatible reading answers: each contract's verdict in import-linter's terms, the pairs of modules that break it and their chains, as the published language spells them (section 5 of `docs/spec/compat.md`).

use crate::nominate::Nominated;

/// A contract's verdict in import-linter's terms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// No pair breaks it: `KEPT`.
    Kept,
    /// Some pair does, or an undeclared child: `BROKEN`.
    Broken,
    /// It is not judged, with why: never kept.
    NotJudged(String),
}

/// A pair of modules that breaks a contract: the importing module and the
/// imported one, each as the contract names it, and its chains, each by its
/// modules, which share no import: the shortest route from the one to the
/// other with no step in either, nor in another element of a `layers` or an
/// `independence` contract, then the shortest once that route's imports are
/// taken out, and so on; of a contract that judges direct imports alone, its
/// imports (5.1 of `docs/spec/compat.md`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pair {
    /// The importing module.
    pub importer: String,
    /// The imported module.
    pub imported: String,
    /// The chains, each from a module of the importer to one of the
    /// imported, in order, listed in the order of their modules.
    pub chains: Vec<Vec<String>>,
}

/// One contract, checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its type, as written.
    pub kind: String,
    /// Its verdict.
    pub verdict: Verdict,
    /// The pairs that break it, in order; for an `acyclic_siblings`
    /// contract, none.
    pub pairs: Vec<Pair>,
    /// For an `acyclic_siblings` contract, the imports nominated to break
    /// its cycles, by package, importer and imported, in order.
    pub cycles: Vec<Nominated>,
    /// For an exhaustive `layers` contract, each child of its containers
    /// that no layer declares, in the order of their names; for any other,
    /// none.
    pub undeclared: Vec<String>,
    /// How many imports, module to module, its ignored imports leave out.
    pub ignored: usize,
    /// Its warnings, each a line.
    pub warnings: Vec<String>,
}

/// The files under the root packages that import-linter does not see for want
/// of an `__init__.py`, and the folders that lack one, as 5.4 of
/// `docs/spec/compat.md` counts them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unseen {
    /// How many files.
    pub files: usize,
    /// The folders, in the order of their paths.
    pub folders: Vec<String>,
}

/// What the compatible reading answers of a contract file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// How many files the graph holds within the root packages.
    pub files: usize,
    /// How many imports, module to module, join them.
    pub dependencies: usize,
    /// Each contract, in the order written.
    pub contracts: Vec<Checked>,
    /// Each id that two contracts or more are given, in order: a finding
    /// of the declarations.
    pub twice: Vec<String>,
    /// What import-linter does not see of the root packages; nothing where
    /// the graph's files are its modules already.
    pub unseen: Unseen,
}

impl Report {
    /// Returns the report with no contract judged, for the reason `why`: each
    /// keeps its id, its name and its type alone, whatever it was answered.
    #[must_use]
    pub fn unjudged(mut self, why: &str) -> Self {
        for contract in &mut self.contracts {
            *contract = Checked {
                id: std::mem::take(&mut contract.id),
                name: std::mem::take(&mut contract.name),
                kind: std::mem::take(&mut contract.kind),
                verdict: Verdict::NotJudged(why.to_owned()),
                pairs: Vec::new(),
                cycles: Vec::new(),
                undeclared: Vec::new(),
                ignored: 0,
                warnings: Vec::new(),
            };
        }
        self
    }
}
