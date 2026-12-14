// SPDX-License-Identifier: MIT OR Apache-2.0
//! A first layer's selectors and rules, in the pages' words: each operator of the selector page by its name, and each form of the rules page with its parts.
//!
//! A selector is its text, as section 8 of the selector page writes one, read
//! from the case's top, each path of which names a file of the layer, each
//! unit one of its units, and none of which names an external package, since
//! a layer's graphs have none; a list of paths; or
//! a table of one operator: `unit`, a name; `kind`, `source` or `test`;
//! `reach` or `dependents`, a selector, given its own point, `when`, and
//! its own `mechanisms`, each where the table gives it; `imports` or
//! `importers`, a selector, given its own point, `when`, where the table
//! gives it, and no mechanisms;
//! `union` or `intersection`, a list of two selectors or more, taken from
//! the first; `difference`, a list of two. A rule is a table of `id`, `form`
//! (`forbid`, `acyclic` or `bound`), `subject` and `grain` (`files` or
//! `units`), and for a forbid `to` and `direct`, whether it judges what its
//! members name, for a bound `count` with `at_least`,
//! `at_most` or both: one rule for each side given; and `when`, the point
//! up to which it follows the edges (`at-import`, `loaded` or `mentioned`),
//! with `mentioned` where none is given, `mechanisms`, the labels it
//! names, with every mechanism where none is given, and `tests`, whether it
//! judges the tests too, the source files alone where it is not given, or
//! `universe`, a selector that names the files that it judges, which follows
//! no edge and names no member, and is never given with `tests`. A list of mechanisms holds a label at
//! least: a table names none by leaving the key out.

use model::selector::{is_named, path_names, read};
use model::{
    Followed, Forbids, Form, Grain, Kind, Own, Plain, Point, Rule, Selector, Subject, Universe,
};
use toml::de::DeValue;

use super::fields::{At, Fields, Value, list, number, table, text, texts, truth, word};
use super::graphs::Known;

/// Returns the selector that `value` spells.
pub(crate) fn selector(at: At<'_>, value: &Value<'_>, known: &Known) -> Result<Selector, String> {
    let fault = |what: &str| at.fault(value.span().start, what);
    match value.get_ref() {
        DeValue::Array(_) => {
            let paths = texts(at, value)?;
            match paths.iter().find(|path| !known.files.contains(*path)) {
                Some(path) => Err(fault(&format!(
                    "`{path}` is no file of any graph of the layer, so it names nothing."
                ))),
                None => Ok(Selector::Paths(paths)),
            }
        }
        DeValue::String(text) => {
            let read = read(text, "").map_err(|refused| {
                fault(&format!(
                    "`{text}` is refused at its byte {}: {:?}.",
                    refused.at, refused.why
                ))
            })?;
            match nameless(&read, known) {
                Some(what) => Err(fault(&what)),
                None => Ok(read),
            }
        }
        DeValue::Table(operator) => {
            let mut fields = Fields::new(at, operator, value.span().start);
            let reach = fields.optional("reach");
            let dependents = fields.optional("dependents");
            let following = match (reach, dependents) {
                (Some(part), None) => Some((part, Selector::Reach as Following)),
                (None, Some(part)) => Some((part, Selector::Dependents as Following)),
                (None, None) | (Some(_), Some(_)) => None,
            };
            if let Some((part, following)) = following {
                let own = own(at, &mut fields)?;
                fields.done()?;
                return Ok(following(Box::new(selector(at, part, known)?), own));
            }
            if let Some((part, naming)) = naming(&mut fields) {
                let when = point(at, &mut fields)?;
                fields.done()?;
                return Ok(naming(Box::new(selector(at, part, known)?), when));
            }
            let mut entries = operator.iter();
            let (Some((name, part)), None) = (entries.next(), entries.next()) else {
                return Err(fault(
                    "A table of a selector holds one operator, and nothing else but the point and the mechanisms of a reach or of dependents, and the point of imports or of importers.",
                ));
            };
            operation(at, name.get_ref(), part, known)
        }
        DeValue::Integer(_) | DeValue::Float(_) | DeValue::Boolean(_) | DeValue::Datetime(_) => {
            Err(fault("The value names no set."))
        }
    }
}

/// Returns what is wrong with the first atom of `selector` that names
/// nothing of the layer: a path that names no file, a unit that is none, an
/// external package.
fn nameless(selector: &Selector, known: &Known) -> Option<String> {
    let none = |text: &str, what: &str| {
        Some(format!(
            "`{text}` is no {what} of any graph of the layer, so it names nothing."
        ))
    };
    let avoided = |own: &Own| own.avoiding.as_ref().and_then(|set| nameless(set, known));
    match selector {
        Selector::Paths(paths) => paths
            .iter()
            .find(|path| !known.files.iter().any(|file| path_names(path, file)))
            .and_then(|path| none(path, "file")),
        Selector::Unit(name) if known.units.iter().any(|unit| is_named(name, unit)) => None,
        Selector::Unit(name) => none(name, "unit"),
        Selector::External(name) => none(name, "external package"),
        Selector::Kind(_) | Selector::Missing(_) | Selector::Member | Selector::Siblings => None,
        Selector::Union(one, other)
        | Selector::Intersection(one, other)
        | Selector::Difference(one, other) => {
            nameless(one, known).or_else(|| nameless(other, known))
        }
        Selector::Reach(set, own) | Selector::Dependents(set, own) => {
            nameless(set, known).or_else(|| avoided(own))
        }
        Selector::Imports(set, _)
        | Selector::Importers(set, _)
        | Selector::Units(set)
        | Selector::Files(set) => nameless(set, known),
    }
}

/// Returns the selector of the operator `name` applied to `part`.
fn operation(at: At<'_>, name: &str, part: &Value<'_>, known: &Known) -> Result<Selector, String> {
    let fault = |what: &str| at.fault(part.span().start, what);
    match name {
        "unit" => {
            let unit = text(at, part)?;
            if known.units.contains(&unit) {
                Ok(Selector::unit(&unit))
            } else {
                Err(fault(&format!(
                    "`{unit}` is no unit of any graph of the layer, so it names nothing."
                )))
            }
        }
        "kind" => Ok(Selector::kind(
            match word(at, part, &["source", "test"])?.as_str() {
                "source" => Kind::Source,
                _ => Kind::Test,
            },
        )),
        "union" | "intersection" | "difference" => {
            let parts = list(at, part)?
                .iter()
                .map(|item| selector(at, item, known))
                .collect::<Result<Vec<_>, _>>()?;
            let mut parts = parts.into_iter();
            let (Some(first), Some(second)) = (parts.next(), parts.next()) else {
                return Err(fault(&format!("`{name}` is given two sets.")));
            };
            let join: fn(Selector, Selector) -> Selector = match name {
                "union" => Selector::union,
                "intersection" => Selector::intersection,
                _ if !parts.as_slice().is_empty() => {
                    return Err(fault("`difference` is given two sets, and no more."));
                }
                _ => Selector::difference,
            };
            Ok(parts.fold(join(first, second), join))
        }
        other => Err(at.fault(
            part.span().start,
            &format!(
                "`{other}` is no operator: `unit`, `kind`, `union`, `intersection`, `difference`, `reach`, `dependents`, `imports` and `importers` are."
            ),
        )),
    }
}

/// Returns the rules of the table `value`, each with the byte of its `id`:
/// one rule, or one for each side of a bound.
pub(crate) fn rule(
    at: At<'_>,
    value: &Value<'_>,
    known: &Known,
) -> Result<(Vec<Rule>, usize), String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let named = fields.required("id")?;
    let id = text(at, named)?;
    let form = word(
        at,
        fields.required("form")?,
        &["forbid", "acyclic", "bound"],
    )?;
    let subject = subject(at, &mut fields, known)?;
    let forbids = forbids(at, &mut fields, &form)?;
    let lacks = |part: &str| {
        at.fault(
            named.span().start,
            &format!("A rule of the form `{form}` has {part}."),
        )
    };
    let rules = match form.as_str() {
        "forbid" => vec![Rule {
            id,
            form: Form::Forbid {
                subject: subject.ok_or_else(|| lacks("a subject"))?,
                to: selector(at, fields.required("to")?, known)?,
                forbids,
                avoiding: None,
                granted: Vec::new(),
            },
            followed: Followed::default(),
            universe: Universe::Sources,
        }],
        "acyclic" => vec![Rule {
            id,
            form: Form::Acyclic {
                subject: subject.ok_or_else(|| lacks("a subject"))?,
                avoiding: None,
            },
            followed: Followed::default(),
            universe: Universe::Sources,
        }],
        _ => {
            let count = selector(at, fields.required("count")?, known)?;
            let at_least = fields
                .optional("at_least")
                .map(|limit| number(at, limit))
                .transpose()?;
            let at_most = fields
                .optional("at_most")
                .map(|limit| number(at, limit))
                .transpose()?;
            if at_least.is_none() && at_most.is_none() {
                return Err(lacks("a limit, `at_least` or `at_most`"));
            }
            Rule::bound(
                &id,
                subject.as_ref(),
                &count,
                at_least,
                at_most,
                &Followed::default(),
            )
        }
    };
    let own = own(at, &mut fields)?;
    let following = Followed {
        up_to: own.when.unwrap_or(Point::Mentioned),
        mechanisms: own.mechanisms,
    };
    let universe = universe(at, &mut fields, known)?;
    let rules = rules
        .into_iter()
        .map(|rule| Rule {
            followed: following.clone(),
            universe: universe.clone(),
            ..rule
        })
        .collect();
    fields.done()?;
    Ok((rules, named.span().start))
}

/// Returns what a forbid judges by the table's `direct`: what its members
/// name where it is `true`, and what they reach otherwise; or a fault where
/// `direct` is given to a rule of another form than `form`'s forbid.
fn forbids(at: At<'_>, fields: &mut Fields<'_, '_>, form: &str) -> Result<Forbids, String> {
    let Some(given) = fields.optional("direct") else {
        return Ok(Forbids::Reaching);
    };
    if form != "forbid" {
        return Err(at.fault(
            given.span().start,
            "`direct` is a key of a forbid alone: an acyclic rule and a bound judge what their members reach.",
        ));
    }
    Ok(if truth(at, given)? {
        Forbids::Naming
    } else {
        Forbids::Reaching
    })
}

/// Returns the universe that the table's `tests` or `universe` gives: the
/// files that the set of `universe` names; or the files of both kinds where
/// `tests` is `true`, and the source files alone otherwise; or a fault
/// where the table gives both keys, or where the set of `universe` follows
/// an edge or names a member.
fn universe(at: At<'_>, fields: &mut Fields<'_, '_>, known: &Known) -> Result<Universe, String> {
    let tests = fields.optional("tests");
    match (fields.optional("universe"), tests) {
        (Some(_), Some(tests)) => Err(at.fault(
            tests.span().start,
            "A rule names its `universe` or says `tests`, and never both: the set of its `universe` says which test files it judges.",
        )),
        (Some(set), None) => Plain::of(&selector(at, set, known)?)
            .map(Universe::Named)
            .ok_or_else(|| {
                at.fault(
                    set.span().start,
                    "A `universe` follows no edge and names no member: its set holds paths, units, kinds, `units`, `files` and the operations on them alone.",
                )
            }),
        (None, tests) => Ok(
            match tests.map(|given| truth(at, given)).transpose()? {
                Some(true) => Universe::WithTests,
                Some(false) | None => Universe::Sources,
            },
        ),
    }
}

/// The constructor of a reach or of dependents, given what it has of its
/// own.
type Following = fn(Box<Selector>, Own) -> Selector;

/// The constructor of an imports or of importers, given its point.
type Naming = fn(Box<Selector>, Option<Point>) -> Selector;

/// Returns the set of the table's `imports` or `importers`, where the table
/// gives one and not the other, with its constructor.
fn naming<'a, 't>(fields: &mut Fields<'a, 't>) -> Option<(&'a Value<'t>, Naming)> {
    match (fields.optional("imports"), fields.optional("importers")) {
        (Some(part), None) => Some((part, Selector::Imports as Naming)),
        (None, Some(part)) => Some((part, Selector::Importers as Naming)),
        (None, None) | (Some(_), Some(_)) => None,
    }
}

/// Returns the point that the table's `when` gives, where it gives one.
fn point(at: At<'_>, fields: &mut Fields<'_, '_>) -> Result<Option<Point>, String> {
    fields
        .optional("when")
        .map(|given| {
            Ok::<_, String>(
                match word(at, given, &["at-import", "loaded", "mentioned"])?.as_str() {
                    "at-import" => Point::AtImport,
                    "loaded" => Point::Loaded,
                    _ => Point::Mentioned,
                },
            )
        })
        .transpose()
}

/// Returns the point and the mechanisms that the table's `when` and
/// `mechanisms` give, each where the table gives it; or a fault where
/// `mechanisms` is a list of no label.
fn own(at: At<'_>, fields: &mut Fields<'_, '_>) -> Result<Own, String> {
    let when = point(at, fields)?;
    let mechanisms = match fields.optional("mechanisms") {
        Some(given) => {
            let named = texts(at, given)?;
            if named.is_empty() {
                return Err(at.fault(
                    given.span().start,
                    "A list of mechanisms names a label at least: a table names none by leaving `mechanisms` out.",
                ));
            }
            Some(named.into_iter().collect())
        }
        None => None,
    };
    Ok(Own {
        when,
        mechanisms,
        avoiding: None,
    })
}

/// Returns the subject that `subject` and `grain` give, or none where the
/// table gives neither.
fn subject(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    known: &Known,
) -> Result<Option<Subject>, String> {
    let set = fields.optional("subject");
    let grain = fields.optional("grain");
    match (set, grain) {
        (Some(set), Some(grain)) => Ok(Some(Subject {
            set: selector(at, set, known)?,
            grain: match word(at, grain, &["files", "units"])?.as_str() {
                "files" => Grain::Files,
                _ => Grain::Units,
            },
        })),
        (None, None) => Ok(None),
        (Some(given), None) | (None, Some(given)) => Err(at.fault(
            given.span().start,
            "A subject is given with its grain, and a grain with its subject.",
        )),
    }
}
