// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the failed cases of a `JUnit` report, as nextest writes it, and how
//! long each case ran and how it ended, with `quick-xml`'s reader of events.
//!
//! A case is a `<testcase>`; it failed when it holds a `<failure>` or an
//! `<error>`, whose `message`, `type` and text, CDATA and references
//! included, are kept as the report says them.

use std::borrow::Cow;
use std::error::Error;
use std::iter::successors;
use std::time::Duration;

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};

/// Holds one test that failed or could not run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Failed {
    /// The case's `classname`: nextest's binary.
    pub class: String,
    /// The case's `name`.
    pub name: String,
    /// The failure's `message`.
    pub message: String,
    /// The failure's `type`: nextest's `test timeout` for a test that it
    /// ended at the bound of its profile.
    pub kind: String,
    /// The failure's text: the output or the traceback.
    pub text: String,
    /// How long the case ran, where the report gives it ([`Timed::took`]).
    pub took: Option<Duration>,
}

/// Where the reader stands inside a case.
enum Inside {
    /// In no case.
    Nothing,
    /// In a case that has shown no failure yet.
    Case(Failed),
    /// In a case's `<failure>` or `<error>`, gathering its text.
    Failure(Failed),
    /// In a case, after its failure.
    FailedCase(Failed),
}

/// Returns every case of `xml` that holds a `<failure>` or an `<error>`.
///
/// # Errors
///
/// Returns the reader's reason, with its position, when `xml` is not well
/// formed.
pub fn failed(xml: &str) -> Result<Vec<Failed>, String> {
    let mut reader = Reader::from_str(xml);
    let mut found = Vec::new();
    let mut inside = Inside::Nothing;
    loop {
        let event = reader.read_event().map_err(|error| {
            format!(
                "the report is not well formed at byte {}: {}",
                reader.error_position(),
                with_causes(&error)
            )
        })?;
        inside = match (inside, event) {
            (_, Event::Eof) => return Ok(found),
            (Inside::Nothing, Event::Start(tag)) if is(&tag, "testcase") => {
                Inside::Case(case(&tag)?)
            }
            (Inside::Case(case), Event::Start(tag)) if is_failure(&tag) => {
                Inside::Failure(with_failure(case, &tag)?)
            }
            (Inside::Case(case), Event::Empty(tag)) if is_failure(&tag) => {
                Inside::FailedCase(with_failure(case, &tag)?)
            }
            (Inside::Failure(mut case), Event::Text(text)) => {
                case.text.push_str(&text.xml10_content());
                Inside::Failure(case)
            }
            (Inside::Failure(mut case), Event::CData(data)) => {
                case.text.push_str(&data.xml10_content());
                Inside::Failure(case)
            }
            (Inside::Failure(mut case), Event::GeneralRef(reference)) => {
                case.text.push_str(&resolve(&reference)?);
                Inside::Failure(case)
            }
            (Inside::Failure(case), Event::End(_)) => Inside::FailedCase(case),
            (Inside::FailedCase(case), Event::End(tag)) if tag.name().as_ref() == "testcase" => {
                found.push(case);
                Inside::Nothing
            }
            (Inside::Case(_), Event::End(tag)) if tag.name().as_ref() == "testcase" => {
                Inside::Nothing
            }
            // Every other event, such as a passed case's empty tag, the
            // suites around the cases or a case's captured output, carries
            // nothing that a failed case is read from.
            (state, _) => state,
        };
    }
}

fn is(tag: &BytesStart<'_>, name: &str) -> bool {
    tag.name().as_ref() == name
}

fn is_failure(tag: &BytesStart<'_>) -> bool {
    is(tag, "failure") || is(tag, "error")
}

fn case(tag: &BytesStart<'_>) -> Result<Failed, String> {
    Ok(Failed {
        class: attribute(tag, "classname")?.unwrap_or_default(),
        name: attribute(tag, "name")?.unwrap_or_default(),
        took: took(tag)?,
        ..Failed::default()
    })
}

fn with_failure(mut case: Failed, tag: &BytesStart<'_>) -> Result<Failed, String> {
    case.message = attribute(tag, "message")?.unwrap_or_default();
    case.kind = attribute(tag, "type")?.unwrap_or_default();
    Ok(case)
}

/// The value of one attribute, its references resolved.
fn attribute(tag: &BytesStart<'_>, name: &str) -> Result<Option<String>, String> {
    let found = tag.try_get_attribute(name).map_err(|error| {
        format!(
            "the attribute `{name}` cannot be read: {}",
            with_causes(&error)
        )
    })?;
    found
        .map(|value| {
            value
                .normalized_value(XmlVersion::Implicit1_0)
                .map(Cow::into_owned)
                .map_err(|error| {
                    format!(
                        "the attribute `{name}` cannot be read: {}",
                        with_causes(&error)
                    )
                })
        })
        .transpose()
}

/// The time of the case that `tag` opens: none where the report gives none,
/// or one that is not a number of seconds.
fn took(tag: &BytesStart<'_>) -> Result<Option<Duration>, String> {
    Ok(attribute(tag, "time")?
        .and_then(|time| time.parse::<f64>().ok())
        .and_then(|seconds| Duration::try_from_secs_f64(seconds).ok()))
}

/// Names how a case of a report ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End {
    /// It passed: the report holds nothing against it.
    #[default]
    Passed,
    /// It failed, or what it needs did: it holds a `<failure>` or an
    /// `<error>`.
    Failed,
    /// It was skipped, or failed as it was expected to: it holds a
    /// `<skipped>`.
    Skipped,
}

/// Holds how long one case of a report ran, and how it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timed {
    /// The case's `classname`: nextest's binary.
    pub class: String,
    /// The case's `name`.
    pub name: String,
    /// The case's `time`, which the report gives in seconds.
    pub took: Duration,
    /// How the case ended.
    pub end: End,
}

/// Returns every case of `xml` that gives its time, however it ended. A time
/// that is not a number of seconds is as if the report had given none.
///
/// # Errors
///
/// Returns the reader's reason, with its position, when `xml` is not well
/// formed.
pub fn timed(xml: &str) -> Result<Vec<Timed>, String> {
    let mut reader = Reader::from_str(xml);
    let mut found = Vec::new();
    // The case that the reader stands in, where it gives its time.
    let mut inside: Option<Timed> = None;
    loop {
        let event = reader.read_event().map_err(|error| {
            format!(
                "the report is not well formed at byte {}: {}",
                reader.error_position(),
                with_causes(&error)
            )
        })?;
        match event {
            Event::Eof => return Ok(found),
            Event::Empty(tag) if is(&tag, "testcase") => found.extend(timed_case(&tag)?),
            Event::Start(tag) if is(&tag, "testcase") => inside = timed_case(&tag)?,
            Event::Start(tag) | Event::Empty(tag) => {
                if let Some(case) = &mut inside {
                    if is_failure(&tag) {
                        case.end = End::Failed;
                    } else if is(&tag, "skipped") {
                        case.end = End::Skipped;
                    }
                }
            }
            Event::End(tag) if tag.name().as_ref() == "testcase" => found.extend(inside.take()),
            // None of the rest carries a case's time, or how it ended.
            Event::End(_)
            | Event::Text(_)
            | Event::CData(_)
            | Event::Comment(_)
            | Event::Decl(_)
            | Event::PI(_)
            | Event::DocType(_)
            | Event::GeneralRef(_) => {}
        }
    }
}

/// The case that `tag` opens, passed until it holds what says otherwise;
/// none where the report gives it no time.
fn timed_case(tag: &BytesStart<'_>) -> Result<Option<Timed>, String> {
    let Some(took) = took(tag)? else {
        return Ok(None);
    };
    Ok(Some(Timed {
        class: attribute(tag, "classname")?.unwrap_or_default(),
        name: attribute(tag, "name")?.unwrap_or_default(),
        took,
        end: End::Passed,
    }))
}

/// The text of a reference in a failure's text: one of XML's five named
/// entities, or a numbered character.
fn resolve(reference: &BytesRef<'_>) -> Result<String, String> {
    let name = reference.xml10_content();
    if let Some(text) = resolve_predefined_entity(&name) {
        return Ok(text.to_owned());
    }
    match reference.resolve_char_ref() {
        Ok(Some(character)) => Ok(character.to_string()),
        Ok(None) => Err(format!("the report names the unknown entity `&{name};`")),
        Err(error) => Err(format!(
            "the report holds the reference `&{name};`, which is no character: {}",
            with_causes(&error)
        )),
    }
}

/// Returns what `error` says, then what each of its causes says: the reader's
/// error prints its kind alone, and its cause holds what stands wrong.
pub(crate) fn with_causes(error: &dyn Error) -> String {
    successors(Some(error), |&error| error.source())
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(": ")
}

#[cfg(test)]
mod tests;
