// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each field of a contract parsed as import-linter 2.15's field class parses it, and the values that they give.

use crate::ini::strip;
use crate::options::Raw;

/// Why a field's value is refused, in import-linter's words.
pub(crate) type Refused = String;

/// A module expression: a dotted name whose parts may be `*`, one part,
/// or `**`, one part or more.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Expression(pub String);

/// An import expression: an importer and an imported module expression.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Import {
    /// The expression of the importing module.
    pub(crate) importer: Expression,
    /// The expression of the imported module.
    pub(crate) imported: Expression,
}

/// What import-linter does with an ignored import that matches no import.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Alerting {
    /// The contract is refused: `error`, the default.
    Error,
    /// A warning is told: `warn`.
    Warn,
    /// Nothing is told: `none`.
    Silent,
}

/// One element of a layer, by its name below its container.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Tail {
    /// Its name.
    pub(crate) name: String,
    /// Whether it may be absent: written in brackets.
    pub(crate) optional: bool,
}

/// A layer: its elements, and whether they are independent of each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Layer {
    /// Its elements, in the order written.
    pub(crate) tails: Vec<Tail>,
    /// Whether no element may import another: elements split by `|`, or
    /// one element; elements split by `:` may.
    pub(crate) independent: bool,
}

impl Expression {
    /// Returns the expression's parts.
    pub(crate) fn parts(&self) -> impl Iterator<Item = &str> {
        self.0.split('.')
    }

    /// Returns whether a part is a wildcard.
    #[must_use]
    pub(crate) fn is_wild(&self) -> bool {
        self.parts().any(|part| part == "*" || part == "**")
    }
}

/// Returns `raw` as one text.
///
/// # Errors
///
/// Where it is a list, or neither.
pub(crate) fn text(raw: &Raw) -> Result<String, Refused> {
    match raw {
        Raw::One(one) | Raw::Number(one) => Ok(one.clone()),
        Raw::Many(_) | Raw::Neither => {
            Err("Expected a single value, got multiple values.".to_owned())
        }
    }
}

/// Returns `raw` as a boolean, `true` or `false` in any case.
///
/// # Errors
///
/// Where it is no single value, or neither word.
pub(crate) fn boolean(raw: &Raw) -> Result<bool, Refused> {
    let value = text(raw)?;
    match value.to_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("Could not parse a boolean from '{value}'.")),
    }
}

/// Returns `raw` as a whole number no lower than `minimum`, as Python's
/// `int` reads it: a text with white space at either end, a sign, digits
/// and `_` between them; and a TOML number as `int` reads the value that
/// `tomllib` gives, an integer in any base as itself and a float cut
/// toward zero.
///
/// # Errors
///
/// Where it is no single value, no whole number, or lower.
pub(crate) fn whole(raw: &Raw, minimum: i64) -> Result<i64, Refused> {
    let value = text(raw)?;
    let parsed = match raw {
        Raw::Number(written) => toml_int(written),
        Raw::One(_) | Raw::Many(_) | Raw::Neither => python_int(strip(&value)),
    };
    let Some(number) = parsed else {
        return Err(format!("'{value}' is not an integer."));
    };
    if number < minimum {
        return Err(format!("Must be >= {minimum}."));
    }
    Ok(number)
}

/// Returns the whole number that Python's `int` reads from `digits`: a
/// sign, then digits with `_` between them; none for any other text.
fn python_int(digits: &str) -> Option<i64> {
    let (negative, digits) = match digits.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, digits.strip_prefix('+').unwrap_or(digits)),
    };
    let well_made = !digits.is_empty()
        && !digits.starts_with('_')
        && !digits.ends_with('_')
        && !digits.contains("__")
        && digits.chars().all(|c| c.is_ascii_digit() || c == '_');
    well_made
        .then(|| digits.replace('_', "").parse::<i64>().ok())
        .flatten()
        .map(|number| if negative { -number } else { number })
}

/// Returns the whole number that Python's `int` makes of the TOML number
/// `written`, as the port gives it: an integer, in base ten, as itself, and
/// a float that is finite cut toward zero; none for a float that is not, or
/// a date or a time.
fn toml_int(written: &str) -> Option<i64> {
    let digits = written.replace('_', "");
    if let Some(number) = python_int(&digits) {
        return Some(number);
    }
    let cut = digits
        .parse::<f64>()
        .ok()
        .filter(|float| float.is_finite())?
        .trunc();
    let fits = (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&cut);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the float is whole and within the range of an i64, which the line above asks"
    )]
    fits.then_some(cut as i64)
}

/// Returns `raw` as an alert level, the default where it is blank.
///
/// # Errors
///
/// Where it is no single value, or no level.
pub(crate) fn alerting(raw: &Raw) -> Result<Alerting, Refused> {
    let value = text(raw)?;
    match strip(&value) {
        "" | "error" => Ok(Alerting::Error),
        "warn" => Ok(Alerting::Warn),
        "none" => Ok(Alerting::Silent),
        other => Err(format!(
            "Invalid value '{other}': expected 'none', 'warn' or 'error'."
        )),
    }
}

/// Returns the items of `raw`, a list or one value taken as a list of one,
/// each blank item left out.
#[must_use]
pub(crate) fn items(raw: &Raw) -> Vec<String> {
    let all = match raw {
        Raw::One(one) | Raw::Number(one) => vec![one.clone()],
        Raw::Many(many) => many.clone(),
        Raw::Neither => Vec::new(),
    };
    all.into_iter()
        .filter(|item| !strip(item).is_empty())
        .collect()
}

/// Returns `text` as a module expression.
///
/// # Errors
///
/// Where a wildcard stands in part of a name, or two stand together as
/// import-linter refuses them.
pub(crate) fn expression(text: &str) -> Result<Expression, Refused> {
    let mut last: Option<&str> = None;
    for part in text.split('.') {
        if last == Some("**") && (part == "*" || part == "**") {
            return Err("A recursive wildcard cannot be followed by a wildcard.".to_owned());
        }
        if last == Some("*") && part == "**" {
            return Err("A wildcard cannot be followed by a recursive wildcard.".to_owned());
        }
        if part == "*" || part == "**" {
            last = Some(part);
            continue;
        }
        if part.contains('*') {
            return Err("A wildcard can only replace a whole module.".to_owned());
        }
        last = None;
    }
    Ok(Expression(text.to_owned()))
}

/// Returns `text` as an import expression, `importer -> imported`.
///
/// # Errors
///
/// Where it is not of that form, as one with an empty side or with a
/// second `->`, which 2.15 refuses through grimp and 2.18 in these words,
/// or where either side is no module expression.
pub(crate) fn import(text: &str) -> Result<Import, Refused> {
    let (from, to) = text.split_once("->").unwrap_or((text, ""));
    let (from, to) = (strip(from), strip(to));
    if from.is_empty() || to.is_empty() || to.contains("->") {
        return Err("Must be in the form \"package.importer -> package.imported\".".to_owned());
    }
    Ok(Import {
        importer: expression(from)?,
        imported: expression(to)?,
    })
}

/// Returns `text` as a layer: its elements split by `|` or by `:`, each
/// in brackets where it may be absent.
///
/// # Errors
///
/// Where it splits by both.
pub(crate) fn layer(text: &str) -> Result<Layer, Refused> {
    let (bar, colon) = (text.contains('|'), text.contains(':'));
    if bar && colon {
        return Err(
            "Layer cannot have a mixture of independent and non-independent elements.".to_owned(),
        );
    }
    let split: Vec<&str> = if bar {
        text.split('|').collect()
    } else if colon {
        text.split(':').collect()
    } else {
        vec![text]
    };
    let mut tails: Vec<Tail> = Vec::new();
    for raw in split.into_iter().map(strip) {
        let bracketed = raw
            .strip_prefix('(')
            .and_then(|rest| rest.strip_suffix(')'));
        let tail = Tail {
            name: bracketed.unwrap_or(raw).to_owned(),
            optional: bracketed.is_some(),
        };
        if !tails.contains(&tail) {
            tails.push(tail);
        }
    }
    Ok(Layer {
        tails,
        independent: !colon,
    })
}
