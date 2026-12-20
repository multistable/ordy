// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads `known.toml`: a table for each lint, an entry for each key, and
//! the reason beside it; and says which lints the list may hold, and which
//! stage judges each.
//!
//! A key survives an edit elsewhere in its file, so it holds no line number.
//! For a lint of sizes the key is the finding's path, of which there is one
//! finding at most, and the entry also holds the size that the list admits.
//! For any other lint the key would be the finding's path, `: `, and the
//! text of the line it points at, trimmed; no such lint may be listed today.
//!
//! A lint may be listed only when a stage of `verify` produces it and can
//! find its entry stale, which is a [`Producer`] of the roster that the list
//! is read with: an entry that no run could judge would never leave the list.
//! A table of any other lint is a fault, and none of its entries is read: an
//! entry that can never stand needs one finding. A few lints may never be listed at
//! all ([`NEVER`]).

use std::fmt::Write;
use std::path::Path;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::stages::quoted;
use crate::system::System;

/// The list's path, from the repository's root.
pub const PATH: &str = "known.toml";

/// The id of a fault of the list itself: a file that cannot be read, a table
/// it may not hold, an entry of the wrong form, an entry whose finding is
/// gone.
pub const OWN: &str = "known";

/// Names what a stage covers when it runs, so that an entry outside it is not
/// judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Covers {
    /// The crates that the change affects.
    Crates,
    /// The whole workspace, whenever it runs.
    Workspace,
}

/// Holds a stage whose findings the list may hold, and the lints it produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Producer {
    /// The stage's name, as its note shows it.
    pub stage: &'static str,
    /// The lints it produces that the list may hold.
    pub lints: &'static [&'static str],
    /// Those of `lints` whose entries hold a size.
    pub sized: &'static [&'static str],
    /// What it covers when it runs.
    pub covers: Covers,
}

/// The stages of `verify` whose findings the list may hold: the sizes
/// alone, and of their lints the two that state a size, a file past its
/// lines (`STRUCT-001`) and a folder past its files (`STRUCT-006`). A name,
/// a folder that holds its `mod.rs` alone, a missing inheritance, a slow
/// test, a tracked file that git ignores and a tracked path with a part
/// that opens with `-` are mended and never listed. A stage enters this
/// roster in the change that wraps it with
/// [`crate::known::listed::listed`] in `crate::stages::standard`.
pub const PRODUCERS: [Producer; 1] = [Producer {
    stage: "sizes",
    lints: &["STRUCT-001", "STRUCT-006"],
    sized: &["STRUCT-001", "STRUCT-006"],
    covers: Covers::Crates,
}];

/// The lints that a stage of `verify` produces and that the list may not
/// hold, since what each finds is mended and never tolerated: the lint, and
/// the stage that produces it, one row for each where two do.
pub const MENDED: [(&str, &str); 11] = [
    ("NAME-004", "sizes"),
    ("STRUCT-009", "sizes"),
    ("LINTS-001", "inheritance"),
    ("TEST-027", "nextest"),
    ("TEST-027", "pytest"),
    ("TEST-017", "source"),
    ("TEST-005", "source"),
    ("UNSAFE-001", "source"),
    ("LINTS-002", "source"),
    ("TREE-001", "tracked"),
    ("TREE-002", "tracked"),
];

/// The lints the list may never hold, whatever stage produces them: what
/// happened, and what to do instead.
pub const NEVER: [(&str, &str, &str); 3] = [
    (
        "KNOWN-001",
        "`KNOWN-001` guards this list, so an entry of it would admit the growth it refuses.",
        "Remove the table, and answer `KNOWN-001` with a `Known-Finding` trailer that names the entry.",
    ),
    (
        "TEST-016",
        "`TEST-016` guards the tests, and a commit answers it, never this list.",
        "Remove the table, and answer `TEST-016` with a `Test-Change` trailer that names the test.",
    ),
    (
        OWN,
        "`known` is a fault of this list itself.",
        "Remove the table, and correct the fault that `verify` reports.",
    ),
];

/// Returns the stage of `roster` named `stage`.
#[must_use]
pub fn producer(roster: &[Producer], stage: &str) -> Option<Producer> {
    roster
        .iter()
        .find(|producer| producer.stage == stage)
        .copied()
}

/// Returns the stage of `roster` that produces `lint`, when the list may
/// hold it.
#[must_use]
pub fn producer_of(roster: &[Producer], lint: &str) -> Option<Producer> {
    let never = NEVER.iter().any(|(refused, _, _)| *refused == lint);
    roster
        .iter()
        .find(|producer| !never && producer.lints.contains(&lint))
        .copied()
}

/// Names the form of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// `"<path>" = { size = <n>, reason = "…" }`, the row of a lint of sizes.
    Sized,
    /// `"<path>: <the line>" = "<reason>"`, the row of any other lint.
    Keyed,
}

/// Holds one row of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The lint, the row's table.
    pub lint: String,
    /// The key, as the row spells it.
    pub key: String,
    /// The size the row admits, for a lint of sizes.
    pub size: Option<u64>,
    /// Why the finding stays.
    pub reason: String,
    /// The row's line in the list.
    pub line: u32,
}

impl Entry {
    /// Returns the entry's name, as a `Known-Finding` trailer opens with it:
    /// the lint, a space, and the key in TOML's quotes, whose closing quote
    /// ends it, so that one name never names two entries.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.lint, quoted_key(&self.key))
    }

    /// Returns the path that the key names.
    #[must_use]
    pub fn path(&self) -> &str {
        if self.size.is_some() {
            return &self.key;
        }
        self.key
            .split_once(": ")
            .map_or(self.key.as_str(), |(path, _)| path)
    }
}

/// Holds the list: its entries, and a finding for each fault.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    /// Every entry that reads, in the file's order.
    pub entries: Vec<Entry>,
    /// A `[known]` finding for each fault, in the file's order.
    pub faults: Vec<Finding>,
}

/// Reads the list of the repository at `root`, with the stages of `roster`
/// as those whose findings it may hold. A repository without the file lists
/// nothing.
#[must_use]
pub fn load(system: &dyn System, root: &Path, roster: &[Producer]) -> List {
    let path = root.join(PATH);
    if !system.list(root).contains(&path) {
        return List::default();
    }
    match system.read(&path) {
        Ok(text) => read(&text, roster),
        Err(why) => List {
            entries: Vec::new(),
            faults: vec![fault(
                1,
                &format!("The list cannot be read: {why}"),
                "Make `known.toml` readable, and run `cargo xtask verify` again.",
            )],
        },
    }
}

/// Reads the list from its text, with the stages of `roster` as those whose
/// findings it may hold.
#[must_use]
pub fn read(text: &str, roster: &[Producer]) -> List {
    let mut found = List::default();
    let document = match DeTable::parse(text) {
        Ok(document) => document,
        Err(error) => {
            let at = error.span().map_or(0, |span| span.start);
            found.faults.push(fault(
                line_at(text, at),
                &format!(
                    "The file is not TOML that can be read: {}",
                    error.message().trim()
                ),
                "Correct the TOML at this line.",
            ));
            return found;
        }
    };
    for (lint, rows) in document.get_ref() {
        let header = line_at(text, lint.span().start);
        let lint = lint.get_ref().to_string();
        let DeValue::Table(rows) = rows.get_ref() else {
            found.faults.push(fault(
                header,
                &format!("`{lint}` is not a table of a lint's entries."),
                "Write it as `[<lint>]`, with one row for each key.",
            ));
            continue;
        };
        if let Some((_, message, fix)) = NEVER.iter().find(|(never, _, _)| *never == lint) {
            found.faults.push(fault(header, message, fix));
            continue;
        }
        let Some(producer) = producer_of(roster, &lint) else {
            found.faults.push(unproduced(&lint, header, roster));
            continue;
        };
        let form = if producer.sized.contains(&lint.as_str()) {
            Form::Sized
        } else {
            Form::Keyed
        };
        for (key, value) in rows {
            match entry(&lint, key, value, text, form) {
                Ok(entry) => found.entries.push(entry),
                Err(refused) => found.faults.push(refused),
            }
        }
    }
    // The parser holds a table by its keys, not by its lines.
    found.entries.sort_by_key(|entry| entry.line);
    found.faults.sort_by_key(|fault| fault.line);
    found
}

/// The finding for a table of a lint that the list may not hold with
/// `roster`: one that a stage produces and whose findings are mended, or
/// one that no stage that judges the list produces.
fn unproduced(lint: &str, header: u32, roster: &[Producer]) -> Finding {
    let lints: Vec<&str> = roster
        .iter()
        .flat_map(|producer| producer.lints.iter().copied())
        .collect();
    let holds = if lints.is_empty() {
        "The list may hold no lint.".to_owned()
    } else {
        format!("The list holds {} alone.", quoted(&lints))
    };
    let stages: Vec<&str> = MENDED
        .iter()
        .filter(|(mended, _)| *mended == lint)
        .map(|(_, stage)| *stage)
        .collect();
    if !stages.is_empty() {
        let produced = if stages.len() == 1 {
            format!("The stage {} produces", quoted(&stages))
        } else {
            format!("The stages {} produce", quoted(&stages))
        };
        return fault(
            header,
            &format!(
                "{produced} `{lint}`, and what it finds is mended and never tolerated, so the list may not hold it. {holds}"
            ),
            &format!("Remove the table, and mend what `{lint}` reports."),
        );
    }
    fault(
        header,
        &format!(
            "No stage that judges this list produces `{lint}`, so an entry of it could never be found stale, and the list would not shrink. {holds}"
        ),
        "Remove the table. Suppress a lint of the compiler, Clippy or rustdoc where it fires, with `#[expect(<lint>, reason = \"…\")]`, and fix any other finding.",
    )
}

/// Reads one row of the table of `lint`, in `form`.
fn entry(
    lint: &str,
    key: &Spanned<std::borrow::Cow<'_, str>>,
    value: &Spanned<DeValue<'_>>,
    text: &str,
    form: Form,
) -> Result<Entry, Finding> {
    let row = line_at(text, key.span().start);
    let key = key.get_ref().to_string();
    let named = format!("{lint} {}", quoted_key(&key));
    let (size, reason) = if form == Form::Sized {
        sized(value.get_ref()).ok_or_else(|| {
            fault(
                row,
                &format!("The entry `{named}` is not `{{ size = <n>, reason = \"…\" }}`, the form of a lint of sizes."),
                "Write it as `\"<path>\" = { size = <n>, reason = \"…\" }`, with the size that the finding reports and why it stays.",
            )
        })?
    } else {
        let reason = value.get_ref().as_str().ok_or_else(|| {
            fault(
                row,
                &format!("The entry `{named}` is not a reason in quotes."),
                "Write it as `\"<path>: <the line>\" = \"…\"`, with why the finding stays.",
            )
        })?;
        if !key
            .split_once(": ")
            .is_some_and(|(path, text)| !path.is_empty() && !text.is_empty())
        {
            return Err(fault(
                row,
                &format!("The key `{named}` names no line of a file."),
                "Write the key as the finding's path, `: `, and the text of the line it points at, trimmed.",
            ));
        }
        (None, reason.to_owned())
    };
    if reason.trim().is_empty() {
        return Err(fault(
            row,
            &format!("The entry `{named}` gives no reason."),
            "Write why the finding stays, beside its key.",
        ));
    }
    Ok(Entry {
        lint: lint.to_owned(),
        key,
        size,
        reason,
        line: row,
    })
}

/// The size and the reason of a row of a lint of sizes, when it has both and
/// nothing else.
fn sized(value: &DeValue<'_>) -> Option<(Option<u64>, String)> {
    let DeValue::Table(row) = value else {
        return None;
    };
    let size = row.get("size")?.get_ref().as_integer()?;
    let size = u64::from_str_radix(size.as_str(), size.radix()).ok()?;
    let reason = row.get("reason")?.get_ref().as_str()?.to_owned();
    (row.len() == 2 && size > 0).then_some((Some(size), reason))
}

/// Returns `key` in TOML's basic quotes, as `known.toml` may spell it.
/// Every white-space character is written as its escape but a plain space
/// that follows none, so that the quoted key holds no white space but single
/// plain spaces, and is printed whole wherever white space is folded.
#[must_use]
pub fn quoted_key(key: &str) -> String {
    let mut out = String::from("\"");
    for character in key.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            ' ' if out.ends_with(' ') || out.ends_with("\\u0020") => out.push_str("\\u0020"),
            other if other != ' ' && (other.is_control() || other.is_whitespace()) => {
                // Writing to a `String` cannot fail.
                write!(out, "\\u{:04X}", u32::from(other)).ok();
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Returns a `[known]` finding at `line` of the list.
#[must_use]
pub fn fault(line: u32, message: &str, fix: &str) -> Finding {
    Finding::new(OWN, PATH, line, message, fix)
}

/// The line, counted from 1, that holds byte `at` of `text`.
fn line_at(text: &str, at: usize) -> u32 {
    let count = text.get(..at).unwrap_or(text).split('\n').count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
