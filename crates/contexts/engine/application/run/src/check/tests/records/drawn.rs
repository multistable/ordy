// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every record that the check writes over drawn trees is read back by the program's own reader: forbids past the rules that a record names, accepts that take owed breaches on, and possible breaches among them (section 6 of `docs/spec/record.md`, 4.1 of `docs/spec/check.md`).

use declarations::Table;
use formats::{Record, Shown, State};
use ports::MemoryProjects;

use super::super::declared::{OWN, declaring, rule, text};
use super::super::{FOLDER, NAMED, engine, history};
use crate::check::Named;
use crate::engine::Asked;

/// How many modules a drawn package holds, so that 30 ordered pairs join them.
const MODULES: usize = 6;

/// How many trees are drawn, each from its own seed.
const TREES: u64 = 40;

/// The numbers drawn from one seed, each of the one before it.
struct Draw(u64);

impl Draw {
    /// Returns whether the next number below a hundred is below `chances`.
    fn falls(&mut self, chances: u64) -> bool {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % 100 < chances
    }
}

/// An import of a module by another, by their numbers, and whether it is written `from pkg import m<n>`, which the package's `__init__.py` may answer without loading `m<n>.py`.
type Import = (usize, usize, bool);

/// A file by its path and its bytes.
type Files = Vec<(String, String)>;

/// Returns the imports of a drawn base and of its head: on the base, each ordered pair of modules is joined with 20 chances in a hundred, written either way as a coin falls; the head keeps each with 85 chances, and adds each other with 15.
fn imports(draw: &mut Draw) -> (Vec<Import>, Vec<Import>) {
    let (mut base, mut head) = (Vec::new(), Vec::new());
    for from in 0..MODULES {
        for to in (0..MODULES).filter(|to| *to != from) {
            let on_base = draw.falls(20);
            let import = (from, to, draw.falls(50));
            if on_base {
                base.push(import);
            }
            if draw.falls(if on_base { 85 } else { 15 }) {
                head.push(import);
            }
        }
    }
    (base, head)
}

/// Returns the files of the package `pkg` whose modules make `imports`, its `__init__.py` binding each module's name, beside the `ordy.toml` of these tests.
fn files(imports: &[Import]) -> Files {
    let names = (0..MODULES).map(|at| format!("m{at} = 1\n"));
    let names = names.collect::<Vec<_>>().concat();
    let mut files = vec![
        ("ordy.toml".to_owned(), OWN.to_owned()),
        ("pkg/__init__.py".to_owned(), names),
    ];
    for module in 0..MODULES {
        let written = imports.iter().filter(|(from, ..)| *from == module);
        let lines = written
            .map(|(_, to, possibly)| {
                if *possibly {
                    format!("from pkg import m{to}\n")
                } else {
                    format!("import pkg.m{to}\n")
                }
            })
            .collect::<Vec<_>>()
            .concat();
        let text = if lines.is_empty() {
            "x = 1\n".to_owned()
        } else {
            lines
        };
        files.push((format!("pkg/m{module}.py"), text));
    }
    files
}

/// Returns the document of a drawn `ordy.toml`: for each ordered pair of modules, with 80 chances in a hundred, a forbid of the first loading the second, and with 35 an accept of it between the two.
fn rules(draw: &mut Draw) -> Table {
    let mut declared = Vec::new();
    let mut line = 1;
    for from in 0..MODULES {
        for to in (0..MODULES).filter(|to| *to != from) {
            if !draw.falls(80) {
                continue;
            }
            let id = format!("f-{from}-{to}");
            let ends = [format!("pkg/m{from}.py"), format!("pkg/m{to}.py")];
            let [one, other] = &ends;
            let forbid = vec![
                text("id", line + 1, &id),
                text("from", line + 2, one),
                text("to", line + 3, other),
            ];
            declared.push(rule("forbid", line, forbid));
            line += 5;
            if draw.falls(35) {
                let accept = vec![
                    text("rule", line + 1, &id),
                    text("from", line + 2, one),
                    text("to", line + 3, other),
                    text("why", line + 4, "It moves."),
                    text("owner", line + 5, "shop"),
                ];
                declared.push(rule("accept", line, accept));
                line += 7;
            }
        }
    }
    declaring(declared)
}

/// Returns `files` as a tree is given them.
fn lent(files: &Files) -> Vec<(&str, &str)> {
    let each = files.iter();
    each.map(|(path, text)| (path.as_str(), text.as_str()))
        .collect()
}

/// Returns the record, as one line, that the check of the tree drawn from `seed` writes against the default branch, naming as `ordy check` does.
fn written(seed: u64) -> String {
    let mut draw = Draw(seed);
    let (base, head) = imports(&mut draw);
    let document = rules(&mut draw);
    let (base, head) = (files(&base), files(&head));
    let (base, head) = (lent(&base), lent(&head));
    let projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(document)));
    let engine = engine(&head, history(&base, &head), projects);
    let named = (Named::AtMost(NAMED), "1.2.3");
    let written = crate::native(&engine, &Asked::at(FOLDER), None, named).unwrap();
    written.record.value().to_string()
}

/// Returns which of four kinds `record` is: one that names fewer rules than it counts; one that holds an accepted finding; one that counts a possible breach; and one that holds an accepted finding of a rule that it does not name.
fn kinds(record: &Record) -> [bool; 4] {
    let rules = record.rules.items();
    let owed = record.owed.as_ref().map_or(&[][..], Shown::items);
    let mut accepted = owed
        .iter()
        .filter(|finding| finding.state == State::Accepted);
    let counted = rules.iter().filter_map(|rule| rule.counts);
    let possible = counted.map(|counts| counts.new.possible + counts.owed.possible);
    [
        record.rules.truncated(),
        accepted.clone().next().is_some(),
        possible.sum::<u64>() > 0,
        accepted.any(|finding| rules.iter().all(|rule| rule.id != finding.code)),
    ]
}

/// Every record that the check writes over drawn trees is read back by the program's own reader, records among them that name fewer rules than they count beside an accepted finding of a rule that they do not name.
///
/// Scenario: forty trees are drawn, each from its own seed by a linear congruential generator: a package `pkg` of six modules whose `__init__.py` binds each module's name, so that `from pkg import m<n>` may be answered without loading `m<n>.py` and its breach is possible; on the base, each ordered pair of modules joined by an import with 20 chances in a hundred, written plainly or so as a coin falls; on the head, each kept with 85 chances and each other added with 15; and an `ordy.toml`, the same on both, that declares for each pair, with 80 chances, a forbid of the first module loading the second, and with 35 an accept of it between the two. The check of each against the default branch writes its record as `ordy check` does, naming 20 rules at most, and the record is read back.
///
/// Expected behavior:
/// - each of the forty records is read back;
/// - among them are records that name fewer rules than they count, records that hold an accepted finding, records that count a possible breach, and records that hold an accepted finding of a rule that they do not name.
#[test]
fn every_record_that_the_check_writes_over_drawn_trees_is_read_back() {
    let mut seen = [0_u64; 4];

    for seed in 0..TREES {
        let line = written(seed);
        let read = Record::read(&line);
        assert!(read.is_ok(), "seed {seed}: {read:?} of {line}");
        let found = read.as_ref().map_or([false; 4], kinds);
        for (count, kind) in seen.iter_mut().zip(found) {
            *count += u64::from(kind);
        }
    }

    assert!(seen.iter().all(|count| *count > 0), "{seen:?}");
}
