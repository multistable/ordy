// SPDX-License-Identifier: MIT OR Apache-2.0
//! A value of the line laid out field by field, as indented lines of `key: value`.

use formats::plain;
use serde_json::Value;

/// How many spaces one level of nesting adds.
const STEP: usize = 2;

/// Returns `value`, which holds nothing nested, as the text a line of the rendering shows, or `None` when it holds something.
fn inline(value: &Value) -> Option<String> {
    match value {
        Value::Null => Some("null".to_owned()),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) => Some(plain(text)),
        Value::Array(items) if items.is_empty() => Some("none".to_owned()),
        Value::Object(fields) if fields.is_empty() => Some("none".to_owned()),
        Value::Array(_) | Value::Object(_) => None,
    }
}

/// Writes `value` to `text` under `label`, at `depth` spaces: on the label's own line when it holds nothing nested, and else on the lines below it, one level in.
pub(super) fn put(text: &mut String, label: &str, value: &Value, depth: usize) {
    let margin = " ".repeat(depth);
    text.push_str(&margin);
    text.push_str(label);
    if let Some(shown) = inline(value) {
        text.push(' ');
        text.push_str(&shown);
        text.push('\n');
        return;
    }
    text.push('\n');
    match value {
        Value::Object(fields) => {
            for (key, field) in fields {
                put(text, &format!("{}:", plain(key)), field, depth + STEP);
            }
        }
        Value::Array(items) => {
            for item in items {
                put(text, "-", item, depth + STEP);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}
