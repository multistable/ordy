// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `describe` declares: its template, its parameters, its result, its examples and its refusals.

use formats::{Effect, Leaf, Reason, description_schema};
use serde_json::{Map, Value, json};

use crate::describe::{args, run};
use crate::line::ECHO;
use crate::{Command, DESCRIBE};

/// The command lines that the leaf states will be refused, each with its reason; the last holds the word `$'a\\xff'`, as a shell spells the bytes `a` and `0xff`, which are no text.
const REFUSING: [(Reason, &str); 4] = [
    (Reason::UnknownName, "ordy describe nope"),
    (Reason::UnknownOption, "ordy describe --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy describe"),
    (Reason::InvalidWord, "ordy describe $'a\\xff'"),
];

/// Returns `schema` as the object it is, and an empty object for any other value.
fn object(schema: Value) -> Map<String, Value> {
    match schema {
        Value::Object(fields) => fields,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    }
}

/// Returns the leaf `describe` as a command of the tree.
pub(crate) fn command() -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "name": {
                "description": "The path of a leaf of the tree; its words may be given apart.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: DESCRIBE.to_owned(),
        description: "Describe the command tree or one command of it.".to_owned(),
        template: "ordy describe [<name>]".to_owned(),
        parameters: object(parameters),
        result: object(description_schema()),
        examples: vec![
            "ordy describe".to_owned(),
            "ordy describe describe".to_owned(),
        ],
        effect: Effect::Read,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::new(leaf, args::resolve, run::run),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
