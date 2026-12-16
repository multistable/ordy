// SPDX-License-Identifier: MIT OR Apache-2.0
//! The translation for Claude Code: what it gives a hook on standard input,
//! read into an [`Event`] ([`read`]), and a [`Reply`] spelled as the one JSON
//! object it reads from a hook's standard output ([`spell`]).
//!
//! | Its event | What is read of it | How a reply is spelled |
//! |---|---|---|
//! | `Stop` | `stop_hook_active` | findings: `decision` of `block`, with them as `reason`; `verify` did not run, or a branch is asked to commit or to ship: `additionalContext` of `hookSpecificOutput` |
//! | `PreToolUse` of `Bash` | `command` of `tool_input` | refused: `permissionDecision` of `deny` in `hookSpecificOutput`, with `permissionDecisionReason` |
//! | `PreToolUse` of `Edit`, `Write` and `NotebookEdit` | `file_path` or `notebook_path` of `tool_input`, and `permission_mode` | the same |
//! | `SessionStart` | nothing | `additionalContext` of `hookSpecificOutput` |
//!
//! A reply of nothing is no output at all. The program exits 0 with every
//! reply: the object alone carries the decision.
//!
//! A session is unattended when its `permission_mode` is `dontAsk` or
//! `bypassPermissions`, the two modes in which the harness shows no prompt,
//! or a mode that is none of the six it has, or none. Under `default` and
//! `plan` a write is put to a person. Under `acceptEdits` and `auto` it is
//! not, and the session counts as attended all the same: those are the
//! modes in which an agent ordinarily works, and what holds a file that
//! judges a change there is the merge, which waits for one whole read and a
//! read of its head, but for a file of `tools/xtask/`, which
//! `GOVERNANCE.md` lets merge as any other change until the tool is
//! complete. So under those two modes a write to such a file is not refused
//! by this guard.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::context::text_at;
use crate::hook::Kind;
use crate::hook::event::{Event, Reply, Session, Turn};
use crate::json;

/// The `permission_mode` values under which the session counts as attended:
/// the two under which a write is put to a person, and the two under which
/// an agent ordinarily works.
pub const ATTENDED: [&str; 4] = ["default", "plan", "acceptEdits", "auto"];

/// Reads the input of the hook of `kind` into the tool's own event.
///
/// # Errors
///
/// Returns what the input lacks, as a clause, when it is not the event that
/// the hook of `kind` is given.
pub fn read(kind: Kind, input: &str) -> Result<Event, String> {
    let value: Value = json::read(input)?;
    let expected = match kind {
        Kind::Stop => "Stop",
        Kind::Shell | Kind::Edit => "PreToolUse",
        Kind::Start => "SessionStart",
    };
    let name = text_at(&value, "hook_event_name").map_err(|why| format!("it holds {why}"))?;
    if name != expected {
        return Err(format!(
            "it is the event `{name}`, and this hook reads `{expected}`"
        ));
    }
    let input_of = |key: &str| {
        value
            .get("tool_input")
            .and_then(|input| input.get(key))
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    match kind {
        Kind::Stop => value
            .get("stop_hook_active")
            .and_then(Value::as_bool)
            .map(|again| Event::Stop {
                turn: if again { Turn::Continued } else { Turn::First },
            })
            .ok_or_else(|| "it holds no `stop_hook_active`".to_owned()),
        Kind::Shell => input_of("command")
            .map(|command| Event::Shell { command })
            .ok_or_else(|| "it holds no `command` in `tool_input`".to_owned()),
        Kind::Edit => input_of("file_path")
            .or_else(|| input_of("notebook_path"))
            .map(|path| Event::Edit {
                path,
                session: session(value.get("permission_mode").and_then(Value::as_str)),
            })
            .ok_or_else(|| "it holds no `file_path` in `tool_input`".to_owned()),
        Kind::Start => Ok(Event::Start),
    }
}

/// Returns whether the session counts as attended under `mode`.
fn session(mode: Option<&str>) -> Session {
    if mode.is_some_and(|mode| ATTENDED.contains(&mode)) {
        Session::Attended
    } else {
        Session::Unattended
    }
}

/// Returns the reply as the JSON object that the harness reads, on one line,
/// or `None` for a reply of nothing.
#[must_use]
pub fn spell(reply: &Reply) -> Option<String> {
    let specific = |event: &str, fields: &[(&str, &str)]| {
        let mut object = BTreeMap::from([("hookEventName", json!(event))]);
        object.extend(fields.iter().map(|(name, text)| (*name, json!(text))));
        object_of(BTreeMap::from([("hookSpecificOutput", object_of(object))]))
    };
    let spelled = match reply {
        Reply::Silent => return None,
        Reply::Findings(text) => object_of(BTreeMap::from([
            ("decision", json!("block")),
            ("reason", json!(text)),
        ])),
        Reply::Unjudged(text) | Reply::Asked(text) => {
            specific("Stop", &[("additionalContext", text)])
        }
        Reply::Refused(text) => specific(
            "PreToolUse",
            &[
                ("permissionDecision", "deny"),
                ("permissionDecisionReason", text),
            ],
        ),
        Reply::Rules(text) => specific("SessionStart", &[("additionalContext", text)]),
    };
    Some(spelled.to_string())
}

/// Returns a JSON object whose fields are written sorted by name, whatever
/// order `serde_json`'s own map keeps.
fn object_of(fields: BTreeMap<&str, Value>) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::{ATTENDED, read, session, spell};
    use crate::hook::Kind;
    use crate::hook::event::{Event, Reply, Session};

    /// Each reply is spelled as the one object that its event reads.
    ///
    /// Scenario: each of the six replies, with a text that holds a quote, a
    /// line feed and a backslash.
    ///
    /// Expected behavior:
    /// - nothing is spelled for a reply of nothing;
    /// - findings block the stop, with the text as the reason;
    /// - a run that did not happen is context for the event `Stop`, and so
    ///   is what a branch is asked;
    /// - a refusal denies the call of the event `PreToolUse`;
    /// - rules are context for the event `SessionStart`;
    /// - the text is escaped as JSON, on one line.
    #[test]
    fn each_reply_is_spelled_as_the_object_its_event_reads() {
        let text = "a \"b\"\nc\\d".to_owned();

        assert_eq!(spell(&Reply::Silent), None);
        assert_eq!(
            spell(&Reply::Findings(text.clone())).as_deref(),
            Some(r#"{"decision":"block","reason":"a \"b\"\nc\\d"}"#)
        );
        assert_eq!(
            spell(&Reply::Unjudged(text.clone())).as_deref(),
            Some(
                r#"{"hookSpecificOutput":{"additionalContext":"a \"b\"\nc\\d","hookEventName":"Stop"}}"#
            )
        );
        assert_eq!(
            spell(&Reply::Asked(text.clone())).as_deref(),
            Some(
                r#"{"hookSpecificOutput":{"additionalContext":"a \"b\"\nc\\d","hookEventName":"Stop"}}"#
            )
        );
        assert_eq!(
            spell(&Reply::Refused(text.clone())).as_deref(),
            Some(
                r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"a \"b\"\nc\\d"}}"#
            )
        );
        assert_eq!(
            spell(&Reply::Rules(text)).as_deref(),
            Some(
                r#"{"hookSpecificOutput":{"additionalContext":"a \"b\"\nc\\d","hookEventName":"SessionStart"}}"#
            )
        );
    }

    /// A session is attended under four modes, and unattended under the
    /// rest.
    ///
    /// Scenario: each of the six modes the harness has, a mode it does not
    /// have, and no mode.
    ///
    /// Expected behavior:
    /// - the list of attended modes holds the four written here;
    /// - `default`, `plan`, `acceptEdits` and `auto` are attended;
    /// - `dontAsk` and `bypassPermissions` are unattended;
    /// - so are a mode of another name and no mode at all.
    #[test]
    fn a_session_is_attended_under_four_modes_and_unattended_under_the_rest() {
        assert_eq!(ATTENDED, ["default", "plan", "acceptEdits", "auto"]);
        for mode in ATTENDED {
            assert_eq!(session(Some(mode)), Session::Attended, "{mode}");
        }
        assert_eq!(session(Some("dontAsk")), Session::Unattended);
        assert_eq!(session(Some("bypassPermissions")), Session::Unattended);
        assert_eq!(session(Some("manual")), Session::Unattended);
        assert_eq!(session(None), Session::Unattended);
    }

    /// An input that is not the hook's own event is refused, with what it
    /// lacks.
    ///
    /// Scenario: text that is no JSON; a `Stop` given to the hook of a shell
    /// command; a `Stop` without its flag; a `PreToolUse` without a command;
    /// an edit without a path; an object with no event's name.
    ///
    /// Expected behavior:
    /// - each is an error whose clause names what is missing;
    /// - a notebook's path is read where there is no file's path.
    #[test]
    fn an_input_that_is_not_the_hooks_own_event_is_refused() {
        let stop = r#"{"hook_event_name":"Stop","stop_hook_active":false}"#;

        assert!(read(Kind::Stop, "not json").is_err_and(|why| why.starts_with("it is not JSON (")));
        assert_eq!(
            read(Kind::Shell, stop),
            Err("it is the event `Stop`, and this hook reads `PreToolUse`".to_owned())
        );
        assert_eq!(
            read(Kind::Stop, r#"{"hook_event_name":"Stop"}"#),
            Err("it holds no `stop_hook_active`".to_owned())
        );
        assert_eq!(
            read(
                Kind::Shell,
                r#"{"hook_event_name":"PreToolUse","tool_input":{}}"#
            ),
            Err("it holds no `command` in `tool_input`".to_owned())
        );
        assert_eq!(
            read(
                Kind::Edit,
                r#"{"hook_event_name":"PreToolUse","tool_input":{}}"#
            ),
            Err("it holds no `file_path` in `tool_input`".to_owned())
        );
        assert_eq!(
            read(Kind::Start, "{}"),
            Err("it holds no `hook_event_name`".to_owned())
        );
        assert_eq!(
            read(
                Kind::Edit,
                r#"{"hook_event_name":"PreToolUse","permission_mode":"auto","tool_input":{"notebook_path":"/r/a.ipynb"}}"#
            ),
            Ok(Event::Edit {
                path: "/r/a.ipynb".to_owned(),
                session: Session::Attended
            })
        );
    }
}
