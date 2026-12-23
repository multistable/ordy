// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of a finding of the declarations: what of a rule or of a `[[units]]` names nothing, a unit that is not exhaustive, two of one name, units that nest, a grant unused or overridden, and the findings of local files and of exceptions and accepts, each with what to do (2.4 of `docs/spec/record.md`).

use declarations::{Emptied, Of};
use formats::{
    DeclarationFinding, MATCHES_NOTHING, NOT_EXHAUSTIVE, OVERRIDDEN, Related, SAME_NAME,
    UNIMPORTABLE, UNITS_NEST, UNUSED,
};
use graph::Selector;
use rules::Unmatched;

use super::asides;
use super::local::{beneath_the_top, not_a_unit, outside};
use super::native::place;
use crate::check::{Misdeclared, Wrong};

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
        | Wrong::Unimportable(..)
        | Wrong::NoUnit(..)
        | Wrong::SameName(_)
        | Wrong::UnitsNest(..)
        | Wrong::Unused { .. }
        | Wrong::Overridden(..)
        | Wrong::Unmembered(_)
        | Wrong::NotAUnit(_)
        | Wrong::Outside(..)
        | Wrong::BeneathTheTop(_)
        | Wrong::ExceptionMatchesNothing(_)
        | Wrong::AcceptMatchesNothing(_)
        | Wrong::OverLimit(_) => (message, fix.to_owned()),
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

/// The fix of an `unimportable` whose first file a root could give a
/// name: to give the codebase's roots.
const ROOTED: &str = "Give the codebase's roots in `roots` at the top of the configuration, the folder from which imports name these files among them, as `roots = [\".\", \"src\"]`.";

/// The fix of an `unimportable` whose first file no root could give a
/// name, since no import statement can write its own.
const NAMELESS: &str = "No root can give the first of these files a name, since an import statement cannot write its own: name in `to` files that the code can load, or take the rule out.";

/// Returns the words of the declared rule `code`, a forbid that the head
/// could never breach, whose second set names files of no module name
/// alone, into none of which an edge that the rule follows comes, `first`
/// the first of them, by its path from the top with `//`, and `fix`: to
/// give `roots`, where a root could give that file a name (12.12 of
/// `docs/spec/rules.md`).
fn unimportable(code: &str, first: &str, fix: &'static str) -> Told {
    (
        UNIMPORTABLE,
        None,
        format!(
            "The files that `to` of the rule `{code}` names have no module name, `{first}` the first, and nothing that the rule follows comes into them: no import statement can name them, so the rule can find no breach."
        ),
        fix,
    )
}

/// Returns `found`, a finding of the declarations, in the published
/// language: what it says, the pattern it is about, and what to do, which
/// loosens no rule (2.4 of `docs/spec/record.md`).
pub(super) fn declaration(found: &Misdeclared) -> DeclarationFinding {
    let code = &found.code;
    let (says, name, message, fix) = match &found.what {
        Wrong::Unmatched(unmatched) => matching_nothing(code, unmatched),
        Wrong::Unimportable(first, true) => unimportable(code, first, ROOTED),
        Wrong::Unimportable(first, false) => unimportable(code, first, NAMELESS),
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
        Wrong::ExceptionMatchesNothing(unset) => asides::unset(code, asides::EXCEPTION, unset),
        Wrong::AcceptMatchesNothing(unset) => asides::unset(code, asides::ACCEPT, unset),
        Wrong::OverLimit(limited) => asides::over_limit(code, limited),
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
                message: asides::related(&found.what, by),
            })
            .collect(),
    }
}
