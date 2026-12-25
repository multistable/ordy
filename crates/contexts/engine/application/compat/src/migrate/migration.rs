// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration gives: the documents to write, what each contract became and what was left, by its cause; and the two ways in, on a tree's graph and on a graph of grimp's modules.

use declarations::Table as Document;
use graph::{Graph, Head, Role};

use crate::given::Given;
use crate::modules::Modules;
use crate::table::{Reader, Table, built};

/// What a contract file migrates to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migration {
    /// The documents to write: the configuration at the top first, then
    /// each local file, in the order of their paths.
    pub files: Vec<Written>,
    /// Each contract, in the order of the file.
    pub contracts: Vec<Migrated>,
    /// What was not written, or written narrower, in the order of the
    /// contracts.
    pub left: Vec<Left>,
    /// How the ignored imports were written.
    pub ignores: Ignores,
    /// The universe that each rule that names one names: the folders of the
    /// root packages, less the paths of it that are listed as left out.
    pub universe: String,
    /// The point up to which each rule follows: `mentioned`, or `loaded`
    /// where the file leaves out the imports for types only.
    pub when: String,
}

/// One document to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// Its path from the top: `ordy.toml`, or a local file's.
    pub file: String,
    /// What it declares.
    pub document: Document,
}

/// What a contract became.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migrated {
    /// The contract's id, as the file gives it.
    pub id: String,
    /// Its type, as written.
    pub kind: String,
    /// Whether it was migrated.
    pub state: State,
    /// The ids of the native rules that it became, as a check names them.
    pub rules: Vec<String>,
    /// Each file that declares a rule of it, in the order of their paths,
    /// the top's first.
    pub files: Vec<String>,
    /// The paths of the units whose layers or exhaustive set it became, each
    /// as its table's match names it.
    pub units: Vec<String>,
}

/// Whether a contract was migrated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It was.
    Migrated,
    /// It was not, with the compatible reading's reason.
    NotMigrated(String),
}

/// Something that the migration did not write, or wrote narrower.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    /// Why.
    pub cause: Cause,
    /// The id of its contract.
    pub contract: String,
    /// What it is: the contract's id, or an ignored import, a module, a
    /// pattern or a layer, as the contract writes it; or a path that rules
    /// leave out.
    pub what: String,
    /// The module that it was left for, where the contract says it of
    /// several.
    pub module: Option<String>,
    /// Its line in the contract file, where the file is read with lines.
    pub line: Option<usize>,
}

/// Why something was left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    /// The compatible reading does not judge its contract, or no native rule
    /// says it.
    NotMigrated,
    /// An ignored import that matches an import and that the migration
    /// drops: one that masks no breach of its contract's rules nor a step of
    /// one; or, of debt, one that hides no breach alone and without which
    /// the debts still kept hide as many, taken one at a time, so that every
    /// ignore listed so can be deleted at once and compat's verdict stays.
    MasksNoBreach,
    /// An ignored import that matches no import, which its contract asks
    /// to be warned of, or not told.
    MatchesNoImport,
    /// A pattern, or an ignored import that one names, written as what it
    /// names on the head, since no glob of the native reading names alike,
    /// or since each module has a rule of its own: what is written does not
    /// grow as the contract does.
    Expanded,
    /// A pattern, or an ignored import that one names, whose last part names
    /// modules alone on the head, or packages alone: the glob of the other
    /// kind names nothing there, so that it cannot be written ahead.
    OneKind,
    /// A pattern, or a module, that names no module of the head: it cannot
    /// be written ahead, so that a module that it names later is not judged
    /// by it.
    MatchesNoModule,
    /// An ancestor below which a generation that its contract judges holds
    /// no module yet, so that no rule judges that generation.
    EmptyGeneration,
    /// An optional layer, or an item of `exhaustive_ignores`, that the head
    /// does not hold.
    OptionalAbsent,
    /// A forbidden module inside the root packages by which an import loads
    /// no file of the head, or one that no selector spells: it cannot be
    /// written ahead.
    ForbidsNothing,
    /// A forbidden module that an import loads and import-linter does not
    /// see, as in a folder with no `__init__.py`, which the rule names by its
    /// path, so that it is stricter than the contract, which forbids nothing
    /// by it.
    UnseenModule,
    /// A container whose unit holds a test file, which its layers' rules do
    /// not judge and import-linter does.
    TestsNotJudged,
    /// A path that import-linter does not read and that the rules of the
    /// contract leave out, since judging it finds a breach that the contract
    /// does not.
    LeftOut,
}

/// How the ignored imports were written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ignores {
    /// How many the contracts that were migrated give.
    pub total: usize,
    /// How many exceptions they became.
    pub exceptions: usize,
    /// How many accepts they became.
    pub accepts: usize,
    /// How many were dropped, each listed.
    pub dropped: usize,
    /// How many exceptions and accepts stand at the top.
    pub in_root: usize,
}

impl Cause {
    /// Returns its word, as a result names it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::NotMigrated => "not_migrated",
            Self::MasksNoBreach => "masks_no_breach",
            Self::MatchesNoImport => "matches_no_import",
            Self::Expanded => "expanded",
            Self::OneKind => "one_kind",
            Self::MatchesNoModule => "matches_no_module",
            Self::EmptyGeneration => "empty_generation",
            Self::OptionalAbsent => "optional_absent",
            Self::ForbidsNothing => "forbids_nothing",
            Self::UnseenModule => "unseen_module",
            Self::TestsNotJudged => "tests_not_judged",
            Self::LeftOut => "left_out",
        }
    }
}

/// Returns the contracts of `given` migrated on `graph`, the head, whose
/// roots are the folders `folders`, in the order that stands for Python's
/// path: read as the compatible reading reads them, on grimp 3.20's
/// modules of the graph's files, and written over the graph's own paths.
///
/// # Errors
///
/// Why nothing is migrated, as the compatible reading stops: the file
/// does not read, it holds no section of import-linter's, or a root
/// package is not found.
pub fn migrate<R: Role>(
    graph: &Graph<'_, R>,
    folders: &[String],
    given: &Given,
) -> Result<Migration, String> {
    let read = super::read::read(given)?;
    let table = Table::of(graph, folders, &read.roots).map_err(|unbuilt| unbuilt.to_string())?;
    let reader = Reader {
        table: &table,
        folders,
        roots: &read.roots,
        external: read.options.says("include_external_packages"),
    };
    let snapshot = built(graph, &reader)?;
    let compat = Graph::<Head>::of(&snapshot);
    let modules = Modules::of(&compat, &read.roots, read.options.point());
    let places = super::places::Places::of_tree(graph, &reader, read.options.point());
    super::drafts::migrated(graph, &modules, &places, &read)
}

/// Returns the contracts of `given` migrated on `graph`, whose files are
/// grimp's modules already, as a graph recorded from grimp holds them.
///
/// # Errors
///
/// As [`migrate`].
pub fn migrate_modules<R: Role>(graph: &Graph<'_, R>, given: &Given) -> Result<Migration, String> {
    let read = super::read::read(given)?;
    let modules = Modules::of(graph, &read.roots, read.options.point());
    let places = super::places::Places::of_modules(graph, &read.roots);
    super::drafts::migrated(graph, &modules, &places, &read)
}
