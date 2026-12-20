// SPDX-License-Identifier: MIT OR Apache-2.0
//! The registry of reasons: every refusal that a command can give, in one closed list.
//!
//! A reason is added by an edit here and one in `refusal.rs`: a member of
//! [`Reason`], its place in [`Reason::ALL`] and an arm in each `match`
//! below and in `details.rs`, which the compiler then asks for; and its constructor on
//! [`Refusal`](crate::Refusal). `cargo xtask gen` then writes the registry
//! as data, and `docs/spec/output.md` gains its row.

use crate::Code;

/// A refusal that a command can give, spelt in the line as its name.
///
/// Each member has exactly one [`Code`], which sets the exit class, and
/// carries its message, its fix and the keys of its details. A fix never
/// repeats its message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    /// No command of the tree has this path.
    UnknownCommand,
    /// The command takes no option of this name.
    UnknownOption,
    /// No leaf of the tree has the path that was asked about.
    UnknownName,
    /// A setting's value is not one that the setting takes.
    InvalidSetting,
    /// A word of the command line is not text.
    InvalidWord,
    /// The path that was asked about names no folder.
    UnknownFolder,
    /// The folder that was asked about is in no repository.
    NoRepository,
    /// The folder that was asked about lies inside a repository and is not its top.
    InsideRepository,
    /// The folder that was asked about is a repository with no working tree, or lies inside one.
    BareRepository,
    /// The folder that was asked about, or what it holds, could not be read.
    UnreadableFolder,
    /// The entries that were listed of the folder that was asked about are no tree's.
    NotATree,
    /// The graph of the files that were read could not be built.
    UnbuiltGraph,
    /// An option of a leaf's own is given twice, or with no value.
    InvalidOptionUse,
    /// A part that the leaf asks for is not given.
    MissingOption,
    /// The value of `--when` is no point.
    InvalidPoint,
    /// A selector that a question is given does not read.
    InvalidSelector,
    /// A name in a set that a question is asked with names nothing of the graph.
    NamesNothing,
    /// The repository's history, which is whole, holds no revision of the name asked.
    NoSuchRevision,
    /// The repository's history is cut, as a shallow clone's is, and holds no revision of the name asked.
    ShallowHistory,
    /// The repository holds the revision asked, and not every object beneath it.
    MissingObjects,
    /// The revision asked records a path that the program refuses to read, because some checkout of git refuses it.
    InvalidPath,
    /// No base is named, and the history records no default branch for its remote.
    NoDefaultBase,
    /// The base asked and the head share no commit, and the history is whole.
    NoMergeBase,
    /// No file of import-linter's contracts is found where `check` looks.
    NoContractFile,
    /// The file of import-linter's contracts does not read as import-linter reads it.
    InvalidContractFile,
    /// The top of the repository holds two configurations: an `ordy.toml` and a `[tool.ordy]` table.
    TwoConfigurations,
    /// The file that may hold the configuration cannot be read for one.
    InvalidConfiguration,
    /// The configuration holds a key that the program does not know.
    UnknownKey,
    /// A file that the change added or changed is not read whole.
    UnreadChange,
    /// The files that a command writes cannot be written where it writes them.
    UnwritableOutput,
    /// The test asked about is one that the policy's suite leaves out, so the command never judges whether a change owes it.
    OutsideSuite,
    /// A configuration or a local file already declares something where the command writes declarations.
    AlreadyDeclared,
    /// A file stands where the command would make one.
    OutputExists,
    /// No configuration declares a rule or a unit for the command to read.
    NoConfiguration,
    /// The declarations hold no rule that a contract of import-linter says.
    NothingToFreeze,
}

/// The fix of `invalid_setting`: a value that the setting takes.
const A_VALUE_OF_THE_SETTING: &str =
    "Set the setting to one of the values that `expected` gives, or unset it.";

/// The fix of `shallow_history`: how to fetch the history that a check needs.
const FETCH_THE_HISTORY: &str = "Fetch the whole history: `git fetch --unshallow`, or in GitHub Actions `actions/checkout` with `fetch-depth: 0`. On a pull request's test merge, check against its first parent instead: `--base HEAD^1` needs only `fetch-depth: 2`. Or check the name.";

/// The fix of `unwritable_output`: what each `why` of it asks for, in words that name no option, since not every command that writes takes one.
const A_FILE_TO_WRITE: &str = "Mend what `why` names, and ask again: let the program write in the folder, or name another place where the command takes one; take away the rule by which git ignores the file; or delete the `.partial` file that a stopped run left. Where the file changed while the command ran, only ask again; where `why` says that another file was kept, first take what the command wrote out of it, or move the file away.";

/// The fix of `outside_suite`: a test of the suite, or a wider suite.
const A_TEST_OF_THE_SUITE: &str = "Ask about a test of the suite, as the next actions do, or widen the policy's `suite` so that it holds the test.";

/// The fix of `already_declared`: an empty set of declarations to write into.
const AN_EMPTY_CONFIGURATION: &str = "Take the declarations away, with the line that `line` names first, or write the rules by hand beside them: the command writes only into a configuration that declares nothing.";

/// The fix of `no_contract_file`: a file of contracts where a check looks.
const WRITE_THE_CONTRACTS: &str = "Write the contracts in `setup.cfg`, `.importlinter` or `pyproject.toml` at the repository's top, as import-linter reads them, or name their file with `--config`.";

/// The fix of `no_configuration`: rules declared to read.
const DECLARE_RULES: &str = "Declare rules in the configuration at the repository's top, as `ordy rules migrate` writes them of import-linter's contracts, or ask of a folder whose configuration declares them.";

/// The fix of `nothing_to_freeze`: a rule that a contract says.
const A_RULE_WITH_A_FLAT_FORM: &str = "Declare a rule that a contract of import-linter says, such as a forbid between paths or a unit with `layers`, and ask again: a rule that only reports, follows the imports up to `at-import`, grants, or whose members are units, has none.";

/// The fix of `output_exists`: no file where one is made.
const NO_FILE_THERE: &str =
    "Move or delete the file, and ask again: the command never writes over a file.";

impl Reason {
    /// Every member of the registry, in the order of the sum.
    pub const ALL: [Self; 35] = [
        Self::UnknownCommand,
        Self::UnknownOption,
        Self::UnknownName,
        Self::InvalidSetting,
        Self::InvalidWord,
        Self::UnknownFolder,
        Self::NoRepository,
        Self::InsideRepository,
        Self::BareRepository,
        Self::UnreadableFolder,
        Self::NotATree,
        Self::UnbuiltGraph,
        Self::InvalidOptionUse,
        Self::MissingOption,
        Self::InvalidPoint,
        Self::InvalidSelector,
        Self::NamesNothing,
        Self::NoSuchRevision,
        Self::ShallowHistory,
        Self::MissingObjects,
        Self::InvalidPath,
        Self::NoDefaultBase,
        Self::NoMergeBase,
        Self::NoContractFile,
        Self::InvalidContractFile,
        Self::TwoConfigurations,
        Self::InvalidConfiguration,
        Self::UnknownKey,
        Self::UnreadChange,
        Self::UnwritableOutput,
        Self::OutsideSuite,
        Self::AlreadyDeclared,
        Self::OutputExists,
        Self::NoConfiguration,
        Self::NothingToFreeze,
    ];

    /// Returns the reason's name, which is how the line spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::UnknownCommand => "unknown_command",
            Self::UnknownOption => "unknown_option",
            Self::UnknownName => "unknown_name",
            Self::InvalidSetting => "invalid_setting",
            Self::InvalidWord => "invalid_word",
            Self::UnknownFolder => "unknown_folder",
            Self::NoRepository => "no_repository",
            Self::InsideRepository => "inside_repository",
            Self::BareRepository => "bare_repository",
            Self::UnreadableFolder => "unreadable_folder",
            Self::NotATree => "not_a_tree",
            Self::UnbuiltGraph => "unbuilt_graph",
            Self::InvalidOptionUse => "invalid_option_use",
            Self::MissingOption => "missing_option",
            Self::InvalidPoint => "invalid_point",
            Self::InvalidSelector => "invalid_selector",
            Self::NamesNothing => "names_nothing",
            Self::NoSuchRevision => "no_such_revision",
            Self::ShallowHistory => "shallow_history",
            Self::MissingObjects => "missing_objects",
            Self::InvalidPath => "invalid_path",
            Self::NoContractFile => "no_contract_file",
            Self::InvalidContractFile => "invalid_contract_file",
            Self::NoDefaultBase => "no_default_base",
            Self::NoMergeBase => "no_merge_base",
            Self::TwoConfigurations => "two_configurations",
            Self::InvalidConfiguration => "invalid_configuration",
            Self::UnknownKey => "unknown_key",
            Self::UnreadChange => "unread_change",
            Self::UnwritableOutput => "unwritable_output",
            Self::OutsideSuite => "outside_suite",
            Self::AlreadyDeclared => "already_declared",
            Self::OutputExists => "output_exists",
            Self::NoConfiguration => "no_configuration",
            Self::NothingToFreeze => "nothing_to_freeze",
        }
    }

    /// Returns the reason that the line spells `name`, or `None` when the registry holds no such name.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.name() == name)
    }

    /// Returns the code that a refusal for this reason carries.
    #[must_use]
    pub const fn code(self) -> Code {
        match self {
            Self::UnknownCommand
            | Self::UnknownOption
            | Self::InvalidSetting
            | Self::InvalidWord
            | Self::InvalidOptionUse
            | Self::MissingOption => Code::Usage,
            Self::UnknownName
            | Self::UnknownFolder
            | Self::NoRepository
            | Self::NoSuchRevision
            | Self::ShallowHistory
            | Self::NoDefaultBase
            | Self::NoMergeBase
            | Self::NoContractFile
            | Self::NoConfiguration
            | Self::NothingToFreeze => Code::NotFound,
            Self::InsideRepository
            | Self::BareRepository
            | Self::InvalidPoint
            | Self::InvalidSelector
            | Self::NamesNothing
            | Self::InvalidPath
            | Self::InvalidContractFile
            | Self::TwoConfigurations
            | Self::InvalidConfiguration
            | Self::UnknownKey
            | Self::UnreadChange
            | Self::OutsideSuite => Code::InvalidInput,
            Self::UnreadableFolder
            | Self::NotATree
            | Self::UnbuiltGraph
            | Self::MissingObjects
            | Self::UnwritableOutput => Code::Generic,
            Self::AlreadyDeclared | Self::OutputExists => Code::Refused,
        }
    }

    /// Returns what happened, as a refusal for this reason says it.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::UnknownCommand => "No command of the tree has this path.",
            Self::UnknownOption => "The command takes no option of this name.",
            Self::UnknownName => "No leaf of the tree has the path that was asked about.",
            Self::InvalidSetting => "A setting's value is not one that the setting takes.",
            Self::InvalidWord => "A word of the command line is not text.",
            Self::UnknownFolder => "The path that was asked about names no folder.",
            Self::NoRepository => "The folder that was asked about is in no repository.",
            Self::InsideRepository => {
                "The folder that was asked about lies inside a repository and is not its top."
            }
            Self::BareRepository => {
                "The folder that was asked about is a repository with no working tree, or lies inside one."
            }
            Self::UnreadableFolder => {
                "The folder that was asked about, or what it holds, could not be read."
            }
            Self::NotATree => {
                "The entries that were listed of the folder that was asked about are no tree's."
            }
            Self::UnbuiltGraph => {
                "The graph of the files that were read could not be built, or, of `init`, a check would not keep what was drafted of it."
            }
            Self::InvalidOptionUse => "An option is given twice, or with no value.",
            Self::MissingOption => "A part that the command asks for is not given.",
            Self::InvalidPoint => "The value of `--when` is no point.",
            Self::InvalidSelector => "A selector that the command was given does not read.",
            Self::NamesNothing => {
                "A name in a set that the question is asked with names nothing of the graph."
            }
            Self::NoContractFile => {
                "No file of import-linter's contracts was found where the command looked."
            }
            Self::InvalidContractFile => {
                "The file of import-linter's contracts does not read as import-linter reads it."
            }
            Self::TwoConfigurations => {
                "The top of the repository holds two configurations: an `ordy.toml` and a `[tool.ordy]` table in `pyproject.toml`."
            }
            Self::InvalidConfiguration => {
                "The file at `file`, `ordy.toml` or the project's file `pyproject.toml` that may hold a `[tool.ordy]` table, cannot be read as a configuration."
            }
            Self::UnknownKey => "The configuration holds a key that this version does not know.",
            Self::UnreadChange => {
                "A file that the change added or changed was not read whole, so the graph may lack its imports."
            }
            Self::UnwritableOutput => {
                "A file that the command writes cannot be written there: of `--out`, an earlier list of tests is taken away, or emptied where it cannot be, and stays only where the system lets it be neither; of `rules migrate` and `init`, no file is left written in part."
            }
            Self::OutsideSuite => {
                "The test asked about is one that the policy's `suite` leaves out, so the command never judges whether a change owes it."
            }
            Self::AlreadyDeclared => {
                "A configuration or a local file already declares something, and the command writes only where nothing is declared."
            }
            Self::OutputExists => "A file stands where the command would make one.",
            Self::NoConfiguration => {
                "No configuration declares a rule or a unit for the command to read."
            }
            Self::NothingToFreeze => {
                "The declarations hold no rule that a contract of import-linter says, so that the file would hold no contract."
            }
            Self::NoDefaultBase => {
                "No base was named, and the history records no default branch for its remote."
            }
            Self::NoMergeBase => "The base and the head share no commit, and the history is whole.",
            Self::NoSuchRevision => "The repository's history holds no revision of this name.",
            Self::ShallowHistory => {
                "The repository's history is cut, as a shallow clone's is, and holds no revision of this name."
            }
            Self::MissingObjects => {
                "The repository holds the revision, and not every object beneath it."
            }
            Self::InvalidPath => {
                "The revision records a path that the program refuses to read, because some checkout of git refuses it."
            }
        }
    }

    /// Returns what to do, as an instruction: the fix of a refusal for this reason.
    #[must_use]
    pub const fn fix(self) -> &'static str {
        match self {
            Self::UnknownCommand => {
                "Call a command of the tree: the next actions describe the nearest leaf and list every leaf."
            }
            Self::UnknownOption => {
                "Give only options that the command takes: its description lists its own, and the list of every leaf gives those that every command takes."
            }
            Self::UnknownName => {
                "Ask about a path of the tree: the next actions describe the nearest leaf and list every leaf."
            }
            Self::InvalidSetting => A_VALUE_OF_THE_SETTING,
            Self::InvalidWord => {
                "Give each word of the command line as text, in UTF-8: the word at `place` is not."
            }
            Self::UnknownFolder => {
                "Give the path of a folder that is there, or give none to ask about the current folder."
            }
            Self::NoRepository => {
                "Give the top folder of a repository's working tree, or make the folder one."
            }
            Self::InsideRepository => {
                "Ask about the repository's top, the folder that `top` gives, whose files hold this folder's."
            }
            Self::BareRepository => "Give the top folder of a working tree of the repository.",
            Self::UnreadableFolder => {
                "Make the folder and what it holds readable, as `why` says, and ask again."
            }
            Self::NotATree => {
                "Mend what lists `path` twice or beneath a file, a link or a nested tree, as `why` says, and ask again."
            }
            Self::UnbuiltGraph => {
                "Report it to the program's maintainers with this line: the program failed, and the files are not at fault."
            }
            Self::InvalidOptionUse => {
                "Give the option once, with its value after it or after `=`, as the command's description says."
            }
            Self::MissingOption => {
                "Give the part that `option` names, as the command's template writes it."
            }
            Self::InvalidPoint => {
                "Give `at-import`, `loaded` or `mentioned`, or leave the point out."
            }
            Self::InvalidSelector => {
                "Write the selector as the specification's written form says, mending it at the byte `at`; on a command line, quote it where it holds a space or a `*`."
            }
            Self::NamesNothing => {
                "Name a file or a package of the codebase, such as one of the names nearest to it that this refusal offers, where it offers any."
            }
            Self::NoSuchRevision => {
                "Name a revision that the history holds, as git names it: a branch, a tag, an id or one of their ancestors; on a repository with no commit, commit first."
            }
            Self::ShallowHistory => FETCH_THE_HISTORY,
            Self::MissingObjects => {
                "Fetch every object of the repository, with `git fetch --refetch --no-filter` in a clone made with a filter, and ask again."
            }
            Self::InvalidPath => "Name another revision, one whose every path git can check out.",
            Self::NoContractFile => WRITE_THE_CONTRACTS,
            Self::InvalidContractFile | Self::InvalidConfiguration => {
                "Mend the file as `why` says, and check again."
            }
            Self::NoDefaultBase => {
                "Name the base, as `--base origin/<default branch>` does, or one that a next action offers; in CI, fetch it first: `actions/checkout` with `fetch-depth: 0`, or `--base HEAD^1` on a pull request's test merge with `fetch-depth: 2`."
            }
            Self::NoMergeBase => "Name a base that shares history with the head.",
            Self::TwoConfigurations => {
                "Keep one of the two: remove `ordy.toml`, or the `[tool.ordy]` table of `pyproject.toml`."
            }
            Self::UnknownKey => {
                "Remove the key, or spell it as `nearest` does: the keys that section 3 of `docs/spec/documents.md` lists, and in `impact` those that section 7 of `docs/spec/impact.md` lists."
            }
            Self::UnreadChange => {
                "Mend each such file so that it is read whole, as UTF-8 text that Python's grammar reads within the caps, and check again: `files` names the first of them and `count` counts them all; `ordy profile` names, under `unread`, the first 100 at most of the files of the working tree that are not read whole."
            }
            Self::UnwritableOutput => A_FILE_TO_WRITE,
            Self::OutsideSuite => A_TEST_OF_THE_SUITE,
            Self::AlreadyDeclared => AN_EMPTY_CONFIGURATION,
            Self::OutputExists => NO_FILE_THERE,
            Self::NoConfiguration => DECLARE_RULES,
            Self::NothingToFreeze => A_RULE_WITH_A_FLAT_FORM,
        }
    }

    /// Returns the keys that the details of a refusal for this reason carry, each with its meaning, in order.
    #[must_use]
    pub const fn details(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::UnknownCommand => &[(
                "command",
                "The words that were read as a path, as they were given.",
            )],
            Self::UnknownOption => &[("option", "The option, as it was given.")],
            Self::UnknownName => &[("name", "The path that was asked about, as it was given.")],
            Self::InvalidSetting => &[
                ("setting", "The setting, as it is named."),
                (
                    "value",
                    "The value, as it was set; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
                ),
                ("expected", "The values that the setting takes."),
            ],
            Self::InvalidWord => &[(
                "place",
                "The word's place on the command line, counted from 1 after the program's name.",
            )],
            Self::UnknownFolder | Self::NoRepository | Self::BareRepository => {
                &[("folder", "The path that was asked about, as it was given.")]
            }
            Self::InsideRepository => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "top",
                    "The top folder of the repository that the folder lies inside; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
                ),
            ],
            Self::UnreadableFolder => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "why",
                    "Why it could not be read, in the words of what refused.",
                ),
            ],
            Self::NotATree => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "path",
                    "The first path, in the order of paths, that is listed twice or beneath a path at which an entry stands; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
                ),
                ("why", "Which of the two it is: `twice`, or `beneath`."),
            ],
            Self::UnbuiltGraph => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "why",
                    "What made no graph, or what of a draft a check would not keep, as the program says it.",
                ),
            ],
            Self::InvalidOptionUse
            | Self::MissingOption
            | Self::InvalidPoint
            | Self::InvalidSelector
            | Self::NamesNothing
            | Self::NoSuchRevision
            | Self::ShallowHistory
            | Self::MissingObjects
            | Self::InvalidPath
            | Self::NoDefaultBase
            | Self::NoMergeBase
            | Self::NoContractFile
            | Self::InvalidContractFile
            | Self::TwoConfigurations
            | Self::InvalidConfiguration
            | Self::UnknownKey
            | Self::UnreadChange
            | Self::UnwritableOutput
            | Self::OutsideSuite
            | Self::AlreadyDeclared
            | Self::OutputExists
            | Self::NoConfiguration
            | Self::NothingToFreeze => self.asked_details(),
        }
    }
}
