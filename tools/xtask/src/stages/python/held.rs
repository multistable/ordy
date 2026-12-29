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
//! A case is one of the test file that ran it, which its class names
//! ([`holding`]). The report also gives each case a `file`, the one that its
//! function is written in. It is not read: for a test that a class inherits
//! from a class of another file, it is that other file.
//!
//! Two runs of the suite, each on a Python of its own, run the same cases: a
//! case that one of them never held is a finding that names it ([`apart`]).
//!
//! Not judged: one test that a hook drops from a file whose other tests ran,
//! on every Python.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::Event;

use crate::context::Context;
use crate::finding::{Finding, relative};
use crate::junit::with_causes;
use crate::stages::at_file;
use crate::stages::python::MEMBER;
use crate::stages::python::floor::On;
use crate::stages::quoted;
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

/// Returns the file of `held` that ran the case `name` of `class`, which the
/// class names: `tests.test_a` is `tests/test_a.py`, and a class inside it
/// adds its own name. A file that pytest could not collect is a case with no
/// class, named for the file.
#[must_use]
pub fn holding<'h>(class: &str, name: &str, held: &'h [String]) -> Option<&'h String> {
    let named = if class.is_empty() { name } else { class };
    held.iter()
        .filter(|file| {
            named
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

/// Returns the id that pytest runs the case `name` of `class` by, in the
/// test file at `file`: the file, each class around the test, and its name,
/// as `tests/test_a.py::TestB::test_c[1]`.
#[must_use]
pub fn id(file: &str, class: &str, name: &str) -> String {
    let classes = class.strip_prefix(&module(file)).unwrap_or_default();
    format!("{file}{}::{name}", classes.replace('.', "::"))
}

/// The cases of a report, each by its id, under the test file that ran it,
/// from the member's folder.
pub type Cases = BTreeMap<String, BTreeSet<String>>;

/// Returns the cases of the report `xml`, each under the one of `held`, the
/// member's test files, that ran it. A case of none of them is left out.
///
/// # Errors
///
/// Returns the reader's reason, with its position, when `xml` is not well
/// formed.
pub fn reported(xml: &str, held: &[String]) -> Result<Cases, String> {
    let mut reader = Reader::from_str(xml);
    let mut cases = Cases::new();
    loop {
        let event = reader.read_event().map_err(|error| {
            format!(
                "the report is not well formed at byte {}: {}",
                reader.error_position(),
                with_causes(&error)
            )
        })?;
        match event {
            Event::Eof => return Ok(cases),
            Event::Start(tag) | Event::Empty(tag) if tag.name().as_ref() == "testcase" => {
                let given = |name: &str| {
                    tag.try_get_attribute(name)
                        .map_err(|error| {
                            format!(
                                "a case's attributes cannot be read: {}",
                                with_causes(&error)
                            )
                        })
                        .map(|value| {
                            value?
                                .normalized_value(XmlVersion::Implicit1_0)
                                .ok()
                                .map(Cow::into_owned)
                        })
                };
                let class = given("classname")?.unwrap_or_default();
                let name = given("name")?.unwrap_or_default();
                if let Some(file) = holding(&class, &name, held) {
                    let id = id(file, &class, &name);
                    cases.entry(file.clone()).or_default().insert(id);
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
/// was asked for, that `cases`, those of its report, hold none of. Its fix
/// names pytest run by hand `on` that run's Python.
#[must_use]
pub fn unrun(asked: &[String], cases: &Cases, on: &On) -> Vec<Finding> {
    asked
        .iter()
        .filter(|file| !cases.contains_key(*file))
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
        .collect()
}

/// Returns a finding for each test file, and each of two runs of the suite
/// that held cases of it which the other did not: `newest`, the cases of the
/// run on the environment's Python, and `oldest`, those of the run `on` the
/// floor. It names the cases and both Pythons. A file that one run held no
/// case of is the finding of [`unrun`], and is none here.
#[must_use]
pub fn apart(newest: &Cases, oldest: &Cases, on: &On) -> Vec<Finding> {
    let own = On { floor: None, ..*on };
    newest
        .iter()
        .filter_map(|(file, first)| Some((file, first, oldest.get(file)?)))
        .flat_map(|(file, first, second)| {
            [(first, second, &own, on), (second, first, on, &own)].map(|side| (file, side))
        })
        .filter_map(|(file, (ran, other, here, there))| {
            let cases: Vec<String> = ran.difference(other).cloned().collect();
            (!cases.is_empty()).then(|| {
                at_file(
                    "pytest",
                    &format!("{MEMBER}/{file}"),
                    &format!(
                        "The suite ran {} on Python {} and not on Python {}",
                        quoted(&cases),
                        here.python(),
                        there.python()
                    ),
                    &format!(
                        "Let each of them run on both; a test that is for one version asks for that Python by the fixture `python` of `{MEMBER}/tests/conftest.py`, and a case whose id holds the version of its Python, or an address, is given an id that every run spells alike"
                    ),
                )
            })
        })
        .collect()
}
