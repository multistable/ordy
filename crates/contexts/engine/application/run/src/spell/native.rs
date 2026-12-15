// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a check in the native reading: the engine's judgement of a change, as a record (section 4 of `docs/spec/check.md`, `docs/spec/record.md`).

use declarations::{Emptied, Of};
use formats::{
    Base, BaseFrom, Configuration, Counts, DeclarationFinding, Lines, MATCHES_NOTHING, Mode,
    NOT_EXHAUSTIVE, OVERRIDDEN, PROGRAM, Place, Record, Related, RuleRecord, SAME_NAME, Shown,
    Span, State, UNITS_NEST, UNUSED, Verdict,
};
use graph::Selector;
use rules::{Split, Unmatched};

use super::local::{beneath_the_top, not_a_unit, outside};
use super::profile::spelled as profiled;
use super::question::hop;
use super::refused::Refused;
use crate::check::{self, Finding, Judged, Judgement, Misdeclared, Wrong};
use crate::engine::{Asked, Engine};
use crate::question::Sure;
use crate::resolve::BaseAsked;

/// What a check in the native reading answers, in the published language:
/// its record, and whether the top holds import-linter's contracts, so
/// that a next action may offer the compatible reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Native {
    /// The record.
    pub record: Record,
    /// Whether the top holds import-linter's contracts, as `--compat`
    /// finds them, and they read.
    pub contracts: bool,
}

/// Returns a number of breaches in the published language.
fn split(split: Split) -> formats::Split {
    let counted = |count: usize| u64::try_from(count).unwrap_or(u64::MAX);
    formats::Split {
        certain: counted(split.certain),
        possible: counted(split.possible),
    }
}

/// Returns how surely a breach holds, as a verdict.
const fn verdict_of(sure: Sure) -> Verdict {
    match sure {
        Sure::Certain => Verdict::Broken,
        Sure::Possible => Verdict::PossiblyBroken,
    }
}

/// Returns `mode` in the published language.
const fn mode(mode: rules::Mode) -> Mode {
    match mode {
        rules::Mode::Report => Mode::Report,
        rules::Mode::Hold | rules::Mode::HoldPossible => Mode::Hold,
    }
}

/// Returns `place` in the published language.
fn place(place: &rules::Place) -> Place {
    Place {
        file: place.file.clone(),
        line: u64::from(place.line),
    }
}

/// Returns a rule's judgement in the published language.
fn rule(judgement: &Judgement) -> RuleRecord {
    let verdict = match judgement.verdict {
        Some(check::Verdict::Kept) => Verdict::Kept,
        Some(check::Verdict::PossiblyBroken) => Verdict::PossiblyBroken,
        Some(check::Verdict::Broken) => Verdict::Broken,
        None => Verdict::NotJudged,
    };
    let counted = |count: usize| u64::try_from(count).unwrap_or(u64::MAX);
    RuleRecord {
        id: judgement.id.clone(),
        mode: mode(judgement.mode),
        holds_possible: judgement.mode == rules::Mode::HoldPossible,
        declared: judgement.place.as_ref().map(place),
        verdict,
        counts: Some(Counts {
            new: split(judgement.new),
            owed: split(judgement.owed),
            paid: split(judgement.paid),
        }),
        undecided: judgement
            .undecided
            .as_ref()
            .map(|undecided| formats::Undecided {
                total: counted(undecided.total),
                installed: counted(undecided.installed),
                caught: counted(undecided.caught),
                in_a_module: counted(undecided.in_a_module),
                no_module_name: counted(undecided.no_module_name),
                installers: Shown::of(undecided.installers.clone()),
            }),
        refused: judgement.refused.clone(),
    }
}

/// Returns a breach of the head in the published language, its span with a
/// line where the hop there keeps one.
fn finding(finding: &Finding) -> formats::Finding {
    let (file, line) = &finding.span;
    formats::Finding {
        code: finding.code.clone(),
        mode: mode(finding.mode),
        declared: finding.place.as_ref().map(place),
        verdict: verdict_of(finding.sure),
        state: if finding.new { State::New } else { State::Owed },
        message: finding.message.clone(),
        span: Span {
            file: file.clone(),
            line: line.map(u64::from),
        },
        chain: finding.chain.iter().map(hop).collect(),
        why: finding.why.clone(),
        fix: finding.fix.clone(),
        fingerprint: finding.fingerprint.to_vec(),
        cause: finding.cause.as_ref().map(|cause| {
            cause
                .iter()
                .map(|place| u64::try_from(*place).unwrap_or(u64::MAX))
                .collect()
        }),
        ignored_path: finding
            .ignored
            .as_ref()
            .map(|ignored| formats::IgnoredPath {
                path: ignored.path.clone(),
                file: ignored.file.clone(),
                line: u64::from(ignored.line),
            }),
    }
}

/// Returns the words of a text of the key `of` of the `[[units]]` of `code`
/// that names nothing, `pattern`: its fix spelled as that key takes its
/// texts, so that writing what it says is read; and, where taking out each
/// text that names nothing empties what `alone` says, to take out that
/// instead: the key, or the table or the entry that must hold it, or a
/// level of `layers` or `levels`.
fn naming_nothing(code: &str, (of, alone): (Of, Emptied), pattern: &str) -> Told {
    let fix = match (of, alone == Emptied::Key) {
        (Of::Match, false) => {
            "Name a folder, a package by its folder, or a module without `.py`, from the top, with `*` for any part, or take it out of `match`."
        }
        (Of::Match, true) => {
            "Name a folder, a package by its folder, or a module without `.py`, from the top, with `*` for any part, or take the `[[units]]` out, since no path of its `match` names a folder or a module."
        }
        (Of::Layer, false) if alone == Emptied::Level => {
            "Name a folder or a module inside the unit as `layers` names it, a package by its folder and a module without `.py`, or take its level out of `layers`, since no unit holds any layer of that level."
        }
        (Of::Layer, false) => {
            "Name a folder or a module inside the unit as `layers` names it, a package by its folder and a module without `.py`, or take it out of `layers`."
        }
        (Of::Layer, true) => {
            "Name a folder or a module inside the unit as `layers` names it, a package by its folder and a module without `.py`, or take `layers` out, since no unit holds any of its layers."
        }
        (Of::Level, false) if alone == Emptied::Level => {
            "Name a unit of the match by its name, a module's without `.py`, or take its level out of `levels`, since no name of that level is a unit of the match."
        }
        (Of::Level, false) => {
            "Name a unit of the match by its name, a module's without `.py`, or take it out of `levels`."
        }
        (Of::Level, true) => {
            "Name a unit of the match by its name, a module's without `.py`, or take `levels` out, since none of its names is a unit of the match."
        }
        (Of::Reads, false) => {
            "Name folders, files or units that exist, a module by its file, or take it out of `reads`."
        }
        (Of::Reads, true) => {
            "Name folders, files or units that exist, a module by its file, or take `reads` out, since none of its texts names a file."
        }
        (Of::Publishes, false) => {
            "Name folders, files or units that exist, a module by its file, or take it out of `publishes`."
        }
        (Of::Publishes, true) => {
            "Name folders, files or units that exist, a module by its file, or take `publishes` out, since none of its texts names a file."
        }
        (Of::Path, _) => {
            "Name folders, files or units that exist, a module by its file, or take its entry out of `publishes`, and `publishes` too where that leaves it empty."
        }
        (Of::To, false) => {
            "Name a folder, or `unit:` and a unit's name, never a file, or take it out of the `to`."
        }
        (Of::To, true) => {
            "Name a folder, or `unit:` and a unit's name, never a file, or take its entry out of `publishes`, since no text of its `to` names a unit or a folder, and `publishes` too where that leaves it empty."
        }
        (Of::Except, false) => {
            "Name a child as `layers` names it, a folder by its name and a module without `.py`, or take it out of `exhaustive.except`."
        }
        (Of::Except, true) => {
            "Name a child as `layers` names it, a folder by its name and a module without `.py`, or write `exhaustive = true` in place of its table, since none of its texts names a child."
        }
        (Of::Rule, false) => {
            "Name a file or a folder that a unit of the template holds, by its path from the unit, or a unit that a `[[units]]` declares, or take it out of the rule."
        }
        (Of::Rule, true) => {
            "Name a file or a folder that a unit of the template holds, by its path from the unit, or a unit that a `[[units]]` declares, or take its key out, since it is the key's one text, and the rule too where that key is its `from`, `to` or `members`."
        }
    };
    let message = match of {
        Of::Except => {
            format!(
                "`{pattern}`, of the `exhaustive.except` of `{code}`, names no child of a unit."
            )
        }
        Of::Rule => format!(
            "`{pattern}`, of a rule that a template gives the units of `{code}`, names nothing in any of them."
        ),
        Of::Match | Of::Layer | Of::Level | Of::Reads | Of::Publishes | Of::Path | Of::To => {
            format!("`{pattern}`, declared of `{code}`, names nothing of the codebase.")
        }
    };
    (MATCHES_NOTHING, Some(pattern.to_owned()), message, fix)
}

/// Returns the message and the fix of a finding of the declarations that
/// says `what`, given `message` and `fix`: a unit's that is not exhaustive
/// with its declaration's own why after the message, and its own fix or
/// the spelling that its table takes; any other's as given.
fn worded(what: &Wrong, message: String, fix: &str) -> (String, String) {
    match what {
        Wrong::NotExhaustive {
            child,
            why,
            fix: declared,
        } => (
            why.as_ref()
                .map_or_else(|| message.clone(), |why| format!("{message} {why}")),
            declared.clone().unwrap_or_else(|| exhaustive(child)),
        ),
        Wrong::Unmatched(_)
        | Wrong::NoUnit(..)
        | Wrong::SameName(_)
        | Wrong::UnitsNest(..)
        | Wrong::Unused { .. }
        | Wrong::Overridden(..)
        | Wrong::Unmembered(_)
        | Wrong::NotAUnit(_)
        | Wrong::Outside(..)
        | Wrong::BeneathTheTop(_) => (message, fix.to_owned()),
    }
}

/// Returns what to do with `child`, which an exhaustive `[[units]]` holds on
/// no layer or level, in the spelling that the table takes: a child named
/// in `exhaustive.except` as `layers` names it, a module without `.py`; a
/// unit on no level put on one.
fn exhaustive(child: &str) -> String {
    if child.starts_with("unit:") {
        return "Put the unit on a level of the match's `levels`.".to_owned();
    }
    let last = child.rsplit('/').next().unwrap_or(child);
    let spelled = last
        .strip_suffix(".pyi")
        .or_else(|| last.strip_suffix(".py"))
        .unwrap_or(last);
    format!(
        "Put it on a layer, or name `{spelled}` in the unit's `exhaustive.except`, as `layers` names it."
    )
}

/// The words of a finding of the declarations: what it says, the pattern
/// that it is about, what was found, and what to do.
pub(super) type Told = (&'static str, Option<String>, String, &'static str);

/// Returns the words of what of the declared rule `code` matches nothing,
/// `unmatched`: a path or a unit named in its canonical form, a path from
/// the top with `//` (12.11 of `docs/spec/rules.md`), or the rule itself.
fn matching_nothing(code: &str, unmatched: &Unmatched) -> Told {
    match unmatched {
        Unmatched::Path(path) => {
            let path = Selector::written_path(path);
            (
                MATCHES_NOTHING,
                Some(path.clone()),
                format!("The path `{path}` of the rule `{code}` names no file of the codebase."),
                "Name a file or a folder that exists, as it stands now where it moved, or take the path out of the rule.",
            )
        }
        Unmatched::Unit(name) => {
            let unit = Selector::written_unit(name);
            (
                MATCHES_NOTHING,
                Some(unit.clone()),
                format!("The unit `{unit}` of the rule `{code}` names no unit of the codebase."),
                "Name a unit that a `[[units]]` declares, by its name, or take it out of the rule.",
            )
        }
        Unmatched::Rule => (
            MATCHES_NOTHING,
            None,
            format!(
                "The rule `{code}` has no member: its first set names no file that the rule judges."
            ),
            "Name files that the rule judges: source files alone, unless it states `tests = true` or a `universe`.",
        ),
    }
}

/// Returns `found`, a finding of the declarations, in the published
/// language: what it says, the pattern it is about, and what to do, which
/// loosens no rule (2.4 of `docs/spec/record.md`).
fn declaration(found: &Misdeclared) -> DeclarationFinding {
    let code = &found.code;
    let (says, name, message, fix) = match &found.what {
        Wrong::Unmatched(unmatched) => matching_nothing(code, unmatched),
        Wrong::NoUnit(of, alone, pattern) => naming_nothing(code, (*of, *alone), pattern),
        Wrong::NotExhaustive { child, .. } => (
            NOT_EXHAUSTIVE,
            Some(child.clone()),
            format!("`{child}`, declared exhaustive by `{code}`, is on no layer or level."),
            "",
        ),
        Wrong::SameName(unit) => (
            SAME_NAME,
            Some(unit.clone()),
            format!(
                "Two units have the name `{unit}`, of `{code}`, so their rules name no one unit and are not judged."
            ),
            "Give each unit a name of its own: with the `name` of its `[[units]]`, whose `*` take the parts that the match's `*` stand for, or, where no `*` of a `match` tells two of its paths apart, with a `[[units]]` for each.",
        ),
        Wrong::UnitsNest(outer, inner) => (
            UNITS_NEST,
            Some(Selector::written_unit(inner)),
            format!(
                "The rule `{code}` judges units, and `{outer}` holds `{inner}`, so the rule is not judged."
            ),
            "Name units that do not hold one another, or name their files instead.",
        ),
        Wrong::Unused { path, to } => (
            UNUSED,
            Some(path.clone()),
            format!(
                "`publishes` gives `{path}` to `{to}`, of the rule `{code}`, and no file of that `to` names it."
            ),
            "Take the entry out, or name in its `to` the units or folders whose files name its path.",
        ),
        Wrong::Unmembered(id) => (
            MATCHES_NOTHING,
            None,
            format!(
                "The rule `{id}` that a template gives the units of `{code}` has no member in any of them: its first set names no file that it judges."
            ),
            "Name files that the rule judges: source files alone, unless it states `tests = true` or a `universe`.",
        ),
        Wrong::Overridden((key, text), to, by) => (
            OVERRIDDEN,
            Some(text.clone()),
            format!(
                "The `{key}` entry `{text}`{} of the rule `{code}` grants only what the rule `{by}` forbids, which wins.",
                to.as_ref()
                    .map_or_else(String::new, |to| format!(" to `{to}`"))
            ),
            "Take the entry out, or change the rule that forbids what it grants.",
        ),
        Wrong::NotAUnit(folder) => not_a_unit(&found.place.file, folder),
        Wrong::Outside(text, unit) => outside(code, text.as_deref(), unit),
        Wrong::BeneathTheTop(file) => beneath_the_top(file),
    };
    let (message, fix) = worded(&found.what, message, fix);
    DeclarationFinding {
        code: code.clone(),
        says: says.to_owned(),
        name,
        declared: place(&found.place),
        message,
        fix,
        refuses: found.what.refuses(),
        related: found
            .related
            .iter()
            .map(|(by, at)| Related {
                code: by.clone(),
                declared: place(at),
                message: format!("The rule `{by}` forbids every pair that the grant takes."),
            })
            .collect(),
    }
}

/// Returns the base of a change in the published language.
pub(super) fn base(base: &BaseAsked) -> Base {
    Base {
        asked: base.asked.clone(),
        from: if base.default {
            BaseFrom::Default
        } else {
            BaseFrom::Option
        },
        commits: base.commits.clone(),
        shallow: base.shallow,
    }
}
/// Returns the part of a record that counts `total` items and names `named`, each spelled by `item`.
fn shown<T, I>(total: usize, named: &[T], item: impl Fn(&T) -> I) -> Shown<I> {
    let total = u64::try_from(total).unwrap_or(u64::MAX);
    Shown::naming(total, named.iter().map(item).collect())
}

/// Returns `judged` as a record, as the program at `version` writes it.
fn recorded(judged: &Judged, version: &str) -> Record {
    let profile = profiled(&judged.profile, version);
    Record {
        producer: format!("{PROGRAM} {version}"),
        commit: judged.commit.clone(),
        working: judged.working,
        refuses: judged.refuses,
        base: Some(base(&judged.base)),
        configuration: judged
            .configuration
            .as_ref()
            .map(|configured| Configuration {
                file: configured.file.clone(),
                table: configured.table.clone(),
                declined: configured.declined.clone(),
            }),
        local_files: judged
            .local_files
            .iter()
            .map(|local| formats::LocalFile {
                file: local.file.clone(),
                units: local.units.clone(),
                rules: local.rules.clone(),
                grants: u64::try_from(local.grants).unwrap_or(u64::MAX),
            })
            .collect(),
        rules: shown(judged.totals.rules, &judged.rules, rule),
        findings: shown(judged.totals.new, &judged.new, finding),
        owed: Some(shown(judged.totals.owed, &judged.owed, finding)),
        paid: Some(shown(judged.totals.paid, &judged.paid, |paid| {
            formats::Paid {
                code: paid.code.clone(),
                fingerprint: paid.fingerprint.to_vec(),
            }
        })),
        declarations: judged.declarations.iter().map(declaration).collect(),
        profile: Some(Lines {
            files: profile.files,
            cycles: profile.cycles,
            missing: profile.imports.missing,
            roots: profile.roots.used,
            not_admitted: profile.unread.not_admitted,
            capped: profile.unread.capped,
            environments: profile.unread.left_out.environments,
        }),
    }
}

/// Returns what `engine` answers of the check in the native reading of the
/// change that `asked` names, against the base that `base` names, or the
/// default branch of the history's remote, as a record that the program at
/// `version` writes (`docs/spec/check.md`).
///
/// # Errors
///
/// The refusal, in the published language: those of
/// [`profile`](crate::profile()) and of `profile --at`, each refusal of a
/// revision naming the option of its side; `no_default_base`, which offers
/// the branches of the remote that the history holds; `no_merge_base`;
/// `two_configurations`, `invalid_configuration` and `unknown_key`; and
/// `unread_change`. A refusal is handed in a box, since it is larger than
/// an error is carried.
pub fn native(
    engine: &dyn Engine,
    asked: &Asked,
    base: Option<&str>,
    version: &str,
) -> Result<Native, Box<Refused>> {
    engine
        .judge(asked, base)
        .map(|judged| Native {
            record: recorded(&judged, version),
            contracts: judged.contracts,
        })
        .map_err(|unjudged| Box::new(Refused::unjudged(asked.folder(), unjudged)))
}
