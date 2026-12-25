// SPDX-License-Identifier: MIT OR Apache-2.0
//! A refusal: what an output carries when the command is not answered with what was asked.

use serde_json::{Map, Value};

use crate::output::bound::{ECHO, cut, halved};
use crate::record::shown_value;
use crate::{Code, ListedRule, Quoting, Reason, Shown};

/// What an output carries when it refuses: its `error`, with the code, the reason, the message and the details, and its `fix`.
///
/// A refusal is made by the constructor of its reason, such as
/// [`Refusal::unknown_option`], which takes the values that its details
/// carry, so that its message is the registry's own text, and so is its fix,
/// save where [`Refusal::naming_roots`] gives it one, and its details hold
/// the keys that the reason declares. One read from a line
/// holds what the line carried, and its reason may be one that this version
/// does not know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    code: Code,
    reason: String,
    message: String,
    details: Map<String, Value>,
    fix: String,
    listed: Option<Listed>,
    quoting: Option<(&'static str, Quoting)>,
}

/// The key of `unread_change`'s details that names its files, joined by `, `.
const FILES: &str = "files";

/// The key of `unread_change`'s details that says whether `files` names fewer files than there are.
const TRUNCATED: &str = "truncated";

/// The key of `nothing_to_freeze`'s details that says what was left out and why, in the shape that `left_out` has in `frozen.v0`.
const LEFT_OUT: &str = "left_out";

/// The key of the details of `invalid_selector` and `invalid_configuration` whose words quote texts.
const WHY: &str = "why";

/// Where a fix has the codebase's roots written.
const HEAD: &str =
    "the head of the configuration at the repository's top, an `ordy.toml` where none stands";

/// The list that a refusal's details hold, in its order, so that a line too long for its bound can name fewer.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Listed {
    /// The files of `unread_change`.
    Files {
        /// The names that the list may name.
        names: Vec<String>,
        /// How many there are, those that the list never names among them.
        total: usize,
    },
    /// What `nothing_to_freeze` left out.
    LeftOut(Shown<ListedRule>),
}

impl Listed {
    /// Writes the list in `details`: the files joined by `, `, and whether they are fewer than there are; what was left out under its one key.
    fn put(&self, details: &mut Map<String, Value>) {
        match self {
            Self::Files { names, total } => {
                details.insert(FILES.to_owned(), Value::from(names.join(", ")));
                details.insert(TRUNCATED.to_owned(), Value::from(names.len() < *total));
            }
            Self::LeftOut(shown) => {
                let shown = shown_value(shown, LEFT_OUT, ListedRule::value);
                details.insert(LEFT_OUT.to_owned(), shown);
            }
        }
    }

    /// Returns the list with each of its texts cut to its first `most` characters.
    fn cut(&self, most: usize) -> Self {
        match self {
            Self::Files { names, total } => Self::Files {
                names: names.iter().map(|name| cut(name, most)).collect(),
                total: *total,
            },
            Self::LeftOut(shown) => {
                let items = shown.items().iter().map(|item| item.cut(most));
                Self::LeftOut(Shown::naming(shown.total(), items.collect()))
            }
        }
    }

    /// Returns whether the list gives way before any text does: what was left out, whose every item says why, which a text cut to a stump does not.
    const fn leads(&self) -> bool {
        match self {
            Self::Files { .. } => false,
            Self::LeftOut(_) => true,
        }
    }

    /// Returns the list with its last item left out; `None` where it names one alone, or none, so that it is never emptied.
    fn fewer(&self) -> Option<Self> {
        match self {
            Self::Files { names, total } => shorter(names).map(|names| Self::Files {
                names,
                total: *total,
            }),
            Self::LeftOut(shown) => shorter(shown.items())
                .map(|items| Self::LeftOut(Shown::naming(shown.total(), items))),
        }
    }
}

/// Returns `items` with the last left out, or `None` where that leaves none.
fn shorter<T: Clone>(items: &[T]) -> Option<Vec<T>> {
    let (_, kept) = items.split_last()?;
    (!kept.is_empty()).then(|| kept.to_vec())
}

impl Refusal {
    /// Returns the refusal for `reason`, whose details pair each key that the reason declares with the value of `values` at its place.
    fn of(reason: Reason, values: &[&str]) -> Self {
        Self {
            code: reason.code(),
            reason: reason.name().to_owned(),
            message: reason.message().to_owned(),
            details: reason
                .details()
                .iter()
                .zip(values)
                .map(|((key, _), value)| ((*key).to_owned(), Value::from(*value)))
                .collect(),
            fix: reason.fix().to_owned(),
            listed: None,
            quoting: None,
        }
    }

    /// Returns the refusal with `listed` written in its details.
    fn listing(mut self, listed: Listed) -> Self {
        listed.put(&mut self.details);
        self.listed = Some(listed);
        self
    }

    /// Returns the refusal whose detail `why` is `why`, as written where nothing gives way.
    fn quoting(mut self, why: Quoting) -> Self {
        self.details
            .insert(WHY.to_owned(), Value::from(why.as_written()));
        self.quoting = Some((WHY, why));
        self
    }

    /// Returns the refusal as a line carried it, part by part.
    pub(crate) const fn read(
        code: Code,
        reason: String,
        message: String,
        details: Map<String, Value>,
        fix: String,
    ) -> Self {
        Self {
            code,
            reason,
            message,
            details,
            fix,
            listed: None,
            quoting: None,
        }
    }

    /// Returns the refusal with each text of its details given way `step` times, as 8.7 of `docs/spec/output.md` says: each text that the caller, the tree or the system gave, the texts of its list among them, cut to its first [`ECHO`] characters halved `step` times, and each text that its words quote to its first 48 halved as often; the step 0 is the refusal as it is.
    pub(crate) fn given_way(&self, step: u32) -> Self {
        let most = halved(ECHO, step);
        let mut given = self.clone();
        for key in self.known().map_or(&[][..], Reason::texts) {
            if let Some(Value::String(text)) = given.details.get_mut(*key) {
                *text = cut(text, most);
            }
        }
        if let Some((key, quoting)) = &self.quoting {
            given
                .details
                .insert((*key).to_owned(), Value::from(quoting.at(step)));
        }
        match &self.listed {
            Some(listed) => given.listing(listed.cut(most)),
            None => given,
        }
    }

    /// Returns the refusal with the last item of the list that its details hold left out; `None` where it holds no list, or one of one item, so that the list is never emptied.
    pub(crate) fn fewer(&self) -> Option<Self> {
        let fewer = self.listed.as_ref()?.fewer()?;
        Some(self.clone().listing(fewer))
    }

    /// Returns whether the refusal's details hold a list that gives way before any text does (8.7 of `docs/spec/output.md`).
    pub(crate) fn list_leads(&self) -> bool {
        self.listed.as_ref().is_some_and(Listed::leads)
    }

    /// Returns the code, which sets the exit class.
    #[must_use]
    pub const fn code(&self) -> Code {
        self.code
    }

    /// Returns the reason's name, as the line spells it.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// Returns the reason as a member of the registry, or `None` when this version does not know it.
    #[must_use]
    pub fn known(&self) -> Option<Reason> {
        Reason::named(&self.reason)
    }

    /// Returns what happened, for a reader.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the facts of the refusal, by name: every value that varies.
    #[must_use]
    pub const fn details(&self) -> &Map<String, Value> {
        &self.details
    }

    /// Returns what to do, as an instruction.
    #[must_use]
    pub fn fix(&self) -> &str {
        &self.fix
    }

    /// Returns the refusal of a command line whose first words spell no path of the tree.
    #[must_use]
    pub fn unknown_command(command: &str) -> Self {
        Self::of(Reason::UnknownCommand, &[command])
    }

    /// Returns the refusal of an option that the command does not take.
    #[must_use]
    pub fn unknown_option(option: &str) -> Self {
        Self::of(Reason::UnknownOption, &[option])
    }

    /// Returns the refusal of a `describe` that is asked about a path that no leaf has.
    #[must_use]
    pub fn unknown_name(name: &str) -> Self {
        Self::of(Reason::UnknownName, &[name])
    }

    /// Returns the refusal of a setting whose value the program does not take.
    #[must_use]
    pub fn invalid_setting(setting: &str, value: &str, expected: &str) -> Self {
        Self::of(Reason::InvalidSetting, &[setting, value, expected])
    }

    /// Returns the refusal of a command line whose word at `place`, counted from 1 after the program's name, is not text.
    #[must_use]
    pub fn invalid_word(place: &str) -> Self {
        Self::of(Reason::InvalidWord, &[place])
    }

    /// Returns the refusal of a command that is asked about a path that names no folder.
    #[must_use]
    pub fn unknown_folder(folder: &str) -> Self {
        Self::of(Reason::UnknownFolder, &[folder])
    }

    /// Returns the refusal of an option of a leaf's own given twice, or with no value, as `why` says: `twice` or `no_value`.
    #[must_use]
    pub fn invalid_option_use(option: &str, why: &str) -> Self {
        Self::of(Reason::InvalidOptionUse, &[option, why])
    }

    /// Returns the refusal of a command line that lacks `option`, a part that its leaf asks for.
    #[must_use]
    pub fn missing_option(option: &str) -> Self {
        Self::of(Reason::MissingOption, &[option])
    }

    /// Returns the refusal of a value of `option` that is no point.
    #[must_use]
    pub fn invalid_point(option: &str, value: &str) -> Self {
        Self::of(Reason::InvalidPoint, &[option, value])
    }

    /// Returns the refusal of a selector given at `option` that does not read, refused at the byte `at` for the reason `why`, whose words quote the selector's texts.
    #[must_use]
    pub fn invalid_selector(option: &str, at: &str, why: impl Into<Quoting>) -> Self {
        Self::of(Reason::InvalidSelector, &[option, at]).quoting(why.into())
    }

    /// Returns the refusal of a set given at `option`, whose canonical form is `selector`, one of whose names, whose canonical form is `name`, names nothing of the graph.
    #[must_use]
    pub fn names_nothing(option: &str, selector: &str, name: &str) -> Self {
        Self::of(Reason::NamesNothing, &[option, selector, name])
    }

    /// Returns the refusal of a selector given at `option`, whose canonical form is `selector`, that holds a unit.
    #[must_use]
    pub fn holds_units(option: &str, selector: &str) -> Self {
        Self::of(Reason::HoldsUnits, &[option, selector])
    }

    /// Returns the refusal of a selector given at `option`, whose canonical form is `selector`, that holds missing names.
    #[must_use]
    pub fn holds_missing(option: &str, selector: &str) -> Self {
        Self::of(Reason::HoldsMissing, &[option, selector])
    }

    /// Returns the refusal of a command that is asked about a folder in no repository.
    #[must_use]
    pub fn no_repository(folder: &str) -> Self {
        Self::of(Reason::NoRepository, &[folder])
    }

    /// Returns the refusal of a command that is asked about a folder inside the repository whose top is `top`, and not that top.
    #[must_use]
    pub fn inside_repository(folder: &str, top: &str) -> Self {
        Self::of(Reason::InsideRepository, &[folder, top])
    }

    /// Returns the refusal of a command that is asked about a repository with no working tree, or a folder inside one.
    #[must_use]
    pub fn bare_repository(folder: &str) -> Self {
        Self::of(Reason::BareRepository, &[folder])
    }

    /// Returns the refusal of a command that is asked about a folder that could not be read, for the reason `why`.
    #[must_use]
    pub fn unreadable_folder(folder: &str, why: &str) -> Self {
        Self::of(Reason::UnreadableFolder, &[folder, why])
    }

    /// Returns the refusal of a command that is asked about a folder whose listed entries are no tree's: `path` is listed twice, or beneath a path at which an entry stands, as `why` says.
    #[must_use]
    pub fn not_a_tree(folder: &str, path: &str, why: &str) -> Self {
        Self::of(Reason::NotATree, &[folder, path, why])
    }

    /// Returns the refusal of a command that is asked about the revision `revision` of the repository at `folder`, named by `option`, whose history, which is whole, holds no such revision.
    #[must_use]
    pub fn no_such_revision(folder: &str, revision: &str, option: &str) -> Self {
        Self::of(Reason::NoSuchRevision, &[folder, revision, option])
    }

    /// Returns the refusal of a command that is asked about the revision `revision` of the repository at `folder`, named by `option`, whose history is cut and holds no such revision, or none where it and the head meet.
    #[must_use]
    pub fn shallow_history(folder: &str, revision: &str, option: &str) -> Self {
        Self::of(Reason::ShallowHistory, &[folder, revision, option])
    }

    /// Returns the refusal of a command that is asked about the revision `revision` of the repository at `folder`, named by `option`, which does not hold the object at `path`, `.` for the revision's top.
    #[must_use]
    pub fn missing_objects(folder: &str, revision: &str, path: &str, option: &str) -> Self {
        Self::of(Reason::MissingObjects, &[folder, revision, path, option])
    }

    /// Returns the refusal of a command that is asked about the revision `revision` of the repository at `folder`, named by `option`, which records `path`, which the program refuses to read, as `why` says.
    #[must_use]
    pub fn invalid_path(folder: &str, revision: &str, path: &str, why: &str, option: &str) -> Self {
        Self::of(Reason::InvalidPath, &[folder, revision, path, why, option])
    }

    /// Returns the refusal of a check of the repository at `folder` that names no base, whose history records no default branch for `remote`.
    #[must_use]
    pub fn no_default_base(folder: &str, remote: &str) -> Self {
        Self::of(Reason::NoDefaultBase, &[folder, remote])
    }

    /// Returns the refusal of a check of the repository at `folder` whose base, the revision `revision` named by `option`, shares no commit with its head, in a history that is whole.
    #[must_use]
    pub fn no_merge_base(folder: &str, revision: &str, option: &str) -> Self {
        Self::of(Reason::NoMergeBase, &[folder, revision, option])
    }

    /// Returns the refusal of a check of the repository at `folder`, whose top holds both an `ordy.toml` and a `[tool.ordy]` table.
    #[must_use]
    pub fn two_configurations(folder: &str) -> Self {
        Self::of(Reason::TwoConfigurations, &[folder])
    }

    /// Returns the refusal of a configuration, `file`, that does not read, for the reason `why`, whose words quote the file's texts, at the line `line` where the fault stands at one.
    #[must_use]
    pub fn invalid_configuration(file: &str, why: impl Into<Quoting>, line: Option<u32>) -> Self {
        let why = why.into();
        let line = line.map(|line| line.to_string());
        let mut values = vec![file, why.as_written()];
        values.extend(line.as_deref());
        let refusal = Self::of(Reason::InvalidConfiguration, &values);
        refusal.quoting(why)
    }

    /// Returns the refusal of a configuration, `file`, that holds at the line `line` the key `key`, which this version does not know, `nearest` the known key nearest to it.
    #[must_use]
    pub fn unknown_key(file: &str, key: &str, nearest: &str, line: u32) -> Self {
        Self::of(Reason::UnknownKey, &[file, key, nearest, &line.to_string()])
    }

    /// Returns the refusal of a check of the repository at `folder`, `count` files of whose change were not read whole: `files` are the first of them, which its details name, all of them or as many as the line's bound lets, and say whether they are fewer than `count`.
    #[must_use]
    pub fn unread_change(folder: &str, files: &[String], count: usize) -> Self {
        let refusal = Self::of(Reason::UnreadChange, &[folder, "", &count.to_string()]);
        refusal.listing(Listed::Files {
            names: files.to_vec(),
            total: count,
        })
    }

    /// Returns the refusal of the files that `--out` asks for, which cannot
    /// be written in `folder`, as the system says `why`.
    #[must_use]
    pub fn unwritable_output(folder: &str, why: &str) -> Self {
        Self::of(Reason::UnwritableOutput, &[folder, why])
    }

    /// Returns the refusal of a test given at `option`, whose canonical form is `selector`, that the policy's suite, whose canonical form is `suite`, leaves out.
    #[must_use]
    pub fn outside_suite(option: &str, selector: &str, suite: &str) -> Self {
        Self::of(Reason::OutsideSuite, &[option, selector, suite])
    }

    /// Returns the refusal of a command that writes declarations only where
    /// none are: the file `file` declares something, first at its line
    /// `line`, under the key `key`.
    #[must_use]
    pub fn already_declared(file: &str, line: u32, key: &str) -> Self {
        Self::of(Reason::AlreadyDeclared, &[file, &line.to_string(), key])
    }

    /// Returns the refusal of a command that reads declarations, of the
    /// folder `folder`, whose configuration declares no rule and no unit.
    #[must_use]
    pub fn no_configuration(folder: &str) -> Self {
        Self::of(Reason::NoConfiguration, &[folder])
    }

    /// Returns the refusal of a freezing of the folder `folder`, whose
    /// declarations hold no rule that a contract says: `left_out` counts
    /// what it left out and names the first, of which its details name all
    /// or as many as the line's bound lets.
    #[must_use]
    pub fn nothing_to_freeze(folder: &str, left_out: Shown<ListedRule>) -> Self {
        let refusal = Self::of(Reason::NothingToFreeze, &[folder]);
        refusal.listing(Listed::LeftOut(left_out))
    }

    /// Returns the refusal of a command that would make the file `file`,
    /// at whose path a file stands.
    #[must_use]
    pub fn output_exists(file: &str) -> Self {
        Self::of(Reason::OutputExists, &[file])
    }

    /// Returns the refusal of a graph that could not be built from the files of `folder`, for the reason `why`.
    #[must_use]
    pub fn unbuilt_graph(folder: &str, why: &str) -> Self {
        Self::of(Reason::UnbuiltGraph, &[folder, why])
    }

    /// Returns the refusal of a command that finds no file of import-linter's contracts at `folder`: `file` is the file that `--config` named, or the files looked for.
    #[must_use]
    pub fn no_contract_file(folder: &str, file: &str) -> Self {
        Self::of(Reason::NoContractFile, &[folder, file])
    }

    /// Returns the refusal of a file of import-linter's contracts, `file`, that does not read, for the reason `why`.
    #[must_use]
    pub fn invalid_contract_file(file: &str, why: &str) -> Self {
        Self::of(Reason::InvalidContractFile, &[file, why])
    }

    /// Returns the refusal with the fix that names `roots`, the codebase's roots under which every root package of the contracts is found; or, where there are none to name, where one holds a character that is no letter or digit of ASCII, `/`, `.`, `_` or `-`, or where they pass [`ECHO`] characters together, the fix that asks for them, so that it quotes no other text of the tree and its line keeps its bound.
    #[must_use]
    pub fn naming_roots(mut self, roots: &[String]) -> Self {
        let plain = |letter: char| letter.is_ascii_alphanumeric() || "/._-".contains(letter);
        let named = roots.join("\", \"");
        let safe = roots.iter().all(|root| root.chars().all(plain));
        self.fix = if safe && !roots.is_empty() && named.len() <= ECHO {
            format!(
                "Write `roots = [\"{named}\"]` at {HEAD}, and ask again: every root package is found so."
            )
        } else {
            format!(
                "Write in `roots`, at {HEAD}, each folder that the root packages are imported from, and ask again: one folder may not be enough."
            )
        };
        self
    }

    /// Returns the refusal of a command that writes from the imports of `file`, a file that was not read whole, for the reason `why`.
    #[must_use]
    pub fn unread_file(file: &str, why: &str) -> Self {
        Self::of(Reason::UnreadFile, &[file, why])
    }
}
