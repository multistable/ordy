// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a profile says of a typical change, how many tests it can affect or why that is not known: as a reader holds it, its JSON value, and how it is read (section 13 of `docs/spec/profile.md`).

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

/// Returns `impact` as a JSON value: `changes` and `tests`, then the three quartiles and `at_import`, or `why` in their place.
pub(super) fn value(impact: &Typical) -> Value {
    let mut fields = Map::new();
    fields.insert("changes".to_owned(), json!(impact.changes));
    fields.insert("tests".to_owned(), json!(impact.tests));
    match &impact.affect {
        Affect::Quartiles {
            lower_quartile,
            median,
            upper_quartile,
            at_import,
        } => {
            fields.insert("lower_quartile".to_owned(), json!(lower_quartile));
            fields.insert("median".to_owned(), json!(median));
            fields.insert("upper_quartile".to_owned(), json!(upper_quartile));
            let at = json!({ "lower_quartile": at_import.lower_quartile, "median": at_import.median, "upper_quartile": at_import.upper_quartile });
            fields.insert("at_import".to_owned(), at);
        }
        Affect::Unknown(why) => {
            fields.insert("why".to_owned(), json!(why.word()));
        }
    }
    Value::Object(fields)
}

/// Returns what `fields` state of a typical change, nothing where they state none. They state whole numbers of changes and of tests, and then either a word that is not empty or six quartiles: three, the least first, none more than the tests, and three in `at_import`, the least first, each no more than its own of the first three.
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
            at_import: AtImport {
                lower_quartile: low,
                median: middle,
                upper_quartile: high,
            },
        }
    };
    Ok(Some(Typical {
        changes,
        tests,
        affect,
    }))
}
