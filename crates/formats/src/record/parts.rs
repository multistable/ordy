// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of the parts that a check writes in a record: the base, the configuration, where a rule is declared, a finding of the declarations, a rule's counts and what it left undecided, a bounded part, and the head's profile in a few lines.

use serde_json::{Map, Value};

use super::read::{optional, refuse, text};
use crate::profile::{bounded, count, cycles, listed, object, used_root};
use crate::{
    Altered, Base, BaseFrom, Configuration, Counts, DeclarationFinding, Files, Lines, LocalFile,
    Missing, Paid, Place, RecordError, Related, RuleChange, RuleChanges, Shown, Split, Undecided,
};

/// What a bounded part of a record must hold, said once for each.
const SHOWN_PART: &str = "`count`, how many items it names; `total`, how many there are, never fewer; `truncated`, whether `total` is more than `count`; and the items";

/// What the head's profile in a few lines must hold.
const LINES: &str = "the head's profile in a few lines: `files`, `roots.used`, `imports.missing`, `cycles`, and `unread`'s `not_admitted`, `capped` and `left_out.environments`, each as a profile holds it";

/// Returns the whole number at `key` of `fields`, which is not negative.
fn whole(fields: &Map<String, Value>, key: &str, field: &'static str) -> Result<u64, RecordError> {
    fields
        .get(key)
        .and_then(Value::as_u64)
        .ok_or(refuse(field, "a whole number that is not negative"))
}

/// Returns the bounded part `part`, whose items stand under `key`, each read by `item`.
pub(super) fn shown<T>(
    part: &Value,
    key: &str,
    field: &'static str,
    item: impl Fn(&Value) -> Result<T, RecordError>,
) -> Result<Shown<T>, RecordError> {
    let refused = || refuse(field, SHOWN_PART);
    let fields = part.as_object().ok_or_else(refused)?;
    let items = fields
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(refused)?
        .iter()
        .map(item)
        .collect::<Result<Vec<T>, RecordError>>()?;
    let truncated = fields
        .get("truncated")
        .and_then(Value::as_bool)
        .ok_or_else(refused)?;
    let number = |key: &str| fields.get(key).and_then(Value::as_u64).ok_or_else(refused);
    Shown::read(number("count")?, number("total")?, items)
        .filter(|shown| shown.truncated() == truncated)
        .ok_or_else(refused)
}

/// Returns the base that `part` states, or the field that is not as the
/// page gives it, by its path, with what the page gives there: a run's
/// record and a decision's record read a base alike.
pub(crate) fn base_of(part: &Value) -> Result<Base, (&'static str, &'static str)> {
    const COMMITS: (&str, &str) = ("base.commits", "a list of one text or more");
    let fields = part.as_object().ok_or(("base", "an object"))?;
    let said = |key: &str, field: &'static str| match fields.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
        Some(_) | None => Err((field, "a text that is not empty")),
    };
    let from = said("from", "base.from")?;
    let commits = fields
        .get("commits")
        .and_then(Value::as_array)
        .filter(|commits| !commits.is_empty())
        .ok_or(COMMITS)?
        .iter()
        .map(|commit| {
            commit
                .as_str()
                .filter(|commit| !commit.is_empty())
                .map(str::to_owned)
                .ok_or(COMMITS)
        })
        .collect::<Result<Vec<String>, _>>()?;
    Ok(Base {
        asked: said("asked", "base.asked")?,
        from: BaseFrom::named(&from).ok_or(("base.from", "`option` or `default`"))?,
        commits,
        shallow: fields
            .get("shallow")
            .and_then(Value::as_bool)
            .ok_or(("base.shallow", "`true` or `false`"))?,
    })
}

/// Returns the base that `part` states.
pub(super) fn base(part: &Value) -> Result<Base, RecordError> {
    base_of(part).map_err(|(field, expected)| refuse(field, expected))
}

/// Returns the configuration that `part` states.
pub(super) fn configuration(part: &Value) -> Result<Configuration, RecordError> {
    let fields = part
        .as_object()
        .ok_or(refuse("configuration", "an object"))?;
    let table = match fields.get("table") {
        None => None,
        Some(_) => Some(text(fields, "table", "configuration.table")?),
    };
    let refused = || {
        refuse(
            "configuration.declined",
            "a list of one text or more, or absent",
        )
    };
    let declined = match fields.get("declined") {
        None => Vec::new(),
        Some(Value::Array(ids)) if !ids.is_empty() => ids
            .iter()
            .map(|id| {
                let id = id.as_str().filter(|id| !id.is_empty());
                id.map(str::to_owned).ok_or_else(refused)
            })
            .collect::<Result<Vec<String>, RecordError>>()?,
        Some(_) => return Err(refused()),
    };
    Ok(Configuration {
        file: text(fields, "file", "configuration.file")?,
        table,
        declined,
    })
}

/// Returns the local files that `part` states, in the order of their paths: a list of one object or more, each with `file`, a text, `units`, a list of one text or more, where it holds one, `rules`, a list of one text or more, where it holds one, and `grants`, a whole number.
pub(super) fn local_files(part: &Value) -> Result<Vec<LocalFile>, RecordError> {
    const FIELD: &str = "declarations.files";
    let refused = || {
        refuse(
            FIELD,
            "a list of one object or more, each with `file`, `units` where it has one, `rules` where it declares one, and `grants`, or absent",
        )
    };
    let texts = |fields: &Map<String, Value>, key: &str| match fields.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) if !items.is_empty() => items
            .iter()
            .map(|item| {
                let item = item.as_str().filter(|item| !item.is_empty());
                item.map(str::to_owned).ok_or_else(refused)
            })
            .collect::<Result<Vec<String>, RecordError>>(),
        Some(_) => Err(refused()),
    };
    let Value::Array(items) = part else {
        return Err(refused());
    };
    if items.is_empty() {
        return Err(refused());
    }
    let mut read = Vec::new();
    for item in items {
        let fields = item.as_object().ok_or_else(refused)?;
        read.push(LocalFile {
            file: text(fields, "file", FIELD).map_err(|_| refused())?,
            units: texts(fields, "units")?,
            rules: texts(fields, "rules")?,
            grants: fields
                .get("grants")
                .and_then(Value::as_u64)
                .ok_or_else(refused)?,
        });
    }
    read.sort_by(|one, other| one.file.cmp(&other.file));
    Ok(read)
}

/// Returns where a rule is declared, as `part`, the value of `field`, states it.
fn place(part: &Value, field: &'static str) -> Result<Place, RecordError> {
    let refused = || refuse(field, "an object with `file`, a text, and `line`, from 1");
    let fields = part.as_object().ok_or_else(refused)?;
    Ok(Place {
        file: text(fields, "file", field).map_err(|_| refused())?,
        line: fields
            .get("line")
            .and_then(Value::as_u64)
            .filter(|line| *line >= 1)
            .ok_or_else(refused)?,
    })
}

/// Returns where the rule of `fields`, a rule's record or a finding's, is declared, where `declared` says it, which `field` names.
pub(super) fn declared(
    fields: &Map<String, Value>,
    field: &'static str,
) -> Result<Option<Place>, RecordError> {
    fields
        .get("declared")
        .map(|part| place(part, field))
        .transpose()
}

/// Returns the finding of the declarations that `part` states.
pub(super) fn declaration(part: &Value) -> Result<DeclarationFinding, RecordError> {
    let fields = part
        .as_object()
        .ok_or(refuse("declarations.findings", "a list of objects"))?;
    let related = match fields.get("related") {
        None => Vec::new(),
        Some(Value::Array(items)) if !items.is_empty() => {
            items.iter().map(related).collect::<Result<Vec<_>, _>>()?
        }
        Some(_) => {
            let expected = "a list of one object or more, or absent";
            return Err(refuse("declarations.findings.related", expected));
        }
    };
    Ok(DeclarationFinding {
        code: text(fields, "code", "declarations.findings.code")?,
        says: text(fields, "says", "declarations.findings.says")?,
        name: optional(fields, "name", "declarations.findings.name")?,
        declared: place(part, "declarations.findings")?,
        message: text(fields, "message", "declarations.findings.message")?,
        fix: text(fields, "fix", "declarations.findings.fix")?,
        refuses: fields
            .get("refuses")
            .and_then(Value::as_bool)
            .ok_or(refuse("declarations.findings.refuses", "`true` or `false`"))?,
        related,
    })
}

/// Returns what `part`, a record's `rule_changes`, holds: its rule changes,
/// a bounded part whose items stand under `changes`, in the order of their
/// words, then their places, their codes and their names, and whether it
/// is `unread`.
pub(super) fn rule_changes(part: &Value) -> Result<RuleChanges, RecordError> {
    let changes = shown(part, "changes", "rule_changes", rule_change)?;
    let unread = match part.get("unread") {
        None => false,
        Some(Value::Bool(true)) => true,
        Some(_) => return Err(refuse("rule_changes.unread", "`true`, or absent")),
    };
    let changes = changes.ordered(|change| {
        let place = (change.place.file.clone(), change.place.line);
        (change.says, place, change.code.clone(), change.name.clone())
    });
    Ok(RuleChanges { unread, changes })
}

/// Returns the rule change that `part` states.
fn rule_change(part: &Value) -> Result<RuleChange, RecordError> {
    const FIELD: &str = "rule_changes.changes";
    const SAYS: &str = "`removed`, `declined`, `changed` or `added`";
    let fields = part.as_object().ok_or(refuse(FIELD, "a list of objects"))?;
    let says = text(fields, "says", "rule_changes.changes.says")
        .ok()
        .and_then(|said| Altered::named(&said))
        .ok_or(refuse("rule_changes.changes.says", SAYS))?;
    Ok(RuleChange {
        says,
        code: text(fields, "code", "rule_changes.changes.code")?,
        name: optional(fields, "name", "rule_changes.changes.name")?,
        place: place(part, FIELD)?,
        message: text(fields, "message", "rule_changes.changes.message")?,
    })
}

/// Returns a place that a finding of the declarations relates, as `part`
/// states it: `code`, `file`, `line` and `message`.
fn related(part: &Value) -> Result<Related, RecordError> {
    const FIELD: &str = "declarations.findings.related";
    let fields = part.as_object().ok_or(refuse(FIELD, "a list of objects"))?;
    Ok(Related {
        code: text(fields, "code", FIELD)?,
        declared: place(part, FIELD)?,
        message: text(fields, "message", FIELD)?,
    })
}

/// Returns the split at `key` of `fields`.
fn split(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Split, RecordError> {
    let part = fields
        .get(key)
        .and_then(Value::as_object)
        .ok_or(refuse(field, "an object of `certain` and `possible`"))?;
    Ok(Split {
        certain: whole(part, "certain", field)?,
        possible: whole(part, "possible", field)?,
    })
}

/// Returns the counts of a rule's record, `fields`: none where it carries none of the three, and a refusal where it carries some and not all.
pub(super) fn counts(fields: &Map<String, Value>) -> Result<Option<Counts>, RecordError> {
    let given = ["new", "owed", "paid"].map(|key| fields.contains_key(key));
    match given {
        [false, false, false] => Ok(None),
        [true, true, true] => Ok(Some(Counts {
            new: split(fields, "new", "rules.new")?,
            owed: split(fields, "owed", "rules.owed")?,
            paid: split(fields, "paid", "rules.paid")?,
        })),
        [_, _, _] => Err(refuse(
            "rules.new",
            "given with `owed` and `paid`, or none of the three",
        )),
    }
}

/// Returns how many of a rule's owed breaches accepts take on, of its record `fields`: none where it carries none.
pub(super) fn accepted(fields: &Map<String, Value>) -> Result<Option<Split>, RecordError> {
    if !fields.contains_key("accepted") {
        return Ok(None);
    }
    split(fields, "accepted", "rules.accepted").map(Some)
}

/// Returns how many of the owed breaches no accept takes on, of the record's `fields`: none where it carries none.
pub(super) fn unaccepted(fields: &Map<String, Value>) -> Result<Option<Split>, RecordError> {
    if !fields.contains_key("unaccepted") {
        return Ok(None);
    }
    split(fields, "unaccepted", "unaccepted").map(Some)
}

/// Returns how many imports a rule's exceptions mask, of its record `fields`: none where it carries none.
pub(super) fn masked(fields: &Map<String, Value>) -> Result<Option<u64>, RecordError> {
    if !fields.contains_key("masked") {
        return Ok(None);
    }
    whole(fields, "masked", "rules.masked").map(Some)
}

/// Returns what a rule left undecided, as `part` states it.
pub(super) fn undecided(part: &Value) -> Result<Undecided, RecordError> {
    let field = "rules.undecided";
    let fields = part.as_object().ok_or(refuse(field, "an object"))?;
    let installers = fields
        .get("installers")
        .ok_or(refuse("rules.undecided.installers", SHOWN_PART))?;
    Ok(Undecided {
        total: whole(fields, "total", field)?,
        installed: whole(fields, "installed", field)?,
        caught: whole(fields, "caught", field)?,
        in_a_module: whole(fields, "in_a_module", field)?,
        extension_module: whole(fields, "extension_module", field)?,
        no_module_name: whole(fields, "no_module_name", field)?,
        installers: shown(installers, "files", "rules.undecided.installers", |file| {
            file.as_str()
                .filter(|file| !file.is_empty())
                .map(str::to_owned)
                .ok_or(refuse("rules.undecided.installers", SHOWN_PART))
        })?,
    })
}

/// Returns the head's profile in a few lines, as `part` states it.
pub(super) fn lines(part: &Value) -> Result<Lines, RecordError> {
    let refused = |_| refuse("profile", LINES);
    let fields = part.as_object().ok_or(refuse("profile", LINES))?;
    let files = object(fields, "files", "profile.files").map_err(refused)?;
    let used = object(fields, "roots", "profile.roots")
        .and_then(|roots| object(roots, "used", "profile.roots.used"))
        .map_err(refused)?;
    let missing = object(fields, "imports", "profile.imports")
        .and_then(|imports| object(imports, "missing", "profile.imports.missing"))
        .map_err(refused)?;
    let unread = object(fields, "unread", "profile.unread").map_err(refused)?;
    Ok(Lines {
        files: Files {
            source: count(files, "source", "profile.files.source").map_err(refused)?,
            test: count(files, "test", "profile.files.test").map_err(refused)?,
            through_links: count(files, "through_links", "profile.files.through_links")
                .map_err(refused)?,
        },
        cycles: object(fields, "cycles", "profile.cycles")
            .and_then(cycles)
            .map_err(refused)?,
        missing: Missing {
            statements: count(missing, "statements", "profile.imports.missing").map_err(refused)?,
            names: count(missing, "names", "profile.imports.missing").map_err(refused)?,
        },
        roots: bounded(used, "roots", "profile.roots.used", used_root).map_err(refused)?,
        not_admitted: object(unread, "not_admitted", "profile.unread.not_admitted")
            .and_then(|part| listed(part, "profile.unread.not_admitted"))
            .map_err(refused)?,
        capped: object(unread, "capped", "profile.unread.capped")
            .and_then(|part| listed(part, "profile.unread.capped"))
            .map_err(refused)?,
        environments: object(unread, "left_out", "profile.unread.left_out")
            .and_then(|left| object(left, "environments", "profile.unread.left_out"))
            .and_then(|part| listed(part, "profile.unread.left_out.environments"))
            .map_err(refused)?,
    })
}

/// Returns the breach that `item`, of the list `paid`, names: its code and its fingerprint.
pub(super) fn paid(item: &Value) -> Result<Paid, RecordError> {
    let refused = || {
        refuse(
            "paid",
            "a list of objects, each a `code` and a `fingerprint`",
        )
    };
    let fields = item.as_object().ok_or_else(refused)?;
    let fingerprint = fields
        .get("fingerprint")
        .and_then(Value::as_array)
        .ok_or_else(refused)?
        .iter()
        .map(|name| {
            name.as_str()
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .ok_or_else(refused)
        })
        .collect::<Result<Vec<String>, RecordError>>()?;
    Ok(Paid {
        code: text(fields, "code", "paid.code")?,
        fingerprint,
    })
}
