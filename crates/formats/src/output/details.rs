// SPDX-License-Identifier: MIT OR Apache-2.0
//! The keys of the details of each refusal, with their meanings: those of a reason that a leaf's own parts give, its options, its sets, its revision, its base, its file of contracts, its configuration and the change that it checks, apart.

use super::reason::Reason;

/// The key of the folder asked about, which most refusals carry.
const FOLDER: (&str, &str) = ("folder", "The path that was asked about, as it was given.");

/// The keys of the details of `invalid_selector`.
const OF_A_SELECTOR: &[(&str, &str)] = &[
    (
        "option",
        "Where the selector was given, as the command's template writes it.",
    ),
    (
        "at",
        "The byte of the selector at which it is refused, counted from 0.",
    ),
    ("why", "Why it does not read."),
];

/// The keys of the details of `holds_units` and `holds_missing`.
const OF_A_SET: &[(&str, &str)] = &[
    (
        "option",
        "Where the selector was given, as the command's template writes it: `<selector>`.",
    ),
    ("selector", "The selector's canonical form."),
];

/// The key of the option that named the revision that a refusal is of.
const OPTION: (&str, &str) = (
    "option",
    "The option that named the revision, `--at` for the revision asked at or `--base` for the base, as the command's template writes it.",
);

/// The keys of the details of `no_such_revision`, `shallow_history` and `no_merge_base`.
const OF_A_NAME: &[(&str, &str)] = &[
    FOLDER,
    (
        "revision",
        "The name of the revision, as it was given, or as the program named it where none was given.",
    ),
    OPTION,
];

/// The keys of the details of `missing_objects`.
const OF_AN_OBJECT: &[(&str, &str)] = &[
    FOLDER,
    ("revision", "The history's own id of the revision."),
    (
        "path",
        "The path whose object the repository does not hold, `.` for the revision's top; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
    ),
    OPTION,
];

/// The keys of the details of `invalid_path`.
const OF_A_PATH: &[(&str, &str)] = &[
    FOLDER,
    ("revision", "The history's own id of the revision."),
    (
        "path",
        "The path that the program refuses to read, from the revision's top; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
    ),
    (
        "why",
        "Why some checkout refuses it, as the program says it.",
    ),
    OPTION,
];

/// The keys of the details of `no_default_base`.
const OF_A_DEFAULT_BASE: &[(&str, &str)] = &[
    FOLDER,
    (
        "remote",
        "The remote whose default branch was looked for: the current branch's upstream remote, or `origin`.",
    ),
];

/// The keys of the details of `no_contract_file`.
const OF_NO_CONTRACT_FILE: &[(&str, &str)] = &[
    ("folder", "The path that was asked about, as it was given."),
    (
        "file",
        "The file that `--config` named, as it was given, or the files looked for, one space apart, in the order looked for.",
    ),
];

/// The keys of the details of `invalid_contract_file`.
const OF_A_CONTRACT_FILE: &[(&str, &str)] = &[
    (
        "file",
        "The file of contracts, by its path from the repository's top.",
    ),
    (
        "why",
        "Why it does not read, in import-linter's words where it has them.",
    ),
];

/// The keys of the details of `unread_file`.
const OF_AN_UNREAD_FILE: &[(&str, &str)] = &[
    (
        "file",
        "The first such file in the order of their paths, by its path from the repository's top.",
    ),
    (
        "why",
        "Why it was not read whole, and how many such files there are where there are several.",
    ),
];

/// The keys of the details of `invalid_configuration`.
const OF_A_CONFIGURATION: &[(&str, &str)] = &[
    (
        "file",
        "The configuration's file, by its path from the repository's top.",
    ),
    (
        "why",
        "Why it does not read: in the words of the reader of TOML, or what the configuration holds and what to write.",
    ),
    (
        "line",
        "The line of the file at which the fault stands, in digits, from 1; left out where the fault is the file's own, as a link's that leads nowhere.",
    ),
];

/// The keys of the details of `unknown_key`.
const OF_A_KEY: &[(&str, &str)] = &[
    (
        "file",
        "The configuration's file, by its path from the repository's top.",
    ),
    (
        "key",
        "The first key that this version does not know, by its path under the configuration's table, as `units`, `forbid[2].form` or `impact.owes[2].test`, in the order in which the file writes the keys.",
    ),
    (
        "nearest",
        "The key that this version knows nearest to it, by the same path.",
    ),
    ("line", "The line of the key, in digits, from 1."),
];

/// The keys of the details of `unwritable_output`.
const OF_AN_OUTPUT: &[(&str, &str)] = &[
    (
        "folder",
        "The folder that `--out` names, or the folder that `rules migrate` writes in, as it was given, cut as a caller's text is.",
    ),
    ("why", "What the system said, cut as a caller's text is."),
];

/// The keys of the details of `unread_change`.
const OF_A_CHANGE: &[(&str, &str)] = &[
    FOLDER,
    (
        "files",
        "The first such files by their paths from the top, in the order of the paths, ten at most and as many as the line's bound lets, each cut as a caller's text is, joined by `, `; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
    ),
    ("count", "How many such files there are, in digits."),
    (
        "truncated",
        "Whether `files` names fewer files than `count` counts, by the ten or by the line's bound: `true` or `false`.",
    ),
];

/// The keys of the details of `nothing_to_freeze`.
const OF_WHAT_IS_LEFT_OUT: &[(&str, &str)] = &[
    FOLDER,
    (
        "left_out",
        "What was left out and why, in the shape of `left_out` in `frozen.v0`: `total`, how many were; under its own `left_out` the first of them, in the order of the files and the lines that declare them, ten at most and as many as the line's bound lets, each with its `id`, `file`, `line` and `why`; `count`, how many those are; and `truncated`, whether they are fewer than `total`.",
    ),
];

/// The keys of the details of `already_declared`.
const OF_A_DECLARATION: &[(&str, &str)] = &[
    (
        "file",
        "The file that declares something, by its path from the repository's top.",
    ),
    (
        "line",
        "The line of its first key that declares something, in digits, from 1.",
    ),
    ("key", "That key, as the file writes it."),
];

/// The keys of the details of `output_exists`.
const OF_A_FILE_THERE: &[(&str, &str)] =
    &[("file", "The file, by its path from the repository's top.")];

impl Reason {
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
            | Self::HoldsUnits
            | Self::HoldsMissing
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
            | Self::UnreadFile
            | Self::UnwritableOutput
            | Self::OutsideSuite
            | Self::AlreadyDeclared
            | Self::OutputExists
            | Self::NoConfiguration
            | Self::NothingToFreeze => self.asked_details(),
        }
    }

    /// Returns the keys of the details of a refusal for this reason whose values are each a text that the caller, the tree or the system gave, which a line cuts and gives way (8.3 and 8.7 of `docs/spec/output.md`): every key but those whose value is the program's own words, a number, or a list (8.8).
    pub(crate) const fn texts(self) -> &'static [&'static str] {
        match self {
            Self::UnknownCommand => &["command"],
            Self::UnknownOption => &["option"],
            Self::UnknownName => &["name"],
            Self::InvalidSetting | Self::InvalidPoint => &["value"],
            Self::UnknownFolder
            | Self::NoRepository
            | Self::BareRepository
            | Self::TwoConfigurations
            | Self::UnreadChange
            | Self::NoConfiguration
            | Self::NothingToFreeze => &["folder"],
            Self::InsideRepository => &["folder", "top"],
            Self::UnreadableFolder | Self::UnbuiltGraph | Self::UnwritableOutput => {
                &["folder", "why"]
            }
            Self::NotATree => &["folder", "path"],
            Self::NamesNothing => &["selector", "name"],
            Self::HoldsUnits | Self::HoldsMissing => &["selector"],
            Self::NoSuchRevision | Self::ShallowHistory | Self::NoMergeBase => {
                &["folder", "revision"]
            }
            Self::MissingObjects => &["folder", "revision", "path"],
            Self::InvalidPath => &["folder", "revision", "path", "why"],
            Self::NoDefaultBase => &["folder", "remote"],
            Self::NoContractFile => &["folder", "file"],
            Self::InvalidContractFile | Self::UnreadFile => &["file", "why"],
            Self::InvalidConfiguration | Self::OutputExists => &["file"],
            Self::UnknownKey | Self::AlreadyDeclared => &["file", "key"],
            Self::OutsideSuite => &["selector", "suite"],
            Self::InvalidWord
            | Self::InvalidOptionUse
            | Self::MissingOption
            | Self::InvalidSelector => &[],
        }
    }

    /// Returns the keys of the details of a refusal for a reason that a leaf's own parts give: its options, its sets, its revision and its file of contracts.
    pub(super) const fn asked_details(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::InvalidOptionUse => &[
                ("option", "The option, as the command's template writes it."),
                (
                    "why",
                    "Which it is: `twice`; `no_value`; `reading`, an option that the reading chosen by `--compat`, or by its absence, does not take; `format`, a file whose name asks for a form that the command does not write; or `outside`, a file outside the repository, which a path that climbs above its top or one from the root of the file system outside it names.",
                ),
            ],
            Self::MissingOption => &[(
                "option",
                "What is missing, as the command's template writes it: `<from>`, `<to>` or `--to`.",
            )],
            Self::InvalidPoint => &[
                ("option", "The option, `--when`."),
                ("value", "The value, as it was given."),
            ],
            Self::InvalidSelector => OF_A_SELECTOR,
            Self::NamesNothing => &[
                (
                    "option",
                    "Where the set was given, as the command's template writes it.",
                ),
                ("selector", "The set's canonical form."),
                (
                    "name",
                    "The canonical form of the set's name that names nothing: a path, a glob, a unit, or `ext:` and a package's name.",
                ),
            ],
            Self::HoldsUnits | Self::HoldsMissing => OF_A_SET,
            Self::NoSuchRevision | Self::ShallowHistory | Self::NoMergeBase => OF_A_NAME,
            Self::NoDefaultBase => OF_A_DEFAULT_BASE,
            Self::MissingObjects => OF_AN_OBJECT,
            Self::InvalidPath => OF_A_PATH,
            Self::NoContractFile => OF_NO_CONTRACT_FILE,
            Self::InvalidContractFile => OF_A_CONTRACT_FILE,
            Self::TwoConfigurations | Self::NoConfiguration => &[FOLDER],
            Self::NothingToFreeze => OF_WHAT_IS_LEFT_OUT,
            Self::InvalidConfiguration => OF_A_CONFIGURATION,
            Self::UnknownKey => OF_A_KEY,
            Self::UnreadChange => OF_A_CHANGE,
            Self::UnreadFile => OF_AN_UNREAD_FILE,
            Self::UnwritableOutput => OF_AN_OUTPUT,
            Self::OutsideSuite => &[
                ("option", "The option that named the test, `--test`."),
                ("selector", "The test's canonical form."),
                (
                    "suite",
                    "The canonical form of the policy's `suite`, which chooses the tests that the command chooses among.",
                ),
            ],
            Self::AlreadyDeclared => OF_A_DECLARATION,
            Self::OutputExists => OF_A_FILE_THERE,
            Self::UnknownCommand
            | Self::UnknownOption
            | Self::UnknownName
            | Self::InvalidSetting
            | Self::InvalidWord
            | Self::UnknownFolder
            | Self::NoRepository
            | Self::InsideRepository
            | Self::BareRepository
            | Self::UnreadableFolder
            | Self::NotATree
            | Self::UnbuiltGraph => &[],
        }
    }
}
