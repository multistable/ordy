// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `rules migrate`, and its value as a line carries it.

use serde_json::{Map, Value, json};

use crate::Shown;
use crate::record::shown_value;

/// The version of the format of `rules migrate`'s result.
pub const MIGRATION_VERSION: u32 = 0;

/// What `rules migrate` returns: what it read, what it wrote, and what it left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migration {
    /// What wrote it: the program's name and its version.
    pub producer: String,
    /// The contract file read, by its path from the top.
    pub file: String,
    /// The universe that the rules judge within, as they spell it.
    pub universe: String,
    /// The point that the rules judge up to.
    pub when: String,
    /// Each file written, in the order of the writing.
    pub written: Shown<WrittenFile>,
    /// What each contract became: those not migrated first, then the others, each part in the order of the contract file.
    pub contracts: Shown<MigratedContract>,
    /// How the ignored imports were written.
    pub ignores: IgnoredImports,
    /// How many entries were left for each cause, of the causes that one was, in the order of [`NotWrittenCause::ALL`].
    pub causes: Vec<(NotWrittenCause, usize)>,
    /// What was not written as it stood, in the order in which the migration met it.
    pub left: Shown<NotWritten>,
}

/// A file that a migration wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenFile {
    /// Its path from the top.
    pub file: String,
    /// Whether it follows what the configuration at the top held, rather than being made.
    pub appended: bool,
    /// How many tables of units it declares.
    pub units: usize,
    /// How many rules it declares.
    pub rules: usize,
    /// How many exceptions it declares.
    pub exceptions: usize,
    /// How many accepts it declares.
    pub accepts: usize,
}

/// What a contract became.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigratedContract {
    /// The contract's id.
    pub id: String,
    /// The contract's type, as its file writes it.
    pub kind: String,
    /// What it became.
    pub became: Became,
    /// The ids of the rules written of it, in the order of their writing.
    pub rules: Vec<String>,
    /// Each file that declares one of those rules, the top's first; none of a contract that became no rule.
    pub files: Vec<String>,
}

/// What a contract became: rules that keep its verdict, or nothing, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Became {
    /// Rules that keep its verdict.
    Migrated,
    /// Nothing: why its verdict is not kept by rules.
    NotMigrated(String),
}

/// How the ignored imports of a contract file were written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IgnoredImports {
    /// How many ignored imports the file states.
    pub total: usize,
    /// How many exceptions were written of them.
    pub exceptions: usize,
    /// How many accepts were written of them.
    pub accepts: usize,
    /// How many wrote nothing.
    pub dropped: usize,
    /// How many of the exceptions and accepts stand at the top rather than beside their rule.
    pub in_root: usize,
}

/// What a migration did not write as it stood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotWritten {
    /// Why.
    pub cause: NotWrittenCause,
    /// The contract's id.
    pub contract: String,
    /// What was left, as the contract file writes it: a contract's type, an ignored import, a module or a pattern; or the path that a rule leaves out.
    pub what: String,
    /// The module that it is left of, where the contract file writes a pattern and one module of it is meant.
    pub module: Option<String>,
    /// The line of the contract file that says it, where one does.
    pub line: Option<usize>,
}

/// Why a migration did not write something as it stood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotWrittenCause {
    /// The contract is not migrated.
    NotMigrated,
    /// The ignored import hides no breach, or one that another hides.
    MasksNoBreach,
    /// The ignored import matches no import.
    MatchesNoImport,
    /// A rule whose pattern no glob names alike was written module by module.
    Expanded,
    /// A pattern names modules alone, or packages alone, so the glob of the other kind is not written.
    OneKind,
    /// An optional layer stands on no module.
    OptionalAbsent,
    /// A forbidden module is one by which an import loads no file of the tree.
    ForbidsNothing,
    /// A forbidden module that an import loads and import-linter does not see, which the rule names by its path, so that it is stricter.
    UnseenModule,
    /// A pattern names no module, so no rule can be written of it.
    MatchesNoModule,
    /// A generation of siblings holds no module.
    EmptyGeneration,
    /// A container of layers holds test files, which its layers' rules do not judge.
    TestsNotJudged,
    /// A path that import-linter does not read, and that a rule leaves out by its name.
    LeftOut,
}

impl NotWrittenCause {
    /// Every cause, in the order of the sum.
    pub const ALL: [Self; 12] = [
        Self::NotMigrated,
        Self::MasksNoBreach,
        Self::MatchesNoImport,
        Self::Expanded,
        Self::OneKind,
        Self::OptionalAbsent,
        Self::ForbidsNothing,
        Self::UnseenModule,
        Self::MatchesNoModule,
        Self::EmptyGeneration,
        Self::TestsNotJudged,
        Self::LeftOut,
    ];

    /// Returns the cause's name, as the line spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NotMigrated => "not_migrated",
            Self::MasksNoBreach => "masks_no_breach",
            Self::MatchesNoImport => "matches_no_import",
            Self::Expanded => "expanded",
            Self::OneKind => "one_kind",
            Self::OptionalAbsent => "optional_absent",
            Self::ForbidsNothing => "forbids_nothing",
            Self::UnseenModule => "unseen_module",
            Self::MatchesNoModule => "matches_no_module",
            Self::EmptyGeneration => "empty_generation",
            Self::TestsNotJudged => "tests_not_judged",
            Self::LeftOut => "left_out",
        }
    }
}

impl Became {
    /// Returns the name that the line gives it.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Migrated => "migrated",
            Self::NotMigrated(_) => "not_migrated",
        }
    }
}

impl Migration {
    /// Returns the result as a line carries it.
    #[must_use]
    pub fn value(&self) -> Value {
        let causes = self.causes.iter();
        let causes = causes.map(|(cause, count)| (cause.name().to_owned(), json!(count)));
        json!({
            "format_version": MIGRATION_VERSION,
            "producer": self.producer,
            "file": self.file,
            "universe": self.universe,
            "when": self.when,
            "written": shown_value(&self.written, "files", WrittenFile::value),
            "contracts": shown_value(&self.contracts, "contracts", MigratedContract::value),
            "ignores": {
                "total": self.ignores.total,
                "exceptions": self.ignores.exceptions,
                "accepts": self.ignores.accepts,
                "dropped": self.ignores.dropped,
                "in_root": self.ignores.in_root,
            },
            "causes": causes.collect::<Map<String, Value>>(),
            "left": shown_value(&self.left, "left", NotWritten::value),
        })
    }
}

impl WrittenFile {
    /// Returns the file as a line carries it.
    fn value(&self) -> Value {
        json!({
            "file": self.file,
            "how": if self.appended { "appended" } else { "created" },
            "units": self.units,
            "rules": self.rules,
            "exceptions": self.exceptions,
            "accepts": self.accepts,
        })
    }
}

impl MigratedContract {
    /// Returns the contract as a line carries it.
    fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("id".to_owned(), json!(self.id));
        fields.insert("type".to_owned(), json!(self.kind));
        fields.insert("state".to_owned(), json!(self.became.name()));
        if let Became::NotMigrated(why) = &self.became {
            fields.insert("why".to_owned(), json!(why));
        }
        fields.insert("rules".to_owned(), json!(self.rules));
        fields.insert("files".to_owned(), json!(self.files));
        Value::Object(fields)
    }
}

impl NotWritten {
    /// Returns what was left as a line carries it.
    fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("cause".to_owned(), json!(self.cause.name()));
        fields.insert("contract".to_owned(), json!(self.contract));
        fields.insert("what".to_owned(), json!(self.what));
        if let Some(module) = &self.module {
            fields.insert("module".to_owned(), json!(module));
        }
        if let Some(line) = self.line {
            fields.insert("line".to_owned(), json!(line));
        }
        Value::Object(fields)
    }
}
