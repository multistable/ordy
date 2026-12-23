// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a leaf that asks a question is declared: its parameters, its result, the options it takes, and the command that runs it.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason};
use serde_json::{Map, Value, json};

use crate::Command;
use crate::line::ECHO;

use super::{args, run};

/// The reasons that a question meets where the current folder is such as
/// each names, as 4.6 of `docs/spec/questions.md` names them, those of the
/// revision that `--at` names among them, since whether a history holds a
/// revision is the repository's: no line states one, since no word of a
/// question names the folder.
pub(crate) const HERE: [Reason; 12] = [
    Reason::NoRepository,
    Reason::BareRepository,
    Reason::InsideRepository,
    Reason::UnreadableFolder,
    Reason::NoSuchRevision,
    Reason::ShallowHistory,
    Reason::MissingObjects,
    Reason::InvalidPath,
    Reason::NotATree,
    Reason::TwoConfigurations,
    Reason::InvalidConfiguration,
    Reason::UnbuiltGraph,
];

/// Every reason that a line to `why`, `reach` or `dependents` can meet, in
/// the order of 4.7 of `docs/spec/questions.md`, which is the leaf's
/// `errors`.
const MEETS: [Reason; 20] = [
    Reason::InvalidWord,
    Reason::UnknownOption,
    Reason::InvalidSetting,
    Reason::InvalidOptionUse,
    Reason::MissingOption,
    Reason::InvalidPoint,
    Reason::NoRepository,
    Reason::BareRepository,
    Reason::InsideRepository,
    Reason::UnreadableFolder,
    Reason::NoSuchRevision,
    Reason::ShallowHistory,
    Reason::InvalidPath,
    Reason::MissingObjects,
    Reason::InvalidSelector,
    Reason::NotATree,
    Reason::TwoConfigurations,
    Reason::InvalidConfiguration,
    Reason::UnbuiltGraph,
    Reason::NamesNothing,
];

/// Every reason that a line to `query` can meet, in the order of 4.7 of
/// `docs/spec/questions.md`: those of the other questions but
/// `invalid_point`, since it takes no point, with `holds_units` and
/// `holds_missing` after `invalid_selector`.
const MEETS_QUERY: [Reason; 21] = [
    Reason::InvalidWord,
    Reason::UnknownOption,
    Reason::InvalidSetting,
    Reason::InvalidOptionUse,
    Reason::MissingOption,
    Reason::NoRepository,
    Reason::BareRepository,
    Reason::InsideRepository,
    Reason::UnreadableFolder,
    Reason::NoSuchRevision,
    Reason::ShallowHistory,
    Reason::InvalidPath,
    Reason::MissingObjects,
    Reason::InvalidSelector,
    Reason::HoldsUnits,
    Reason::HoldsMissing,
    Reason::NotATree,
    Reason::TwoConfigurations,
    Reason::InvalidConfiguration,
    Reason::UnbuiltGraph,
    Reason::NamesNothing,
];

/// The options that a question takes as its own, each with one value.
pub(crate) const TAKING: [&str; 6] = ["--to", "--when", "--avoiding", "--only", "--exclude", AT];

/// The option that names the revision whose files are read.
pub(crate) const AT: &str = "--at";

/// Names which question a leaf asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Of {
    /// `why`.
    Why,
    /// `reach`.
    Reach,
    /// `dependents`.
    Dependents,
    /// `query`.
    Query,
}

impl Of {
    /// Returns the leaf's path.
    pub(crate) const fn path(self) -> &'static str {
        match self {
            Self::Why => "why",
            Self::Reach => "reach",
            Self::Dependents => "dependents",
            Self::Query => "query",
        }
    }

    /// Returns the key of the leaf's positional words among its
    /// arguments, as its template names them.
    pub(crate) const fn asked(self) -> &'static str {
        match self {
            Self::Why | Self::Reach => "from",
            Self::Dependents => "to",
            Self::Query => "selector",
        }
    }

    /// Returns the options that the leaf takes as its own: `why` takes
    /// `--to`, which the others do not, and `query` takes `--at` alone,
    /// since its selector writes the rest inside its calls.
    pub(crate) fn taking(self) -> &'static [&'static str] {
        match self {
            Self::Why => &TAKING,
            Self::Reach | Self::Dependents => TAKING.get(1..).unwrap_or_default(),
            Self::Query => TAKING.get(5..).unwrap_or_default(),
        }
    }

    /// Returns the reasons that a line to the leaf can meet, in the order of
    /// 4.7 of `docs/spec/questions.md`, which is its `errors`.
    pub(crate) const fn meets(self) -> &'static [Reason] {
        match self {
            Self::Why | Self::Reach | Self::Dependents => &MEETS,
            Self::Query => &MEETS_QUERY,
        }
    }
}

/// What a leaf that asks a question declares of its own.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Declared {
    /// Which question it asks.
    pub(crate) of: Of,
    /// What it does, in one sentence.
    pub(crate) description: &'static str,
    /// Its template.
    pub(crate) template: &'static str,
    /// Its examples, each a command line that runs as written.
    pub(crate) examples: &'static [&'static str],
    /// The command lines that it states will be refused, each with its reason.
    pub(crate) refusing: &'static [(Reason, &'static str)],
    /// The schema of its result.
    pub(crate) result: fn() -> Value,
}

/// Returns the schema of a text that a caller gives, carried as an output carries it.
fn given(described: &str) -> Value {
    json!({
        "description": described,
        "type": "string",
        "minLength": 1,
        "maxLength": ECHO + 1
    })
}

/// Returns the schema of the parameters of the leaf that asks `of`.
fn parameters(of: Of) -> Value {
    let mut properties = Map::new();
    properties.insert(
        of.asked().to_owned(),
        given("The set asked of, a selector; its words may be given apart, and are joined by one space."),
    );
    if of == Of::Why {
        properties.insert(
            "to".to_owned(),
            given("The second set, a selector, which the chain ends in."),
        );
    }
    if of != Of::Query {
        narrowing(&mut properties);
    }
    properties.insert(
        "at".to_owned(),
        given("The revision whose files are read, from the history of the repository that holds the current folder, with no checkout, as git names it; the files as they stand when none is given."),
    );
    json!({ "type": "object", "properties": properties, "additionalProperties": false })
}

/// Adds to `properties` the parameters of a question whose set is walked
/// and narrowed by options: its point, its set to avoid, and its sets kept
/// and dropped.
fn narrowing(properties: &mut Map<String, Value>) {
    properties.insert(
        "when".to_owned(),
        given("The point that the edges are followed up to: `at-import`, `loaded` or `mentioned`, the last where none is given."),
    );
    properties.insert(
        "avoiding".to_owned(),
        given("The set that each route avoids, a selector."),
    );
    properties.insert(
        "only".to_owned(),
        given("The set whose files and packages alone the answer keeps, a selector."),
    );
    properties.insert(
        "exclude".to_owned(),
        given("The set whose files and packages the answer drops, a selector."),
    );
}

/// Returns `schema` as the object it is, and an empty object for any other value.
fn object(schema: Value) -> Map<String, Value> {
    match schema {
        Value::Object(fields) => fields,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    }
}

/// Returns the leaf that `declared` declares, as a command of a tree, which asks `engine`.
pub(crate) fn command(declared: Declared, engine: Arc<dyn Engine>) -> Command {
    let leaf = Leaf {
        path: declared.of.path().to_owned(),
        description: declared.description.to_owned(),
        template: declared.template.to_owned(),
        parameters: object(parameters(declared.of)),
        result: object((declared.result)()),
        examples: declared
            .examples
            .iter()
            .map(|line| (*line).to_owned())
            .collect(),
        effect: Effect::Read,
        errors: declared.of.meets().to_vec(),
    };
    let of = declared.of;
    let resolve = match of {
        Of::Why | Of::Reach => args::from,
        Of::Dependents => args::to,
        Of::Query => args::selector,
    };
    declared.refusing.iter().fold(
        Command::asking(leaf, resolve, move |asking, args| {
            run::run(of, engine.as_ref(), asking, args)
        })
        .taking(of.taking())
        .meeting_here(&HERE),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
