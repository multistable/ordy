// SPDX-License-Identifier: MIT OR Apache-2.0
//! A leaf as a command, and the tree that holds every one.

use std::fmt;
use std::sync::Arc;

use formats::{ExitClass, Leaf, NextAction, Outcome, Reason};
use serde_json::{Map, Value};

/// The path of the leaf that describes the tree, which the bare program and `--help` answer with.
pub const DESCRIBE: &str = "describe";

/// The option that asks for the rendering for a person.
pub const HUMAN: &str = "--human";

/// The option that asks for the description of the command that the command line names.
pub const HELP: &str = "--help";

/// The option that asks for the program's version in place of any command.
pub const VERSION: &str = "--version";

/// The options that every command takes, each with what it asks for.
pub const OPTIONS: [(&str, &str); 3] = [
    (
        HUMAN,
        "Print the rendering for a person in place of the one line.",
    ),
    (
        HELP,
        "Describe the command that the command line names, and do not run it.",
    ),
    (VERSION, "Give the program's version, and run no command."),
];

/// What a leaf gives when it runs: its outcome, and the commands that may follow.
pub type Ran = (Outcome, Vec<NextAction>);

/// What a leaf that writes notes gives when it runs: what it ran to, and each note for standard error, one line each with no line feed, which no output holds (1.4 of `docs/spec/output.md`).
pub type Noted = (Ran, Vec<String>);

/// How a leaf's own words become its arguments, by name.
pub type Resolve = fn(&[String]) -> Map<String, Value>;

/// How a leaf runs on the tree, with its arguments.
pub type Run = fn(&Tree, Map<String, Value>) -> Ran;

/// What a leaf that asks is run with, beside its arguments.
#[derive(Clone, Copy, Debug)]
pub struct Asking<'a> {
    /// The tree that the leaf stands in.
    pub tree: &'a Tree,
    /// The program's version, as its host gives it.
    pub version: &'a str,
    /// The words after the leaf's path, as they were given, whole.
    pub words: &'a [String],
    /// The leaf's own options that were given, each with its value, as
    /// they were given, whole, in their order; a switch with an empty one.
    pub options: &'a [(String, String)],
}

/// How a leaf that asks runs: with what it is handed, and with its arguments.
type Asks = dyn Fn(Asking<'_>, Map<String, Value>) -> Noted + Send + Sync;

/// A leaf of the tree as the program holds it: what it declares, how its words become arguments, how it runs, and a command line that provokes each refusal it lists.
#[derive(Clone)]
pub struct Command {
    leaf: Leaf,
    resolve: Resolve,
    run: Arc<Asks>,
    refusing: Vec<(Reason, &'static str)>,
    taking: &'static [&'static str],
    switching: &'static [&'static str],
    here: &'static [Reason],
    failing: Option<Failing>,
}

/// How a leaf's result says that what it checks failed: given the line's arguments and the result, the class that the program then exits with, or none.
pub(crate) type Failing = fn(&Map<String, Value>, &Value) -> Option<ExitClass>;

impl fmt::Debug for Command {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Command")
            .field("leaf", &self.leaf)
            .field("refusing", &self.refusing)
            .field("here", &self.here)
            .finish_non_exhaustive()
    }
}

impl Command {
    /// Returns the command of `leaf`, whose words `resolve` reads and which `run` runs.
    #[must_use]
    pub fn new(leaf: Leaf, resolve: Resolve, run: Run) -> Self {
        Self::asking(leaf, resolve, move |asking, args| run(asking.tree, args))
    }

    /// Returns the command of `leaf`, whose words `resolve` reads into its arguments, and which `run` runs with the program's version and those words as they were given, whole.
    ///
    /// It is the command of a leaf that asks an engine: `run` holds what it
    /// asks, and reads from the words what an argument carries cut, as a
    /// path longer than an output carries.
    #[must_use]
    pub fn asking(
        leaf: Leaf,
        resolve: Resolve,
        run: impl Fn(Asking<'_>, Map<String, Value>) -> Ran + Send + Sync + 'static,
    ) -> Self {
        Self::noting(leaf, resolve, move |asking, args| {
            (run(asking, args), Vec::new())
        })
    }

    /// Returns the command of a leaf that asks, as [`Command::asking`] does, whose `run` gives each note for standard error beside what it ran to.
    ///
    /// It is the command of a leaf whose run may say something that no
    /// output holds, as `impact` says that the recording that it read is of a
    /// deprecated version.
    #[must_use]
    pub fn noting(
        leaf: Leaf,
        resolve: Resolve,
        run: impl Fn(Asking<'_>, Map<String, Value>) -> Noted + Send + Sync + 'static,
    ) -> Self {
        Self {
            leaf,
            resolve,
            run: Arc::new(run),
            refusing: Vec::new(),
            taking: &[],
            switching: &[],
            here: &[],
            failing: None,
        }
    }

    /// Returns the command, taking `options` as its own, each with one
    /// value: the word after it, or the text after `=`.
    #[must_use]
    pub const fn taking(mut self, options: &'static [&'static str]) -> Self {
        self.taking = options;
        self
    }

    /// Returns the command, taking `switches` as its own: options that it
    /// takes with no value, each given as its word alone.
    #[must_use]
    pub const fn switching(mut self, switches: &'static [&'static str]) -> Self {
        self.switching = switches;
        self
    }

    /// Returns the command, whose result says, as `failing` reads it with the line's arguments, whether what it checks failed, and the class that the program then exits with: the line is still its result.
    #[must_use]
    pub const fn failing(mut self, failing: Failing) -> Self {
        self.failing = Some(failing);
        self
    }

    /// Returns the class that the program exits with where `outcome` is a result that says that what the command checks failed; none otherwise.
    #[must_use]
    pub fn fails(&self, outcome: &Outcome) -> Option<ExitClass> {
        match (outcome, self.failing) {
            (Outcome::Result { args, result }, Some(failing)) => failing(args, result),
            (Outcome::Result { .. } | Outcome::Refusal { .. }, _) => None,
        }
    }

    /// Returns the options that the command takes as its own, each with one value.
    #[must_use]
    pub const fn takes(&self) -> &'static [&'static str] {
        self.taking
    }

    /// Returns the switches that the command takes as its own, each with no value.
    #[must_use]
    pub const fn switches(&self) -> &'static [&'static str] {
        self.switching
    }

    /// Returns the command, stating that `line` provokes the refusal `reason`.
    #[must_use]
    pub fn refusing(mut self, reason: Reason, line: &'static str) -> Self {
        self.refusing.push((reason, line));
        self
    }

    /// Returns the command, stating that a line to it meets each reason of
    /// `reasons` where the current folder is such as the reason names:
    /// the command asks of the current folder, which no word of its line
    /// names, so no line that it states provokes them.
    #[must_use]
    pub const fn meeting_here(mut self, reasons: &'static [Reason]) -> Self {
        self.here = reasons;
        self
    }

    /// Returns the reasons that a line to the command meets where the
    /// current folder is such as each names, and that no line it states
    /// provokes.
    #[must_use]
    pub const fn met_here(&self) -> &'static [Reason] {
        self.here
    }

    /// Returns each command line that the command states will be refused, with its reason.
    #[must_use]
    pub fn refusing_lines(&self) -> &[(Reason, &'static str)] {
        &self.refusing
    }

    /// Returns what the leaf declares.
    #[must_use]
    pub const fn leaf(&self) -> &Leaf {
        &self.leaf
    }

    /// Returns the arguments that the leaf's own `words` give, by name.
    #[must_use]
    pub fn resolve(&self, words: &[String]) -> Map<String, Value> {
        (self.resolve)(words)
    }

    /// Runs the leaf with what `asking` hands it and with `args`, the arguments that its own words gave, and returns what it gives, with each note for standard error.
    #[must_use]
    pub fn run(&self, asking: Asking<'_>, args: Map<String, Value>) -> Noted {
        (self.run)(asking, args)
    }
}

/// The command tree: every leaf, in order.
#[derive(Clone, Debug)]
pub struct Tree {
    commands: Vec<Command>,
}

impl Tree {
    /// Returns the tree of `commands`, in their order.
    #[must_use]
    pub const fn new(commands: Vec<Command>) -> Self {
        Self { commands }
    }

    /// Returns every leaf, in the order of the tree.
    #[must_use]
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// Returns the leaf at `path`, or `None` when no leaf has it.
    #[must_use]
    pub fn command(&self, path: &str) -> Option<&Command> {
        self.commands
            .iter()
            .find(|command| command.leaf.path == path)
    }

    /// Returns how many words the longest path of the tree has, and one for a tree with no leaf.
    #[must_use]
    pub fn longest(&self) -> usize {
        self.commands
            .iter()
            .map(|command| command.leaf.path.split(' ').count())
            .max()
            .unwrap_or(1)
    }
}
