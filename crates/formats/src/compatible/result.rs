// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `check` in the compatible reading, and its value as a line carries it (5.1 of `docs/spec/compat.md`).

use serde_json::{Map, Value, json};

use crate::Revision;

/// The version of the result's format, the number in its schema's name.
pub const COMPATIBLE_VERSION: u32 = 0;

/// What `check` answers of one file of import-linter's contracts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compatible {
    /// The program that wrote it: its name and its version, one space apart.
    pub producer: String,
    /// Which state of the files was read.
    pub revision: Revision,
    /// The file that the contracts were read from, by its path from the top.
    pub file: String,
    /// How many files the graph holds, and its external packages.
    pub files: usize,
    /// How many pairs of them an import statement joins.
    pub dependencies: usize,
    /// Each contract, in the order of the file.
    pub judged: Vec<Judged>,
    /// Each id that more than one contract is given, in the order of ids.
    pub twice: Vec<String>,
    /// The files under the root packages that import-linter does not see.
    pub unseen: Unseen,
}

/// The files under the root packages that import-linter does not see for
/// want of an `__init__.py`, so that no contract checks what they import.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unseen {
    /// How many there are.
    pub files: usize,
    /// The folders that lack one, in the order of their paths: with one in
    /// each, import-linter sees every file counted.
    pub folders: Vec<String>,
}

/// One contract as it was judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// Its id: the one the file gives it, else the slug of its name.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its type, as the file writes it.
    pub kind: String,
    /// Its verdict.
    pub verdict: Judgment,
    /// The pairs of modules that break it, in their order.
    pub pairs: Vec<Pair>,
    /// The imports nominated to break a cycle among a package's children.
    pub cycles: Vec<Cycle>,
    /// The children of an exhaustive contract's containers that no layer
    /// declares, in the order of their names.
    pub undeclared: Vec<String>,
    /// How many imports its ignored imports left out.
    pub ignored: usize,
    /// Its warnings, each a sentence.
    pub warnings: Vec<String>,
}

/// A contract's verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judgment {
    /// No pair breaks it.
    Kept,
    /// A pair breaks it, or a child that no layer declares.
    Broken,
    /// It was not judged, for the reason given.
    NotJudged(String),
}

/// A pair of modules that breaks a contract, with the chains that join them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    /// The importing module.
    pub importer: String,
    /// The imported module.
    pub imported: String,
    /// Its chains, each as modules in order and listed in the order of their
    /// modules, which share no import: the shortest route from the one to the
    /// other with no step in either, nor in another element of a `layers` or
    /// an `independence` contract, then the shortest once that route's
    /// imports are taken out, and so on; of a `protected` contract, and of a
    /// `forbidden` one with `allow_indirect_imports`, its direct imports
    /// alone.
    pub chains: Vec<Vec<String>>,
}

/// The imports nominated to break a cycle: one child of a package imports another against the order that the nomination gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cycle {
    /// The package.
    pub package: String,
    /// The importing child.
    pub importer: String,
    /// The imported child.
    pub imported: String,
    /// Each import between them, importing module then imported module.
    pub imports: Vec<(String, String)>,
}

impl Judgment {
    /// Returns the verdict's name: `kept`, `broken` or `not_judged`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::Broken => "broken",
            Self::NotJudged(_) => "not_judged",
        }
    }
}

impl Compatible {
    /// Returns whether every contract is kept and no id is given twice: import-linter's exit, 0 where it is, 1 where it is not (5.2 of `docs/spec/compat.md`).
    #[must_use]
    pub fn kept(&self) -> bool {
        self.twice.is_empty()
            && self
                .judged
                .iter()
                .all(|judged| judged.verdict == Judgment::Kept)
    }

    /// Returns the result as a JSON value, its fields in the order of the page.
    #[must_use]
    pub fn value(&self) -> Value {
        let count = |name: &str| {
            self.judged
                .iter()
                .filter(|judged| judged.verdict.name() == name)
                .count()
        };
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(COMPATIBLE_VERSION));
        fields.insert("producer".to_owned(), json!(self.producer));
        fields.insert("revision".to_owned(), self.revision.value());
        fields.insert("file".to_owned(), json!(self.file));
        fields.insert("files".to_owned(), json!(self.files));
        fields.insert("dependencies".to_owned(), json!(self.dependencies));
        fields.insert("kept".to_owned(), json!(count("kept")));
        fields.insert("broken".to_owned(), json!(count("broken")));
        fields.insert("not_judged".to_owned(), json!(count("not_judged")));
        let judged: Vec<Value> = self.judged.iter().map(Judged::value).collect();
        fields.insert("contracts".to_owned(), Value::Array(judged));
        fields.insert("twice".to_owned(), json!(self.twice));
        let Unseen { files, folders } = &self.unseen;
        let unseen = json!({ "files": files, "folders": folders });
        fields.insert("unseen".to_owned(), unseen);
        Value::Object(fields)
    }
}

impl Judged {
    /// Returns the contract as a JSON value.
    fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("id".to_owned(), json!(self.id));
        fields.insert("name".to_owned(), json!(self.name));
        fields.insert("type".to_owned(), json!(self.kind));
        fields.insert("verdict".to_owned(), json!(self.verdict.name()));
        if let Judgment::NotJudged(why) = &self.verdict {
            fields.insert("why".to_owned(), json!(why));
        }
        fields.insert("ignored".to_owned(), json!(self.ignored));
        fields.insert("warnings".to_owned(), json!(self.warnings));
        let pairs: Vec<Value> = self
            .pairs
            .iter()
            .map(|pair| {
                json!({
                    "importer": pair.importer,
                    "imported": pair.imported,
                    "chains": pair.chains,
                })
            })
            .collect();
        fields.insert("pairs".to_owned(), Value::Array(pairs));
        let cycles: Vec<Value> = self
            .cycles
            .iter()
            .map(|cycle| {
                let imports: Vec<Value> = cycle
                    .imports
                    .iter()
                    .map(|(importer, imported)| json!([importer, imported]))
                    .collect();
                json!({
                    "package": cycle.package,
                    "importer": cycle.importer,
                    "imported": cycle.imported,
                    "imports": imports,
                })
            })
            .collect();
        fields.insert("cycles".to_owned(), Value::Array(cycles));
        fields.insert("undeclared".to_owned(), json!(self.undeclared));
        Value::Object(fields)
    }
}
