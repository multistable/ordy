// SPDX-License-Identifier: MIT OR Apache-2.0
//! The test files that the member holds, read from its folder and never
//! from what pytest collected, and the test files that a run's report
//! holds.
//!
//! The member holds every file under its folder that pytest takes for a test
//! file by its name, `test_*.py` or `*_test.py`, wherever it lies. Each one
//! that a run was asked for must hold a case of the run's report: a file
//! with no case was kept out of the run, whatever kept it out (an option, a
//! `conftest.py`, a folder that the project does not name), and is a
//! finding that names it.
//!
//! Not judged: one test that a hook drops from a file whose other tests
//! ran.

use std::collections::BTreeSet;
use std::path::Path;

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::Event;

use crate::context::Context;
use crate::finding::{Finding, relative};
use crate::stages::at_file;
use crate::stages::python::MEMBER;
use crate::stages::python::floor::On;
use crate::system::System;

/// Returns every test file of the member, from the member's folder, sorted.
/// A folder whose name opens with a dot, and `__pycache__`, are not read.
#[must_use]
pub fn files(context: &Context, system: &dyn System) -> Vec<String> {
    sources(context, system)
        .into_iter()
        .filter(|file| is_test(file))
        .collect()
}

/// Returns every Python file of the member, a test file or not, from the
/// member's folder, sorted: each file whose name ends in `.py`, and each
/// stub, whose name ends in `.pyi`. A folder whose name opens with a dot,
/// and `__pycache__`, are not read.
#[must_use]
pub fn sources(context: &Context, system: &dyn System) -> Vec<String> {
    let folder = context.root.join(MEMBER);
    let mut found = Vec::new();
    walk(system, &folder, &mut found);
    let mut files: Vec<String> = found
        .iter()
        .map(|file| relative(&file.to_string_lossy(), &folder))
        .filter(|file| is_source(file))
        .collect();
    files.sort();
    files
}

/// Returns whether the file at `path` is a Python source by its name: it
/// ends in `.py`, or in `.pyi`, a stub.
#[must_use]
pub fn is_source(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|ending| ending == "py" || ending == "pyi")
}

/// Returns whether pytest takes the file at `path` for a test file by its
/// name: `test_*.py` or `*_test.py`.
#[must_use]
pub fn is_test(path: &str) -> bool {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".py"))
        .is_some_and(|stem| stem.starts_with("test_") || stem.ends_with("_test"))
}

/// Returns the module that pytest names the test file at `file` by:
/// `tests.test_a` for `tests/test_a.py`.
#[must_use]
pub fn module(file: &str) -> String {
    file.trim_end_matches(".py").replace('/', ".")
}

/// Returns the file of `held` that the class of a case names:
/// `tests.test_a` is `tests/test_a.py`, and a class inside it adds its own
/// name.
#[must_use]
pub fn holding<'h>(class: &str, held: &'h [String]) -> Option<&'h String> {
    held.iter()
        .filter(|file| {
            class
                .strip_prefix(&module(file))
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        })
        .max_by_key(|file| file.len())
}

/// Gathers every file under `folder`. An entry that lists nothing is a file.
fn walk(system: &dyn System, folder: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in system.list(folder) {
        let hidden = entry.file_name().is_none_or(|name| {
            let name = name.to_string_lossy();
            name.starts_with('.') || name == "__pycache__"
        });
        if hidden {
            continue;
        }
        if system.list(&entry).is_empty() {
            files.push(entry);
        } else {
            walk(system, &entry, files);
        }
    }
}

/// Returns the file of every case of the report `xml`, as pytest writes it
/// on each `<testcase>`, from the member's folder.
///
/// # Errors
///
/// Returns the reader's reason, with its position, when `xml` is not well
/// formed.
pub fn reported(xml: &str) -> Result<BTreeSet<String>, String> {
    let mut reader = Reader::from_str(xml);
    let mut files = BTreeSet::new();
    loop {
        let event = reader.read_event().map_err(|error| {
            format!(
                "the report is not well formed at byte {}: {error}",
                reader.error_position()
            )
        })?;
        match event {
            Event::Eof => return Ok(files),
            Event::Start(tag) | Event::Empty(tag) if tag.name().as_ref() == "testcase" => {
                let file = tag
                    .try_get_attribute("file")
                    .map_err(|error| format!("a case's attributes cannot be read: {error}"))?
                    .and_then(|file| file.normalized_value(XmlVersion::Implicit1_0).ok());
                if let Some(file) = file {
                    files.insert(file.into_owned());
                }
            }
            Event::Start(_)
            | Event::End(_)
            | Event::Empty(_)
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

/// Returns a finding for each test file of `asked`, the files that the run
/// was asked for, that the report `xml` holds no case of. Its fix names
/// pytest run by hand `on` that run's Python.
///
/// # Errors
///
/// Returns the reader's reason when `xml` is not well formed.
pub fn unrun(asked: &[String], xml: &str, on: &On) -> Result<Vec<Finding>, String> {
    let reported = reported(xml)?;
    Ok(asked
        .iter()
        .filter(|file| !reported.contains(*file))
        .map(|file| {
            at_file(
                "pytest",
                &format!("{MEMBER}/{file}"),
                &format!(
                    "The member holds the test file `{file}`, and the run{} ran no test of it",
                    on.said()
                ),
                &format!(
                    "Run `{}` in `{MEMBER}` to read what keeps it out, and let its tests run; a test file belongs under `tests/`",
                    on.by_hand(file)
                ),
            )
        })
        .collect())
}
