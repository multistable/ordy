// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a configuration held equal to the reference model's, on drawn configurations and on broken ones.

use graph::{Followed, Point, Selector};
use model::declarations as drawn;
use model::laws::{Mix, Model, Random, document, graph as drawn_graph, misdeclared};
use model::rules as given;
use ordy_declarations::{Declarations, Entry, Reason, Table, Templated, Value, read};
use rules::{
    Declaration, Forbids, Form, Grain, Grant, Mode, Named, Place, Rule, Subject, Universe, defaults,
};

mod local;
mod made;
mod templates;
mod units;

/// The seeds of each test here.
const SEEDS: std::ops::Range<u64> = 0..2000;

/// Returns the table of the model's `table`.
pub(super) fn table(given: &drawn::Table) -> Table {
    Table {
        line: given.line,
        entries: given
            .entries
            .iter()
            .map(|entry| Entry {
                key: entry.key.clone(),
                line: entry.line,
                value: value(&entry.value),
            })
            .collect(),
    }
}

/// Returns the value of the model's `value`.
fn value(given: &drawn::Value) -> Value {
    match given {
        drawn::Value::Text(text) => Value::Text(text.clone()),
        drawn::Value::Whole(number) => Value::Whole(*number),
        drawn::Value::Boolean(flag) => Value::Boolean(*flag),
        drawn::Value::List(items) => Value::List(
            items
                .iter()
                .map(|(line, item)| (*line, value(item)))
                .collect(),
        ),
        drawn::Value::Table(held) => Value::Table(table(held)),
        drawn::Value::Other => Value::Other("a date or a time"),
    }
}

/// Returns the selector of the model's `set`, read from its canonical text; none where no text writes it.
pub(super) fn selector(set: &model::Selector) -> Option<Selector> {
    Selector::read(&model::selector::canonical(set)?, "").ok()
}

/// Returns the selector that the model's `plain` names a universe by.
fn plain(plain: &given::Plain) -> model::Selector {
    use model::Selector as Set;
    let part = |part: &given::Plain| Box::new(self::plain(part));
    match plain {
        given::Plain::Paths(paths) => Set::Paths(paths.clone()),
        given::Plain::Unit(name) => Set::Unit(name.clone()),
        given::Plain::Kind(kind) => Set::Kind(*kind),
        given::Plain::Union(one, other) => Set::Union(part(one), part(other)),
        given::Plain::Intersection(one, other) => Set::Intersection(part(one), part(other)),
        given::Plain::Difference(one, other) => Set::Difference(part(one), part(other)),
        given::Plain::Units(of) => Set::Units(part(of)),
        given::Plain::Files(of) => Set::Files(part(of)),
    }
}

/// Returns the model's `grant` as the engine holds it; none where a set of
/// it is one that no configuration writes.
fn grant(grant: &given::Grant) -> Option<Grant> {
    Some(Grant {
        path: selector(&grant.path)?,
        to: selector(&grant.to)?,
    })
}

/// Returns the rule that the model's `declared` declares in `ordy.toml`; none where it is of a form, or holds a set, that no configuration declares.
pub(super) fn declaration(declared: &drawn::Declaration) -> Option<Declaration> {
    let files = |subject: &given::Subject| {
        Some(Subject {
            set: selector(&subject.set)?,
            grain: match subject.grain {
                given::Grain::Files => Grain::Files,
                given::Grain::Units => Grain::Units,
            },
        })
    };
    let rule = &declared.rule;
    let form = match &rule.form {
        given::Form::Forbid {
            subject,
            to,
            forbids,
            avoiding,
            granted,
        } => Form::Forbid {
            subject: files(subject)?,
            to: selector(to)?,
            forbids: match forbids {
                given::Forbids::Reaching => Forbids::Reaching,
                given::Forbids::Naming => Forbids::Naming,
            },
            avoiding: match avoiding {
                Some(set) => Some(selector(set)?),
                None => None,
            },
            granted: granted.iter().map(grant).collect::<Option<_>>()?,
        },
        given::Form::Acyclic { subject, avoiding } => Form::Acyclic {
            subject: files(subject)?,
            avoiding: match avoiding {
                Some(set) => Some(selector(set)?),
                None => None,
            },
        },
        given::Form::Bound { .. } => return None,
    };
    let labels: Vec<&str> = rule
        .followed
        .mechanisms
        .iter()
        .flatten()
        .map(String::as_str)
        .collect();
    let point = match rule.followed.up_to {
        model::Point::AtImport => Point::AtImport,
        model::Point::Loaded => Point::Loaded,
        model::Point::Mentioned => Point::Mentioned,
    };
    Some(Declaration {
        rule: Rule {
            id: rule.id.clone(),
            form,
            followed: Followed::naming(point, &labels),
            universe: match &rule.universe {
                given::Universe::Sources => Universe::Sources,
                given::Universe::WithTests => Universe::WithTests,
                given::Universe::Named(set) => Universe::Named(Named::of(selector(&plain(set))?)?),
            },
        },
        mode: match declared.mode {
            drawn::Mode::Report => Mode::Report,
            drawn::Mode::Hold => Mode::Hold,
            drawn::Mode::HoldPossible => Mode::HoldPossible,
        },
        why: declared.why.clone(),
        fix: declared.fix.clone(),
        place: declared.line.map(|line| Place {
            file: declared
                .file
                .clone()
                .unwrap_or_else(|| "ordy.toml".to_owned()),
            line,
        }),
    })
}

/// Returns the model's word for `reason`.
pub(super) const fn wrong(reason: &Reason) -> drawn::Wrong {
    match reason {
        Reason::UnknownKey { .. } => drawn::Wrong::UnknownKey,
        Reason::Shape { .. } => drawn::Wrong::Shape,
        Reason::Lacks { .. } => drawn::Wrong::Lacks,
        Reason::Id { .. } => drawn::Wrong::Id,
        Reason::Reserved { .. } => drawn::Wrong::Reserved,
        Reason::SameId { .. } => drawn::Wrong::SameId,
        Reason::Selector { .. } => drawn::Wrong::Selector,
        Reason::Empty { .. } => drawn::Wrong::Empty,
        Reason::Universe => drawn::Wrong::Universe,
        Reason::TwoUniverses => drawn::Wrong::TwoUniverses,
        Reason::Unknown { .. } => drawn::Wrong::Unknown,
        Reason::PossibleUnderReport => drawn::Wrong::PossibleUnderReport,
        Reason::Version { .. } => drawn::Wrong::Version,
        Reason::RootAlone { .. } => drawn::Wrong::RootAlone,
        Reason::Ends { .. } => drawn::Wrong::Ends,
        Reason::Marked { .. } => drawn::Wrong::Marked,
        Reason::Match { .. } => drawn::Wrong::Match,
        Reason::Name { .. } => drawn::Wrong::Name,
        Reason::Layer { .. } => drawn::Wrong::Layer,
        Reason::Consumer { .. } => drawn::Wrong::Consumer,
        Reason::Twice { .. } => drawn::Wrong::Twice,
        Reason::Template(Templated::Limit { .. }) => drawn::Wrong::Limit,
        Reason::Template(Templated::Name { .. }) => drawn::Wrong::TemplateName,
        Reason::Template(Templated::Undeclared { .. }) => drawn::Wrong::NoTemplate,
        Reason::Template(Templated::Unapplied { .. }) => drawn::Wrong::Unapplied,
        Reason::Template(Templated::Replaces { .. }) => drawn::Wrong::Replaces,
        Reason::Template(Templated::Loosens { .. }) => drawn::Wrong::Loosens,
    }
}

/// A configuration with no fault declares the rules and declines the defaults that the model reads of it, and a check judges them with the same defaults.
///
/// Scenario: over the seeds 0 to 1999, a configuration of `strategy::document` is drawn on a graph of `strategy::graph`, with rules of both forms and of every key, and both readings are given it.
///
/// Expected behavior:
/// - each is read, and its rules, with their modes, words and lines, and the defaults that it declines are the model's;
/// - the rules that a check judges have the ids that the model gives, in its order, and the default rules judge what the model's do.
#[test]
fn a_configuration_declares_the_rules_that_the_model_reads_of_it() {
    for seed in SEEDS {
        let mut random = Random::new(seed);
        let graph = drawn_graph(&mut random, Mix::Mixed);
        let drawn = document(&mut random, &Model, &graph);

        let found = read(&table(&drawn), "ordy.toml").unwrap();

        let expected = drawn::read(&drawn).unwrap();
        let by_model = Declarations {
            declined: expected.declined.iter().cloned().collect(),
            rules: expected
                .rules
                .iter()
                .map(declaration)
                .collect::<Option<_>>()
                .unwrap(),
            units: Vec::new(),
            templates: Vec::new(),
            locals: Vec::new(),
            asides: Vec::new(),
        };
        assert_eq!(found, by_model, "seed {seed}: {drawn:?}");
        let ids: Vec<String> = found.judged().into_iter().map(|one| one.rule.id).collect();
        let by_model = drawn::judged(&expected).into_iter();
        let by_model: Vec<String> = by_model.map(|one| one.rule.id).collect();
        assert_eq!(ids, by_model, "seed {seed}");
    }
    let rules = defaults().map(|default| (default.rule, default.mode));
    let by_model: Vec<(Rule, Mode)> = drawn::defaults()
        .iter()
        .map(|default| {
            let default = declaration(default).unwrap();
            (default.rule, default.mode)
        })
        .collect();
    assert_eq!(rules.to_vec(), by_model);
}

/// A configuration with a fault is refused where the model finds one, for its first unknown key, else for a fault of its first faulty line, as the model finds them.
///
/// Scenario: over the seeds 0 to 1999, a configuration of `strategy::document` is broken at a place or two by `strategy::misdeclared`, and both readings are given it.
///
/// Expected behavior:
/// - each is read by both, or refused by both;
/// - the fault that refuses it stands on the line of the model's refusing fault, the first unknown key or else the first faulty line, and is one that the model finds there.
#[test]
fn a_configuration_is_refused_for_its_first_unknown_key_else_a_fault_of_its_first_faulty_line() {
    let mut refused = 0;
    for seed in SEEDS {
        let mut random = Random::new(seed);
        let graph = drawn_graph(&mut random, Mix::Mixed);
        let drawn = document(&mut random, &Model, &graph);
        let broken = misdeclared(&mut random, &drawn);

        let found = read(&table(&broken), "ordy.toml");

        match (found, drawn::read(&broken)) {
            (Ok(_), Ok(_)) => {}
            (Err(fault), Err(faults)) => {
                refused += 1;
                let first = drawn::refusing(&faults).unwrap().line;
                let told = drawn::Fault {
                    line: fault.line,
                    wrong: wrong(&fault.reason),
                };
                assert_eq!(fault.line, first, "seed {seed}: {broken:?}, {faults:?}");
                assert!(faults.contains(&told), "seed {seed}: {told:?}, {faults:?}");
            }
            (found, expected) => panic!("seed {seed}: {broken:?}: {found:?}, {expected:?}"),
        }
    }
    assert!(refused > 1000, "{refused}");
}
