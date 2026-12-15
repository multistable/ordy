// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the `[[units]]` and the templates of a configuration make on a head's files, held equal to what the reference model makes of them, on drawn heads and configurations.

use graph::Point;
use model::declarations as drawn;
use model::laws::{Random, paths as drawn_paths, units_document};
use ordy_declarations::{Found, Granted, Grants, Level, Says, Units, read, resolve};
use rules::Mode;

use super::templates::{Templated, drawn_template, template, templated};
use super::{declaration, selector, table, wrong};

/// The seeds of the test.
const SEEDS: std::ops::Range<u64> = 0..2000;

/// A template applied, as both readings say it: its name, its line, its
/// code, its homes, and whether it states the layers and `exhaustive`, and
/// how many texts of `reads`, `publishes` and entries with a `to`; and the
/// mode of the match's levels.
type Applied = (String, u32, String, Vec<String>, [usize; 5], String);

/// Levels, each its members and whether they may load each other.
type Levels = Vec<(Vec<String>, bool)>;

/// A `[[units]]` as both readings say it: its keys, each as a text where
/// the two readings' types differ.
#[derive(Debug, PartialEq, Eq)]
struct Said {
    /// The match, the name, the layers and the levels.
    shape: (Vec<String>, Option<String>, Levels, Levels),
    /// The points of layers and of levels.
    when: (Option<&'static str>, Option<&'static str>),
    /// The mechanisms of layers, levels, reads and publishes.
    mechanisms: [Vec<String>; 4],
    /// What its units read and publish, whether they are open, and what of
    /// them needs no layer.
    grants: (Vec<String>, Vec<String>, bool, Option<Vec<String>>),
    /// What its units publish to the units or folders of a `to` alone.
    published_to: Vec<(String, Vec<String>)>,
    /// Its mode, its words of why and fix, and its line.
    told: (&'static str, Vec<Option<String>>, u32),
    /// The template that it applies: its name, its line, its code, its
    /// homes, and what of the units' keys it states.
    inherited: Option<Applied>,
}

/// Returns the name of `point`.
const fn point(point: Point) -> &'static str {
    match point {
        Point::AtImport => "at-import",
        Point::Loaded => "loaded",
        Point::Mentioned => "mentioned",
    }
}

/// Returns the name of the model's `point`.
const fn drawn_point(given: model::Point) -> &'static str {
    match given {
        model::Point::AtImport => "at-import",
        model::Point::Loaded => "loaded",
        model::Point::Mentioned => "mentioned",
    }
}

/// Returns what the engine reads of a `[[units]]`.
fn said(units: &Units) -> Said {
    let level = |level: &Level| (level.members.clone(), level.open);
    let labels = |labels: &[&str]| labels.iter().map(|label| (*label).to_owned()).collect();
    let words = |words: &ordy_declarations::Words| {
        [
            &words.reads,
            &words.publishes,
            &words.layers,
            &words.levels,
            &words.exhaustive,
        ]
        .into_iter()
        .cloned()
        .collect::<Vec<_>>()
    };
    let mut told = words(&units.why);
    told.extend(words(&units.fix));
    Said {
        shape: (
            units.matched.clone(),
            units.name.clone(),
            units.layers.iter().map(level).collect(),
            units.levels.iter().map(level).collect(),
        ),
        when: (units.when_layers.map(point), units.when_levels.map(point)),
        mechanisms: [
            labels(&units.mechanisms.layers),
            labels(&units.mechanisms.levels),
            labels(&units.mechanisms.reads),
            labels(&units.mechanisms.publishes),
        ],
        grants: (
            units.reads.clone(),
            units.publishes.clone(),
            units.open,
            units.exhaustive.clone(),
        ),
        published_to: units
            .publishes_to
            .iter()
            .map(|entry| (entry.path.clone(), entry.to.clone()))
            .collect(),
        told: (
            match units.mode {
                Mode::Report => "report",
                Mode::Hold => "hold",
                Mode::HoldPossible => "hold possible",
            },
            told,
            units.place.line,
        ),
        inherited: units.inherited.as_ref().map(|held| {
            (
                held.name.clone(),
                held.place.line,
                held.code.clone(),
                held.homes.clone(),
                [
                    usize::from(held.layers),
                    usize::from(held.exhaustive),
                    held.reads,
                    held.publishes,
                    held.publishes_to,
                ],
                format!("{:?}", held.mode),
            )
        }),
    }
}

/// Returns what the model reads of a `[[units]]`.
fn drawn_said(units: &drawn::Units) -> Said {
    let level = |level: &drawn::Level| (level.members.clone(), level.open);
    let words = |words: &drawn::Each<Option<String>>| {
        [
            &words.reads,
            &words.publishes,
            &words.layers,
            &words.levels,
            &words.exhaustive,
        ]
        .into_iter()
        .cloned()
        .collect::<Vec<_>>()
    };
    let mut told = words(&units.why);
    told.extend(words(&units.fix));
    let labels = &units.mechanisms;
    Said {
        shape: (
            units.matched.clone(),
            units.name.clone(),
            units.layers.iter().map(level).collect(),
            units.levels.iter().map(level).collect(),
        ),
        when: (
            units.when_layers.map(drawn_point),
            units.when_levels.map(drawn_point),
        ),
        mechanisms: [
            labels.layers.clone(),
            labels.levels.clone(),
            labels.reads.clone(),
            labels.publishes.clone(),
        ],
        grants: (
            units.reads.clone(),
            units.publishes.clone(),
            units.open,
            units.exhaustive.clone(),
        ),
        published_to: units.publishes_to.clone(),
        told: (
            match units.mode {
                drawn::Mode::Report => "report",
                drawn::Mode::Hold => "hold",
                drawn::Mode::HoldPossible => "hold possible",
            },
            told,
            units.line,
        ),
        inherited: units.inherited.as_ref().map(|held| {
            (
                held.name.clone(),
                held.line,
                held.code.clone(),
                held.homes.clone(),
                [
                    usize::from(held.layers),
                    usize::from(held.exhaustive),
                    held.reads,
                    held.publishes,
                    held.publishes_to,
                ],
                format!("{:?}", held.mode),
            )
        }),
    }
}

/// Returns the model's word for what a finding of the engine `says`, of
/// those that the engine's units make on paths alone; none for what a
/// grant is on a graph.
fn says(says: &Says) -> Option<drawn::Says> {
    match says {
        Says::MatchesNothing(_, pattern) => Some(drawn::Says::MatchesNothing(pattern.clone())),
        Says::NotExhaustive(path) => Some(drawn::Says::NotExhaustive(path.clone())),
        Says::SameName(unit) => Some(drawn::Says::SameName(unit.clone())),
        Says::Unused { .. } | Says::Overridden { .. } => None,
    }
}

/// Returns the finding `found` in the model's words.
fn found(found: &Found) -> Option<drawn::Found> {
    Some(drawn::Found {
        line: found.place.line,
        code: found.code.clone(),
        says: says(&found.says)?,
    })
}

/// Returns `grant`, an engine's grant, as the model writes it: its line,
/// its match, its entry, its unit, its rule, and its two sets in their
/// canonical forms.
fn grant(grant: &Granted) -> (u32, String, String, String, String, String, String) {
    let entry = match &grant.entry {
        Grants::Reads(text) => format!("reads {text}"),
        Grants::Publishes(text) => format!("publishes {text}"),
        Grants::PublishesTo(text) => format!("publishes to {text}"),
    };
    (
        grant.place.line,
        grant.echoed.clone(),
        entry,
        grant.unit.clone(),
        grant.rule.clone(),
        grant.from.to_string(),
        grant.to.to_string(),
    )
}

/// Returns `granted`, a model's grant, as [`grant`] writes an engine's.
fn drawn_grant(granted: &drawn::Granted) -> (u32, String, String, String, String, String, String) {
    let entry = match &granted.entry {
        drawn::Grants::Reads(text) => format!("reads {text}"),
        drawn::Grants::Publishes(text) => format!("publishes {text}"),
        drawn::Grants::PublishesTo(text) => format!("publishes to {text}"),
    };
    let canonical = |set| selector(set).map_or_else(String::new, |set| set.to_string());
    (
        granted.line,
        granted.echoed.clone(),
        entry,
        granted.unit.clone(),
        granted.rule.clone(),
        canonical(&granted.from),
        canonical(&granted.to),
    )
}

/// A unit as both sides write it: its name, its path and the paths of its
/// files.
type Written = (String, String, Vec<String>);

/// Returns the engine's `units`, on a head whose files are at `paths`, as
/// the model writes its own.
fn units_with_files(units: &[ordy_declarations::Unit], paths: &[String]) -> Vec<Written> {
    let written = |unit: &ordy_declarations::Unit| {
        let files = unit.files.iter().filter_map(|at| paths.get(*at).cloned());
        (unit.name.clone(), unit.path.clone(), files.collect())
    };
    units.iter().map(written).collect()
}

/// Returns the model's `units`, each with its files.
fn drawn_units(units: &[drawn::Unit]) -> Vec<Written> {
    let written = |unit: &drawn::Unit| (unit.name.clone(), unit.path.clone(), unit.files.clone());
    units.iter().map(written).collect()
}

/// Asserts that what the engine reads of `drawn`, `here`, and makes of it on
/// a head whose files are at `paths` is what the model reads, `expected`,
/// and makes: the units read with what their templates give them, the
/// templates, the units made with their files, the rules, those judged on
/// no graph with their units, the findings and the grants; and returns
/// what the engine makes, with its findings in the model's words.
fn held_equal(
    seed: u64,
    (drawn, paths): (&drawn::Table, &[String]),
    (found_here, expected): (&ordy_declarations::Declarations, &drawn::Declarations),
) -> (
    ordy_declarations::Resolved,
    std::collections::BTreeSet<drawn::Found>,
) {
    let here: Vec<Said> = found_here.units.iter().map(said).collect();
    let by_model: Vec<Said> = expected.units.iter().map(drawn_said).collect();
    assert_eq!(here, by_model, "seed {seed}");
    let templates: Vec<Templated> = found_here.templates.iter().map(template).collect();
    let templates_by_model: Vec<Templated> =
        expected.templates.iter().map(drawn_template).collect();
    assert_eq!(templates, templates_by_model, "seed {seed}: {drawn:?}");
    let borrowed: Vec<&str> = paths.iter().map(String::as_str).collect();
    let made = resolve(found_here, &borrowed);
    let by_model = drawn::resolve(expected, paths);
    assert_eq!(
        units_with_files(&made.units, paths),
        drawn_units(&by_model.units),
        "seed {seed}: {drawn:?}"
    );
    let declared = |declared: &[drawn::Declaration]| -> Option<Vec<_>> {
        declared.iter().map(declaration).collect()
    };
    assert_eq!(
        Some(made.rules.clone()),
        declared(&by_model.rules),
        "seed {seed}: {drawn:?}"
    );
    let refused_here: Option<Vec<_>> = made
        .refused
        .iter()
        .map(|refused| Some((refused.declaration.clone(), refused.unit.clone())))
        .collect();
    let refused_by_model: Option<Vec<_>> = by_model
        .refused
        .iter()
        .map(|(rule, unit)| Some((declaration(rule)?, unit.clone())))
        .collect();
    assert_eq!(refused_here, refused_by_model, "seed {seed}");
    let findings: std::collections::BTreeSet<drawn::Found> =
        made.found.iter().filter_map(found).collect();
    assert_eq!(findings, by_model.found, "seed {seed}: {drawn:?}");
    let grants: Vec<_> = made.grants.iter().map(grant).collect();
    let grants_by_model: Vec<_> = by_model.grants.iter().map(drawn_grant).collect();
    assert_eq!(grants, grants_by_model, "seed {seed}: {drawn:?}");
    (made, findings)
}

/// What a configuration of `[[units]]` declares, and what it makes on a head's files, are what the model reads and makes of them; one that the model refuses is refused at the line of the model's refusing fault, for a fault that the model finds there.
///
/// Scenario: over the seeds 0 to 1999, a head of `strategy::paths` and a configuration of `strategy::units_document` are drawn, and both readings are given them.
///
/// Expected behavior:
/// - each is read by both, or refused by both, at one line for one fault;
/// - each `[[units]]` read says what the model's says, with what its template gives it, and each template, its rules and its limits are the model's;
/// - the units, with their files, the structural rules and those that templates give, those judged on no graph with their units, the findings of the declarations and the grants of each entry are the model's;
/// - enough of each kind is drawn: refusals, rules, rules judged on no graph, each finding, grants, rules that publish to a `to`, rules that templates give and findings of what of a template names nothing.
#[test]
fn units_are_read_and_made_on_a_head_as_the_model_reads_and_makes_them() {
    let (mut refused, mut rules, mut tangled) = (0, 0, 0);
    let (mut granted, mut published_to) = (0, 0);
    let (mut given, mut parts) = (0, 0);
    let mut kinds = [0; 3];
    for seed in SEEDS {
        let mut random = Random::new(seed);
        let paths = drawn_paths(&mut random);
        let drawn = units_document(&mut random);

        let read_here = read(&table(&drawn), "ordy.toml");

        let (found_here, expected) = match (read_here, drawn::read(&drawn)) {
            (Ok(here), Ok(expected)) => (here, expected),
            (Err(fault), Err(faults)) => {
                refused += 1;
                let first = drawn::refusing(&faults).unwrap().line;
                let told = drawn::Fault {
                    line: fault.line,
                    wrong: wrong(&fault.reason),
                };
                assert_eq!(fault.line, first, "seed {seed}: {drawn:?}, {faults:?}");
                assert!(faults.contains(&told), "seed {seed}: {told:?}, {faults:?}");
                continue;
            }
            (here, expected) => panic!("seed {seed}: {drawn:?}: {here:?}, {expected:?}"),
        };
        let (made, findings) = held_equal(seed, (&drawn, &paths), (&found_here, &expected));
        granted += made.grants.len();
        let with_to = made.rules.iter().filter(|rule| {
            matches!(&rule.rule.form, rules::Form::Forbid { granted, .. } if !granted.is_empty())
        });
        published_to += with_to.count();
        let (instances, of_templates) = templated(&found_here, &made);
        given += instances;
        parts += of_templates;
        rules += made.rules.len();
        tangled += made.refused.len();
        for finding in &findings {
            let kind = match finding.says {
                drawn::Says::MatchesNothing(_) => 0,
                drawn::Says::NotExhaustive(_) => 1,
                drawn::Says::SameName(_) => 2,
            };
            if let Some(count) = kinds.get_mut(kind) {
                *count += 1;
            }
        }
    }
    assert!(refused > 200, "{refused}");
    assert!(rules > 5000 && tangled > 100, "{rules}, {tangled}");
    assert!(kinds.iter().all(|count| *count > 500), "{kinds:?}");
    assert!(
        granted > 2500 && published_to > 300,
        "{granted}, {published_to}"
    );
    assert!(given > 1000 && parts > 300, "{given}, {parts}");
}

/// Returns what `declarations` make on a head whose files are at `paths`, with no line: its units with their files, its rules and those judged on no graph, each in the order of its text, and its findings.
fn made_unlined(
    declarations: &ordy_declarations::Declarations,
    paths: &[&str],
) -> Vec<Vec<String>> {
    let made = resolve(declarations, paths);
    let unlined = |rule: &rules::Declaration| {
        let mut rule = rule.clone();
        rule.place = None;
        format!("{rule:?}")
    };
    let mut parts: Vec<Vec<String>> = vec![
        made.units.iter().map(|unit| format!("{unit:?}")).collect(),
        made.rules.iter().map(unlined).collect(),
        made.refused
            .iter()
            .map(|refused| unlined(&refused.declaration))
            .collect(),
        made.found
            .iter()
            .map(|found| format!("{} {:?}", found.code, found.says))
            .collect(),
    ];
    for part in &mut parts {
        part.sort();
        part.dedup();
    }
    parts
}

/// The units, the rules and the findings that a configuration's `[[units]]` and templates make do not depend on the order in which it writes them (13.11 and 14.8 of `docs/spec/rules.md`).
///
/// Scenario: over the seeds 0 to 2999, a head of `strategy::paths` and a configuration of `strategy::units_document` are drawn, and the configuration is read again with its `[[units]]` and its templates in another order, each on the line of its new place.
///
/// Expected behavior:
/// - each is read, or refused, as the other is;
/// - read, both make the same units with the same files, the same rules, the same rules judged on no graph and the same findings, but for their lines.
#[test]
fn what_units_make_does_not_depend_on_the_order_of_their_declarations() {
    let mut moved = 0;
    for seed in 0..3000 {
        let mut random = Random::new(seed);
        let paths = drawn_paths(&mut random);
        let drawn = units_document(&mut random);
        let mut shuffled = drawn.clone();
        for entry in &mut shuffled.entries {
            match &mut entry.value {
                drawn::Value::List(items) => random.shuffle(items),
                drawn::Value::Table(templates) => random.shuffle(&mut templates.entries),
                drawn::Value::Text(_)
                | drawn::Value::Whole(_)
                | drawn::Value::Boolean(_)
                | drawn::Value::Other => {}
            }
        }
        let shuffled = model::laws::lined(&shuffled);
        let borrowed: Vec<&str> = paths.iter().map(String::as_str).collect();

        let (first, again) = (
            read(&table(&drawn), "ordy.toml"),
            read(&table(&shuffled), "ordy.toml"),
        );

        let (Ok(first), Ok(again)) = (first.as_ref(), again.as_ref()) else {
            assert_eq!(first.is_ok(), again.is_ok(), "seed {seed}: {drawn:?}");
            continue;
        };
        moved += usize::from(drawn != shuffled);
        assert_eq!(
            made_unlined(first, &borrowed),
            made_unlined(again, &borrowed),
            "seed {seed}: {drawn:?}"
        );
    }
    assert!(moved > 400, "{moved}");
}
