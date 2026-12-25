// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one output: what every command prints, one JSON value on one line.

use serde_json::{Map, Value, json};

use crate::output::bound::{ECHO, LINE, QUOTE, cut, halved};
use crate::output::text::shield;
use crate::{ExitClass, Reason, Refusal};

/// The version of the output's format, which every line carries as `format_version`.
///
/// It is also the number in the name of each committed schema. Adding a
/// field never raises it; a change that an older reader would misread does.
pub const FORMAT_VERSION: u32 = 1;

/// The program's name, which opens the `command` of every line and of every next action.
pub const PROGRAM: &str = "ordy";

/// A command that may follow, written so that it runs as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextAction {
    /// The command, written so that it runs as it is.
    pub command: String,
    /// What the command does, in a sentence.
    pub description: String,
}

impl NextAction {
    /// Returns the next action that runs `command`, which does what `description` says.
    #[must_use]
    pub fn new(command: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            description: description.into(),
        }
    }
}

/// Whether the command ran: what it returns, or how the line refuses, with the arguments it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The command ran.
    Result {
        /// The arguments the leaf ran with, by name, and an empty map when it was given none.
        args: Map<String, Value>,
        /// What the leaf returns, of the form that its description declares.
        result: Value,
    },
    /// The line is a refusal.
    Refusal {
        /// The arguments the leaf read, by name; `None` when the command line was refused before a leaf read any.
        args: Option<Map<String, Value>>,
        /// What the line says of the refusal.
        refusal: Refusal,
    },
}

/// What every command prints: one JSON value, written as one line.
///
/// Its fields in the line are `format_version`, `ok`, `command`, `args`,
/// then `result` when `ok` is `true`, or `error` and `fix` when it is
/// `false`, then `next_actions`. `ok` is written from the [`Outcome`], so a
/// result with an error, or a refusal with a result, cannot be made.
///
/// # Examples
///
/// ```
/// use ordy_formats::{NextAction, Outcome, Output};
/// use serde_json::{Map, json};
///
/// let output = Output::new(
///     "ordy describe",
///     Outcome::Result { args: Map::new(), result: json!({ "tree": { "leaves": [], "options": [] } }) },
///     vec![NextAction::new("ordy describe describe", "Describe `describe`.")],
/// );
/// assert_eq!(
///     output.line(),
///     r#"{"format_version":1,"ok":true,"command":"ordy describe","args":{},"result":{"tree":{"leaves":[],"options":[]}},"next_actions":[{"command":"ordy describe describe","description":"Describe `describe`."}]}"#,
/// );
/// assert_eq!(output.exit_class().number(), 0);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    command: String,
    outcome: Outcome,
    next_actions: Vec<NextAction>,
}

impl Output {
    /// Returns the output of `command`, with its outcome and the commands that may follow.
    #[must_use]
    pub fn new(
        command: impl Into<String>,
        outcome: Outcome,
        next_actions: Vec<NextAction>,
    ) -> Self {
        Self {
            command: command.into(),
            outcome,
            next_actions,
        }
    }

    /// Returns the program's name and the path of the leaf that answered, or the words that were read as a path.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// Returns whether the command ran, with the arguments it was given.
    #[must_use]
    pub const fn outcome(&self) -> &Outcome {
        &self.outcome
    }

    /// Returns the commands that may follow.
    #[must_use]
    pub fn next_actions(&self) -> &[NextAction] {
        &self.next_actions
    }

    /// Returns the class that the process exits with: success for a result, and for a refusal the class that its code sets.
    #[must_use]
    pub const fn exit_class(&self) -> ExitClass {
        match &self.outcome {
            Outcome::Result { .. } => ExitClass::Success,
            Outcome::Refusal { refusal, .. } => refusal.code().exit_class(),
        }
    }

    /// Returns the output as a JSON value, its fields in the order of the line.
    #[must_use]
    pub fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(FORMAT_VERSION));
        match &self.outcome {
            Outcome::Result { args, result } => {
                fields.insert("ok".to_owned(), json!(true));
                fields.insert("command".to_owned(), json!(self.command));
                fields.insert("args".to_owned(), Value::Object(args.clone()));
                fields.insert("result".to_owned(), result.clone());
            }
            Outcome::Refusal { args, refusal } => {
                fields.insert("ok".to_owned(), json!(false));
                fields.insert("command".to_owned(), json!(self.command));
                if let Some(args) = args {
                    fields.insert("args".to_owned(), Value::Object(args.clone()));
                }
                let error = json!({
                    "code": refusal.code().name(),
                    "reason": refusal.reason(),
                    "message": refusal.message(),
                    "details": refusal.details(),
                });
                fields.insert("error".to_owned(), error);
                fields.insert("fix".to_owned(), json!(refusal.fix()));
            }
        }
        let next_actions: Vec<Value> = self
            .next_actions
            .iter()
            .map(|next| json!({ "command": next.command, "description": next.description }))
            .collect();
        fields.insert("next_actions".to_owned(), Value::Array(next_actions));
        Value::Object(fields)
    }

    /// Returns how deep the line nests objects and lists, the line's own object counted.
    ///
    /// A line that the program prints nests no deeper than [`DEPTH`](crate::DEPTH), which
    /// the census holds for every leaf; nothing here stops a result made
    /// deeper than that.
    #[must_use]
    pub fn depth(&self) -> usize {
        nesting(&self.value())
    }

    /// Returns the output as its one line, with no line feed: no space between tokens, and no character raw that could end a line for some reader or steer a terminal.
    ///
    /// A refusal's line, with its line feed, holds at most [`LINE`] bytes,
    /// each counted as the line writes it: where it would hold more, the
    /// tail of what `nothing_to_freeze` left out gives way before any text,
    /// down to its first item; then the texts of its `args`, then those of
    /// its details and of its `command` where it names no leaf, each text
    /// that the caller, the tree or the system gave and each that the
    /// program's words quote, then the tail of the files of
    /// `unread_change`, down to the first, then its next actions, each
    /// whole, from the last; the program's own words stay whole (8.4 and
    /// 8.7 to 8.9 of `docs/spec/output.md`).
    #[must_use]
    pub fn line(&self) -> String {
        match &self.outcome {
            Outcome::Result { .. } => self.written(),
            Outcome::Refusal { .. } => self.fitted(),
        }
    }

    /// Returns the output as its one line, every text as it stands.
    fn written(&self) -> String {
        shield(&self.value().to_string())
    }

    /// Returns the line of this refusal within its bound: the first, in the
    /// order of [`Output::line`], that fits of the lines whose texts give way
    /// one step further each time, or the last of them, where only the
    /// program's own words are left whole.
    fn fitted(&self) -> String {
        let fits = |line: &String| line.len() < LINE;
        let line = self.written();
        let Outcome::Refusal { refusal, .. } = &self.outcome else {
            return line;
        };
        if fits(&line) {
            return line;
        }
        let mut output = self.clone();
        while refusal.list_leads() && output.fewer() {
            let line = output.written();
            if fits(&line) {
                return line;
            }
        }
        let Outcome::Refusal { refusal, .. } = &output.outcome else {
            return line;
        };
        let refusal = refusal.clone();
        for step in 1.. {
            output.cut_args(halved(ECHO, step));
            let line = output.written();
            if fits(&line) {
                return line;
            }
            if halved(ECHO, step) == 0 {
                break;
            }
        }
        for step in 1.. {
            output.refused(refusal.given_way(step));
            output.command = self.command_given_way(step);
            let line = output.written();
            if fits(&line) {
                return line;
            }
            if halved(ECHO, step) == 0 && halved(QUOTE, step) == 0 {
                break;
            }
        }
        while output.fewer() {
            let line = output.written();
            if fits(&line) {
                return line;
            }
        }
        while output.next_actions.pop().is_some() {
            let line = output.written();
            if fits(&line) {
                return line;
            }
        }
        output.written()
    }

    /// Returns `command` given way `step` times, as a text of the caller's in the details is: where it names no leaf, as `unknown_command`'s does, the words read as a path, after the program's name, cut to [`ECHO`] characters halved `step` times; and else whole, the program's name and the path of a leaf, or the name alone.
    fn command_given_way(&self, step: u32) -> String {
        let read = match &self.outcome {
            Outcome::Refusal { refusal, .. } if refusal.known() == Some(Reason::UnknownCommand) => {
                self.command.strip_prefix(PROGRAM)
            }
            Outcome::Refusal { .. } | Outcome::Result { .. } => None,
        };
        match read.and_then(|words| words.strip_prefix(' ')) {
            Some(words) => format!("{PROGRAM} {}", cut(words, halved(ECHO, step))),
            None => self.command.clone(),
        }
    }

    /// Puts `refusal` in place of the refusal that this output carries.
    fn refused(&mut self, given: Refusal) {
        if let Outcome::Refusal { refusal, .. } = &mut self.outcome {
            *refusal = given;
        }
    }

    /// Cuts each text of a refusal's `args` to its first `most` characters, as [`cut`] does; a switch's `true` stays.
    fn cut_args(&mut self, most: usize) {
        if let Outcome::Refusal {
            args: Some(args), ..
        } = &mut self.outcome
        {
            for value in args.values_mut() {
                if let Value::String(text) = value {
                    *text = cut(text, most);
                }
            }
        }
    }

    /// Leaves the last name out of the list that a refusal's details hold, and returns whether one was left out.
    fn fewer(&mut self) -> bool {
        match &mut self.outcome {
            Outcome::Refusal { refusal, .. } => match refusal.fewer() {
                Some(fewer) => {
                    *refusal = fewer;
                    true
                }
                None => false,
            },
            Outcome::Result { .. } => false,
        }
    }
}

/// Returns how deep `value` nests objects and lists: none for a value that is neither.
///
/// It walks with a list of its own, so that no depth stops it.
fn nesting(value: &Value) -> usize {
    let mut deepest = 0;
    let mut waiting = vec![(value, 1)];
    while let Some((value, level)) = waiting.pop() {
        match value {
            Value::Array(items) => {
                deepest = deepest.max(level);
                waiting.extend(items.iter().map(|item| (item, level + 1)));
            }
            Value::Object(fields) => {
                deepest = deepest.max(level);
                waiting.extend(fields.values().map(|field| (field, level + 1)));
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    deepest
}
