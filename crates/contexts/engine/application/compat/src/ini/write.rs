// SPDX-License-Identifier: MIT OR Apache-2.0
//! An INI file written so that `read.rs` reads it back as written: each section opened by its name, under the comment lines above it; each key with its value on its line, or carried on by indented lines, each under the comment lines above it; and each `%` written twice, so that no interpolation reads it.

/// A section to write: its name, the comment lines above it, and its keys
/// in their order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Section {
    /// Its name, between the brackets.
    pub(crate) name: String,
    /// The comment lines directly above it.
    pub(crate) above: Vec<String>,
    /// Its keys, each with its value.
    pub(crate) keys: Vec<(String, Text)>,
}

/// A key's value to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Text {
    /// A text, on the key's line; each line of it after its first carried
    /// on below.
    One(String),
    /// Lines carried on below the key, each with the comment lines above
    /// it: a list.
    Lines(Vec<(Vec<String>, String)>),
}

/// The indent of a line that carries a value on.
const INDENT: &str = "    ";

/// Returns `text` with each `%` written twice, as `BasicInterpolation`
/// reads one `%`.
fn escaped(text: &str) -> String {
    text.replace('%', "%%")
}

/// Adds to `lines` each of `comments` as a comment, indented by `indent`:
/// its first line after `# `, and each line after it after `#   `, which the
/// reading keeps with its white space, as one that carries a comment on.
fn commented(lines: &mut Vec<String>, comments: &[String], indent: &str) {
    for comment in comments {
        for (at, line) in comment.lines().enumerate() {
            let sign = if at == 0 { "# " } else { "#   " };
            lines.push(
                format!("{indent}{sign}{}", line.trim())
                    .trim_end()
                    .to_owned(),
            );
        }
    }
}

/// Returns `sections` written as one INI file, a blank line between two
/// sections, ending with a line break.
pub(crate) fn written(sections: &[Section]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for section in sections {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        commented(&mut lines, &section.above, "");
        lines.push(format!("[{}]", section.name));
        for (key, value) in &section.keys {
            match value {
                Text::One(text) => {
                    let mut each = text.lines();
                    let first = each.next().unwrap_or_default();
                    lines.push(format!("{key} = {}", escaped(first)).trim_end().to_owned());
                    lines.extend(each.map(|line| format!("{INDENT}{}", escaped(line))));
                }
                Text::Lines(items) => {
                    lines.push(format!("{key} ="));
                    for (comments, item) in items {
                        commented(&mut lines, comments, INDENT);
                        lines.push(format!("{INDENT}{}", escaped(item)));
                    }
                }
            }
        }
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}
