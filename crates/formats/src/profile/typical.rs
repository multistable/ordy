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
    },
    /// Why it is not known, in the place of the quartiles (13.5).
    Unknown(Unknown),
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

/// Returns `impact` as a JSON value: `changes` and `tests`, then the three quartiles or `why` in their place.
pub(super) fn value(impact: &Typical) -> Value {
    let mut fields = Map::new();
    fields.insert("changes".to_owned(), json!(impact.changes));
    fields.insert("tests".to_owned(), json!(impact.tests));
    match &impact.affect {
        Affect::Quartiles {
            lower_quartile,
            median,
            upper_quartile,
        } => {
            fields.insert("lower_quartile".to_owned(), json!(lower_quartile));
            fields.insert("median".to_owned(), json!(median));
            fields.insert("upper_quartile".to_owned(), json!(upper_quartile));
        }
        Affect::Unknown(why) => {
            fields.insert("why".to_owned(), json!(why.word()));
        }
    }
    Value::Object(fields)
}

/// Returns what `fields` state of a typical change, nothing where they state none, held together and to `test_files`, how many test files the graph holds: whole numbers of changes and of tests, no more tests than test files; and three quartiles, the least first, none more than the tests, over one change and one test at least, or a word that is not empty in their place, `no_tests` beside no test alone.
pub(super) fn impact(
    fields: &Map<String, Value>,
    test_files: u64,
) -> Result<Option<Typical>, ProfileError> {
    if !fields.contains_key("impact") {
        return Ok(None);
    }
    let part = object(fields, "impact", "impact")?;
    let changes = count(part, "changes", "impact.changes")?;
    let tests = count(part, "tests", "impact.tests")?;
    if tests > test_files {
        return Err(refuse(
            "impact.tests",
            "no more test modules than `files.test` counts",
        ));
    }
    let quartiles = ["lower_quartile", "median", "upper_quartile"];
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
        if why == Unknown::NoTests && tests != 0 {
            return Err(refuse("impact.why", "`no_tests` beside no test alone"));
        }
        Affect::Unknown(why)
    } else {
        let lower_quartile = count(part, "lower_quartile", "impact.lower_quartile")?;
        let median = count(part, "median", "impact.median")?;
        let upper_quartile = count(part, "upper_quartile", "impact.upper_quartile")?;
        if !(lower_quartile <= median && median <= upper_quartile && upper_quartile <= tests)
            || changes == 0
            || tests == 0
        {
            return Err(refuse(
                "impact",
                "quartiles, the least first, none more than `tests`, of one change and one test at least",
            ));
        }
        Affect::Quartiles {
            lower_quartile,
            median,
            upper_quartile,
        }
    };
    Ok(Some(Typical {
        changes,
        tests,
        affect,
    }))
}
