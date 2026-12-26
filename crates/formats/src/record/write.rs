// SPDX-License-Identifier: MIT OR Apache-2.0
//! The writer of a record: a record as one JSON value, its fields in the page's order, each optional field written only where it is present.

use serde_json::{Map, Value, json};

use crate::profile::used_value;
use crate::{
    Base, Configuration, Counts, DeclarationFinding, Finding, IgnoredPath, Lines, LocalFile, Mode,
    Paid, Place, RECORD_VERSION, Record, RuleChange, RuleChanges, RuleRecord, Shown, Split,
    Undecided,
};

/// Returns `shown`, a bounded part of a record, as a JSON value: `count`, `total`, `truncated`, and its items under `key`, each written by `item`.
pub(crate) fn shown<T>(shown: &Shown<T>, key: &str, item: impl Fn(&T) -> Value) -> Value {
    let mut fields = Map::new();
    fields.insert("count".to_owned(), json!(shown.count()));
    fields.insert("total".to_owned(), json!(shown.total()));
    fields.insert("truncated".to_owned(), json!(shown.truncated()));
    fields.insert(
        key.to_owned(),
        Value::Array(shown.items().iter().map(item).collect()),
    );
    Value::Object(fields)
}

/// Returns `split` as a JSON value: how many are certain, and how many possible.
fn split(split: Split) -> Value {
    json!({ "certain": split.certain, "possible": split.possible })
}

/// Returns `counts` as the three fields that a rule's record carries them under.
fn counts_into(fields: &mut Map<String, Value>, counts: Counts) {
    fields.insert("new".to_owned(), split(counts.new));
    fields.insert("owed".to_owned(), split(counts.owed));
    fields.insert("paid".to_owned(), split(counts.paid));
}

/// Returns `undecided` as a JSON value.
fn undecided(undecided: &Undecided) -> Value {
    json!({
        "total": undecided.total,
        "installed": undecided.installed,
        "caught": undecided.caught,
        "in_a_module": undecided.in_a_module,
        "extension_module": undecided.extension_module,
        "no_module_name": undecided.no_module_name,
        "installers": shown(&undecided.installers, "files", |file| json!(file)),
    })
}

/// Returns `place` as a JSON value: its `file` and its `line`.
fn place(place: &Place) -> Value {
    json!({ "file": place.file, "line": place.line })
}

/// Returns `found`, a finding of the declarations, as a JSON value.
fn declaration(found: &DeclarationFinding) -> Value {
    let mut fields = json!({
        "code": found.code,
        "says": found.says,
        "file": found.declared.file,
        "line": found.declared.line,
        "message": found.message,
        "fix": found.fix,
        "refuses": found.refuses,
    });
    if let (Some(name), Some(fields)) = (&found.name, fields.as_object_mut()) {
        fields.insert("name".to_owned(), json!(name));
    }
    if let (false, Some(fields)) = (found.related.is_empty(), fields.as_object_mut()) {
        let related = found.related.iter().map(|related| {
            json!({
                "code": related.code,
                "file": related.declared.file,
                "line": related.declared.line,
                "message": related.message,
            })
        });
        fields.insert("related".to_owned(), Value::Array(related.collect()));
    }
    fields
}

/// Returns `changes`, a record's `rule_changes`, as a JSON value: a bounded part whose items stand under `changes`, with `unread` where it is `true`.
fn rule_changes(changes: &RuleChanges) -> Value {
    let mut part = shown(&changes.changes, "changes", rule_change);
    if let (true, Some(fields)) = (changes.unread, part.as_object_mut()) {
        fields.insert("unread".to_owned(), json!(true));
    }
    part
}

/// Returns `change`, a rule change, as a JSON value.
fn rule_change(change: &RuleChange) -> Value {
    let mut fields = Map::new();
    fields.insert("says".to_owned(), json!(change.says.name()));
    fields.insert("code".to_owned(), json!(change.code));
    if let Some(name) = &change.name {
        fields.insert("name".to_owned(), json!(name));
    }
    fields.insert("file".to_owned(), json!(change.place.file));
    fields.insert("line".to_owned(), json!(change.place.line));
    fields.insert("message".to_owned(), json!(change.message));
    Value::Object(fields)
}

/// Returns `rule`'s record as a JSON value.
fn rule(rule: &RuleRecord) -> Value {
    let mut fields = Map::new();
    fields.insert("id".to_owned(), json!(rule.id));
    fields.insert("mode".to_owned(), json!(rule.mode.name()));
    if rule.holds_possible {
        fields.insert("possible".to_owned(), json!(Mode::Hold.name()));
    }
    if let Some(declared) = &rule.declared {
        fields.insert("declared".to_owned(), place(declared));
    }
    fields.insert("verdict".to_owned(), json!(rule.verdict.name()));
    if let Some(counts) = rule.counts {
        counts_into(&mut fields, counts);
    }
    if let Some(left) = &rule.undecided {
        fields.insert("undecided".to_owned(), undecided(left));
    }
    if let Some(refused) = &rule.refused {
        fields.insert("refused".to_owned(), json!(refused));
    }
    if let Some(accepted) = rule.accepted {
        let accepted = json!({ "certain": accepted.certain, "possible": accepted.possible });
        fields.insert("accepted".to_owned(), accepted);
    }
    if let Some(masked) = rule.masked {
        fields.insert("masked".to_owned(), json!(masked));
    }
    Value::Object(fields)
}

/// Returns `finding`'s record as a JSON value.
pub(crate) fn finding(finding: &Finding) -> Value {
    let mut fields = Map::new();
    fields.insert("code".to_owned(), json!(finding.code));
    fields.insert("mode".to_owned(), json!(finding.mode.name()));
    if let Some(declared) = &finding.declared {
        fields.insert("declared".to_owned(), place(declared));
    }
    fields.insert("verdict".to_owned(), json!(finding.verdict.name()));
    fields.insert("state".to_owned(), json!(finding.state.name()));
    fields.insert("message".to_owned(), json!(finding.message));
    let mut span = Map::new();
    span.insert("file".to_owned(), json!(finding.span.file));
    if let Some(line) = finding.span.line {
        span.insert("line".to_owned(), json!(line));
    }
    fields.insert("span".to_owned(), Value::Object(span));
    fields.insert(
        "chain".to_owned(),
        Value::Array(finding.chain.iter().map(crate::Hop::value).collect()),
    );
    if let Some(cause) = &finding.cause {
        fields.insert("cause".to_owned(), json!(cause));
    }
    if let Some(why) = &finding.why {
        fields.insert("why".to_owned(), json!(why));
    }
    if let Some(fix) = &finding.fix {
        fields.insert("fix".to_owned(), json!(fix));
    }
    fields.insert("fingerprint".to_owned(), json!(finding.fingerprint));
    if let Some(ignored) = &finding.ignored_path {
        let IgnoredPath { path, file, line } = ignored;
        let ignored = json!({ "path": path, "file": file, "line": line });
        fields.insert("ignored_path".to_owned(), ignored);
    }
    if let Some(accept) = &finding.accept {
        let crate::Accept {
            file,
            line,
            why,
            owner,
        } = accept;
        let accept = json!({ "file": file, "line": line, "why": why, "owner": owner });
        fields.insert("accept".to_owned(), accept);
    }
    Value::Object(fields)
}

/// Returns `base` as a JSON value.
pub(crate) fn base(base: &Base) -> Value {
    json!({
        "asked": base.asked,
        "from": base.from.name(),
        "commits": base.commits,
        "shallow": base.shallow,
    })
}

/// Returns `configuration` as a JSON value: its `file`, its `table` where it is one, and the default rules that it declines, where it declines one.
fn configuration(configuration: &Configuration) -> Value {
    let mut fields = Map::new();
    fields.insert("file".to_owned(), json!(configuration.file));
    if let Some(table) = &configuration.table {
        fields.insert("table".to_owned(), json!(table));
    }
    if !configuration.declined.is_empty() {
        fields.insert("declined".to_owned(), json!(configuration.declined));
    }
    Value::Object(fields)
}

/// Returns `local`, a local file, as a JSON value: its `file`, its `units` where its folder is one's, its `rules` where it declares one, and its `grants`.
fn local_file(local: &LocalFile) -> Value {
    let mut fields = Map::new();
    fields.insert("file".to_owned(), json!(local.file));
    if !local.units.is_empty() {
        fields.insert("units".to_owned(), json!(local.units));
    }
    if !local.rules.is_empty() {
        fields.insert("rules".to_owned(), json!(local.rules));
    }
    fields.insert("grants".to_owned(), json!(local.grants));
    Value::Object(fields)
}

/// Returns `paid` as a JSON value: its code and its fingerprint.
fn paid(paid: &Paid) -> Value {
    json!({ "code": paid.code, "fingerprint": paid.fingerprint })
}

/// Returns `lines` as a JSON value, each part in the shape that a profile gives it.
fn lines(lines: &Lines) -> Value {
    json!({
        "files": {
            "source": lines.files.source,
            "test": lines.files.test,
            "through_links": lines.files.through_links
        },
        "roots": { "used": lines.roots.value("roots", used_value) },
        "imports": {
            "missing": { "statements": lines.missing.statements, "names": lines.missing.names }
        },
        "cycles": lines.cycles.value(),
        "unread": {
            "not_admitted": lines.not_admitted.value(),
            "capped": lines.capped.value(),
            "left_out": { "environments": lines.environments.value() }
        }
    })
}

impl Record {
    /// Returns the record as a JSON value, its fields in the page's order: the `result` of `check`.
    #[must_use]
    pub fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(RECORD_VERSION));
        fields.insert("producer".to_owned(), json!(self.producer));
        fields.insert("commit".to_owned(), json!(self.commit));
        if self.working {
            fields.insert("working".to_owned(), json!(true));
        }
        fields.insert("refuses".to_owned(), json!(self.refuses));
        if let Some(asked) = &self.base {
            fields.insert("base".to_owned(), base(asked));
        }
        if let Some(read) = &self.configuration {
            fields.insert("configuration".to_owned(), configuration(read));
        }

        if !self.declarations.is_empty() || !self.local_files.is_empty() {
            let mut declared = Map::new();
            if !self.declarations.is_empty() {
                let findings = self.declarations.iter().map(declaration).collect();
                declared.insert("findings".to_owned(), Value::Array(findings));
            }
            if !self.local_files.is_empty() {
                let files = self.local_files.iter().map(local_file).collect();
                declared.insert("files".to_owned(), Value::Array(files));
            }
            fields.insert("declarations".to_owned(), Value::Object(declared));
        }
        if let Some(changes) = &self.rule_changes {
            fields.insert("rule_changes".to_owned(), rule_changes(changes));
        }
        fields.insert("rules".to_owned(), shown(&self.rules, "rules", rule));
        let found = shown(&self.findings, "findings", finding);
        fields.insert("findings".to_owned(), found);
        if let Some(owed) = &self.owed {
            fields.insert("owed".to_owned(), shown(owed, "findings", finding));
        }
        if let Some(unaccepted) = self.unaccepted {
            fields.insert("unaccepted".to_owned(), split(unaccepted));
        }
        if let Some(cleared) = &self.paid {
            fields.insert("paid".to_owned(), shown(cleared, "paid", paid));
        }
        if let Some(profiled) = &self.profile {
            fields.insert("profile".to_owned(), lines(profiled));
        }
        if let Some(unresolved) = self.unresolved {
            fields.insert("unresolved".to_owned(), unresolved.value());
        }
        Value::Object(fields)
    }
}
