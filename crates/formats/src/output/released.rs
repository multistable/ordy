// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges one output against the schemas that a release published: whether
//! a line that the program prints today still reads under them, which a
//! change to its own schemas cannot tell, since a writer that leaves its
//! schema leaves it in no file that a change judges.
//!
//! A line is judged against the release's schema of an output of the
//! version that it states, and the result of a command that answered
//! against the release's schema of the format that the command's leaf names
//! for it: its `$id`, or that of each of its alternatives, the one whose
//! version the result states where it states one. A schema is the format
//! that its `$id` names, as [`crate::published`] reads a folder. A format
//! that the release does not publish, as one whose version has moved since
//! or one new since, is judged against nothing: a new version is not the
//! older reader's, so it is no break.

use serde_json::Value;

use crate::FORMAT_VERSION;
use crate::output::published::format_of;

/// Names what one part of an output, its line or its result, is against
/// the schemas of a release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Released {
    /// It meets the release's schema of its format.
    Meets {
        /// The format, as its schema's `$id` names it.
        format: String,
    },
    /// It does not.
    Leaves {
        /// The format, as its schema's `$id` names it.
        format: String,
        /// Why not, as the validator says it.
        why: String,
    },
    /// The release publishes no schema of its format, and it is judged
    /// against nothing.
    Unjudged {
        /// The format, or each of the formats, that it could be.
        format: String,
    },
}

/// Returns what `line`, one output, is against `release`, each schema of
/// the release given with the name of its file: first the line, against the
/// schema of an output of the version that it states, then, where the
/// command answered and its leaf gives its result the schema `declared`,
/// the result. `meets` says whether an instance meets a schema, and why not;
/// the reason given for a result names it first, as it lies in the line.
#[must_use]
pub fn released(
    line: &Value,
    declared: Option<&Value>,
    release: &[(String, Value)],
    meets: &dyn Fn(&Value, &Value) -> Result<(), String>,
) -> Vec<Released> {
    let version = line
        .get("format_version")
        .and_then(Value::as_u64)
        .unwrap_or(u64::from(FORMAT_VERSION));
    let mut judged = vec![against(
        line,
        &[format!("output.v{version}")],
        release,
        meets,
    )];
    let result = line
        .get("result")
        .filter(|_| line.get("ok") == Some(&Value::Bool(true)));
    if let (Some(result), Some(declared)) = (result, declared) {
        let named = formats(declared);
        let stated = result.get("format_version").and_then(Value::as_u64);
        let chosen: Vec<String> = match stated {
            Some(version) => named
                .into_iter()
                .filter(|format| format.ends_with(&format!(".v{version}")))
                .collect(),
            None => named,
        };
        let within = |schema: &Value, instance: &Value| {
            meets(schema, instance).map_err(|why| format!("in `result`, {why}"))
        };
        judged.push(against(result, &chosen, release, &within));
    }
    judged
}

/// Returns the formats that a leaf's schema of its result names: its own
/// `$id`, else that of each of its alternatives, under `anyOf` or `oneOf`.
fn formats(declared: &Value) -> Vec<String> {
    if let Some(format) = declared.get("$id").and_then(Value::as_str) {
        return vec![format.to_owned()];
    }
    ["anyOf", "oneOf"]
        .into_iter()
        .filter_map(|key| declared.get(key).and_then(Value::as_array))
        .flatten()
        .filter_map(|alternative| alternative.get("$id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

/// Returns what `instance` is against the release's schema of each of
/// `formats`: it meets one where it meets any that the release publishes;
/// it is judged against nothing where the release publishes none of them.
fn against(
    instance: &Value,
    formats: &[String],
    release: &[(String, Value)],
    meets: &dyn Fn(&Value, &Value) -> Result<(), String>,
) -> Released {
    let published: Vec<(&str, &Value)> = release
        .iter()
        .map(|(name, schema)| (format_of(name, schema), schema))
        .filter(|(format, _)| formats.iter().any(|wanted| wanted == format))
        .collect();
    let mut left = None;
    for (format, schema) in &published {
        match meets(schema, instance) {
            Ok(()) => {
                return Released::Meets {
                    format: (*format).to_owned(),
                };
            }
            Err(why) => {
                left.get_or_insert(Released::Leaves {
                    format: (*format).to_owned(),
                    why,
                });
            }
        }
    }
    left.unwrap_or_else(|| Released::Unjudged {
        format: if formats.is_empty() {
            "none that its leaf names".to_owned()
        } else {
            formats.join(" or ")
        },
    })
}
