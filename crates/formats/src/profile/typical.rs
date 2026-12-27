// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a profile says of a typical change, how many tests it can affect or why that is not known, and of one without what a cut takes: as a reader holds it, its JSON value, and how it is read (section 13 of `docs/spec/profile.md`).

use serde_json::{Map, Value, json};

use super::read::{ProfileError, count, object, refuse};

/// What a profile says of a typical change (13.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typical {
    /// How many changes were read: the last that touch a source file.
    pub changes: u64,
    /// How many test modules the graph holds.
    pub tests: u64,
    /// How many tests a typical change can affect, or why that is not known.
    pub affect: Affect,
}

/// How many tests a typical change can affect, or why that is not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Affect {
    /// The quartiles of how many tests each change can affect, each one change's own count (13.4).
    Quartiles {
        /// The count at a quarter of the changes, from the least.
        lower_quartile: u64,
        /// The count at half of them.
        median: u64,
        /// The count at three quarters of them.
        upper_quartile: u64,
        /// The counts of all of them, added, where the profile gives it: their average, once divided by `changes` (13.4).
        sum: Option<u64>,
        /// The quartiles of how many of them load one of each change's files as soon as they load.
        at_import: AtImport,
    },
    /// Why it is not known, in the place of the quartiles (13.5).
    Unknown(Unknown),
}

/// The quartiles of how many tests load one of each change's files as soon as they load, each one change's own count (13.3, 13.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtImport {
    /// The count at a quarter of the changes, from the least.
    pub lower_quartile: u64,
    /// The count at half of them.
    pub median: u64,
    /// The count at three quarters of them.
    pub upper_quartile: u64,
    /// The counts of all of them, added, where the profile gives it.
    pub sum: Option<u64>,
}

/// What a profile says of a typical change without what `--cut` takes, of the same changes and tests (13.8 to 13.12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assumed {
    /// The first set, as it was given.
    pub from: String,
    /// The second set, as it was given.
    pub to: String,
    /// How many imports the cut takes (13.10).
    pub imports: u64,
    /// The typical change without what the cut takes.
    pub impact: Typical,
}

/// Why a typical change is not known: of an open set, so that a reader takes a word that it does not know (13.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unknown {
    /// `no_tests`: the graph holds no test module.
    NoTests,
    /// `cut`: the history cannot be read further here, before ten changes.
    Cut,
    /// `few`: fewer than ten changes were found.
    Few,
    /// A word that this version does not know.
    Other(String),
}

impl Unknown {
    /// Returns the word that a profile writes.
    #[must_use]
    pub fn word(&self) -> &str {
        match self {
            Self::NoTests => "no_tests",
            Self::Cut => "cut",
            Self::Few => "few",
            Self::Other(word) => word,
        }
    }
}

/// Returns `quartiles`, then `sum` where there is one, as the fields of a JSON object.
fn quartiles([lower, median, upper]: [u64; 3], sum: Option<u64>) -> Map<String, Value> {
    let mut fields = Map::new();
    fields.insert("lower_quartile".to_owned(), json!(lower));
    fields.insert("median".to_owned(), json!(median));
    fields.insert("upper_quartile".to_owned(), json!(upper));
    if let Some(sum) = sum {
        fields.insert("sum".to_owned(), json!(sum));
    }
    fields
}

/// Returns `impact` as a JSON value: `changes` and `tests`, then the three quartiles, their sum and `at_import`, or `why` in their place.
pub(super) fn value(impact: &Typical) -> Value {
    let mut fields = Map::new();
    fields.insert("changes".to_owned(), json!(impact.changes));
    fields.insert("tests".to_owned(), json!(impact.tests));
    match &impact.affect {
        Affect::Quartiles {
            lower_quartile,
            median,
            upper_quartile,
            sum,
            at_import,
        } => {
            fields.extend(quartiles([*lower_quartile, *median, *upper_quartile], *sum));
            let at = &at_import;
            let at = quartiles([at.lower_quartile, at.median, at.upper_quartile], at.sum);
            fields.insert("at_import".to_owned(), Value::Object(at));
        }
        Affect::Unknown(why) => {
            fields.insert("why".to_owned(), json!(why.word()));
        }
    }
    Value::Object(fields)
}

/// Returns `assumed` as a JSON value: `from`, `to`, `imports`, then its `impact`.
pub(super) fn assumed_value(assumed: &Assumed) -> Value {
    let impact = value(&assumed.impact);
    json!({ "from": assumed.from, "to": assumed.to, "imports": assumed.imports, "impact": impact })
}

/// Returns the whole number at `sum` of `part`, nothing where it states none.
fn sum(part: &Map<String, Value>, field: &'static str) -> Result<Option<u64>, ProfileError> {
    part.get("sum")
        .map(|_| count(part, "sum", field))
        .transpose()
}

/// Returns what `fields` state of a typical change, nothing where they state none. They state whole numbers of changes and of tests, and then either a word that is not empty or six quartiles: three, the least first, none more than the tests, and three in `at_import`, the least first, each no more than its own of the first three; each three with a whole number `sum` beside them, or none.
pub(super) fn impact(fields: &Map<String, Value>) -> Result<Option<Typical>, ProfileError> {
    if !fields.contains_key("impact") {
        return Ok(None);
    }
    let part = object(fields, "impact", "impact")?;
    let changes = count(part, "changes", "impact.changes")?;
    let tests = count(part, "tests", "impact.tests")?;
    let quartiles = ["lower_quartile", "median", "upper_quartile", "at_import"];
    let affect = if let Some(why) = part.get("why") {
        let word = why.as_str().filter(|word| !word.is_empty());
        let why = word.ok_or(refuse("impact.why", "a word that is not empty"))?;
        let why = [Unknown::NoTests, Unknown::Cut, Unknown::Few]
            .into_iter()
            .find(|known| known.word() == why)
            .unwrap_or_else(|| Unknown::Other(why.to_owned()));
        if quartiles
            .iter()
            .any(|quartile| part.contains_key(*quartile))
        {
            return Err(refuse("impact", "a `why` in the place of the quartiles"));
        }
        Affect::Unknown(why)
    } else {
        let lower_quartile = count(part, "lower_quartile", "impact.lower_quartile")?;
        let median = count(part, "median", "impact.median")?;
        let upper_quartile = count(part, "upper_quartile", "impact.upper_quartile")?;
        let sum_of_all = sum(part, "impact.sum")?;
        let at = object(part, "at_import", "impact.at_import")?;
        let low = count(at, "lower_quartile", "impact.at_import.lower_quartile")?;
        let middle = count(at, "median", "impact.at_import.median")?;
        let high = count(at, "upper_quartile", "impact.at_import.upper_quartile")?;
        let sorted = [low, middle, high].is_sorted()
            && [lower_quartile, median, upper_quartile, tests].is_sorted();
        if !(sorted && low <= lower_quartile && middle <= median && high <= upper_quartile) {
            return Err(refuse(
                "impact",
                "quartiles, the least first, none more than `tests`, and each of `at_import` none more than its own of the three",
            ));
        }
        Affect::Quartiles {
            lower_quartile,
            median,
            upper_quartile,
            sum: sum_of_all,
            at_import: AtImport {
                lower_quartile: low,
                median: middle,
                upper_quartile: high,
                sum: sum(at, "impact.at_import.sum")?,
            },
        }
    };
    Ok(Some(Typical {
        changes,
        tests,
        affect,
    }))
}

/// Returns what `fields` state of a typical change without what a cut takes, nothing where they state none: two texts that are not empty, a whole number of imports, and an `impact` of the shape of the profile's own, held to nothing of it (2.19).
pub(super) fn assumed(fields: &Map<String, Value>) -> Result<Option<Assumed>, ProfileError> {
    if !fields.contains_key("assumed") {
        return Ok(None);
    }
    let part = object(fields, "assumed", "assumed")?;
    let text = |key: &str, field| {
        let text = part
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty());
        text.map(str::to_owned)
            .ok_or(refuse(field, "a text that is not empty"))
    };
    let shape = "an `impact` of the shape of the profile's own";
    let impact = impact(part)
        .ok()
        .flatten()
        .ok_or(refuse("assumed.impact", shape))?;
    Ok(Some(Assumed {
        from: text("from", "assumed.from")?,
        to: text("to", "assumed.to")?,
        imports: count(part, "imports", "assumed.imports")?,
        impact,
    }))
}
