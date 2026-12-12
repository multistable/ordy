// SPDX-License-Identifier: MIT OR Apache-2.0
//! Python's own answers: each string that the interpreter made of a marked
//! expression of a drawn file, recorded in `python/drawn.txt` by
//! `examples/record/`, against the folded string that the facts keep
//! there.

use std::collections::BTreeMap;

use facts::{Anchor, Facts, Imported, Origin, Place, Values, identifier};

use crate::given::{at, read};

/// The recorded file.
const DRAWN: &str = include_str!("python/drawn.txt");

/// One drawn file: its text, and each mark's place and the strings that
/// Python made there, each with the module that made it.
#[derive(Default)]
struct File {
    /// The file's text.
    text: String,
    /// Each mark's place, with each module and string.
    marks: Vec<(Place, Vec<(String, String)>)>,
}

/// One line of the recorded file, read.
enum Line<'a> {
    /// `file <n>`: a file opens.
    File,
    /// `| <line>`: a line of the file.
    Text(&'a str),
    /// `mark <key> <line>:<column>`: a mark, at its place.
    Mark(Place),
    /// `= <module> <string>$`: a string that a module made at the mark.
    Made(&'a str, &'a str),
}

/// Returns what `line` says, or nothing where it is no line of the file's
/// form.
fn line(line: &str) -> Option<Line<'_>> {
    if line.starts_with("file ") {
        return Some(Line::File);
    }
    if let Some(text) = line.strip_prefix('|') {
        return Some(Line::Text(text.strip_prefix(' ').unwrap_or(text)));
    }
    if let Some(mark) = line.strip_prefix("mark ") {
        let (_, written) = mark.split_once(' ')?;
        let (line, column) = written.split_once(':')?;
        return Some(Line::Mark(at(line.parse().ok()?, column.parse().ok()?)));
    }
    let (module, string) = line.strip_prefix("= ")?.split_once(' ')?;
    Some(Line::Made(module, string.strip_suffix('$')?))
}

/// Returns each file of `recorded`, and each line that is no comment and
/// that it does not read.
fn files(recorded: &str) -> (Vec<File>, Vec<&str>) {
    let mut files: Vec<File> = Vec::new();
    let mut unread = Vec::new();
    for written in recorded.lines().filter(|written| !written.starts_with('#')) {
        match (line(written), files.last_mut()) {
            (Some(Line::File), _) => files.push(File::default()),
            (Some(Line::Text(text)), Some(file)) => {
                file.text.push_str(text);
                file.text.push('\n');
            }
            (Some(Line::Mark(place)), Some(file)) => file.marks.push((place, Vec::new())),
            (Some(Line::Made(module, string)), Some(file)) => match file.marks.last_mut() {
                Some((_, strings)) => strings.push((module.to_owned(), string.to_owned())),
                None => unread.push(written),
            },
            (Some(_), None) | (None, _) => unread.push(written),
        }
    }
    (files, unread)
}

/// Returns the name of the module that the import at `index` of `facts`
/// binds, which `X.__name__` gives, where a drawn file imports so.
fn imported(facts: &Facts, index: u32) -> Option<String> {
    let import = facts.imports.get(usize::try_from(index).ok()?)?;
    match &import.imported {
        Imported::Module {
            module,
            alias: Some(_),
        } => Some(module.clone()),
        Imported::Module {
            module,
            alias: None,
        } => module.split('.').next().map(str::to_owned),
        Imported::Name {
            origin: Origin::Absolute { module },
            name,
            ..
        } => Some(format!("{module}.{name}")),
        Imported::Name {
            origin: Origin::Relative { .. },
            ..
        }
        | Imported::Star { .. } => None,
    }
}

/// Returns the text of the anchor `start` in the module that the record
/// names `module`, of the file whose facts are `facts`. A package's
/// `__init__.py`, recorded with `.__init__` after the package's name, is
/// its own package, as `__package__` and `__spec__.parent` say in it.
fn anchored(facts: &Facts, start: Option<Anchor>, module: &str) -> Option<String> {
    let (name, package) = match module.strip_suffix(".__init__") {
        Some(package) => (package, package),
        None => (
            module,
            module.rsplit_once('.').map_or("", |(package, _)| package),
        ),
    };
    match start {
        None => Some(String::new()),
        Some(Anchor::Module) => Some(name.to_owned()),
        Some(Anchor::Package) => Some(package.to_owned()),
        Some(Anchor::Imported(index)) => imported(facts, index),
    }
}

/// Returns whether `string`, the rest after an anchor where `anchor` is
/// some, may name a module or a package as the facts keep a known string:
/// two or more names joined by dots, or after an anchor, the empty text or
/// a dot and names joined by dots.
fn names(string: &str, anchor: Option<Anchor>) -> bool {
    match anchor {
        Some(_) => {
            string.is_empty()
                || string
                    .strip_prefix('.')
                    .is_some_and(|rest| rest.split('.').all(identifier))
        }
        None => string.contains('.') && string.split('.').all(identifier),
    }
}

/// Returns whether `values` admit `rest`, the string after the anchor
/// `anchor`: an open value every string of its prefix and suffix, and known
/// strings each that they list, of those that may name a module.
fn admits(values: &Values, rest: &str, anchor: Option<Anchor>) -> bool {
    match values {
        Values::Known(strings) => !names(rest, anchor) || strings.iter().any(|known| known == rest),
        Values::Open { prefix, suffix } => rest.starts_with(prefix) && rest.ends_with(suffix),
    }
}

/// Returns what the facts keep at a mark, as the census counts it.
fn kind(start: Option<Anchor>, values: &Values) -> &'static str {
    match (start, values) {
        (None, Values::Known(_)) => "kept known",
        (None, Values::Open { .. }) => "kept open",
        (Some(Anchor::Module), _) => "kept after the module",
        (Some(Anchor::Package), _) => "kept after the package",
        (Some(Anchor::Imported(_)), _) => "kept after an import",
    }
}

/// Every string that Python made of an expression whose folded string the facts keep is one that the folded string admits, its anchor read as the module's place gives it.
///
/// Scenario: the 1,000 files that `examples/record/` drew from its seed, each of 8 marked computed strings at the module's top, in a function, in a class's body and in a method, of literals, the names that the module and the scope bind, a parameter, the anchors, the stub's names, `+`, f-strings, `%`, `.format`, `.join`, `str` and conditionals; each run by Python 3.15.2 as `m<n>`, `p.m<n>`, `p.q.m<n>` and the `__init__.py` of the package `p.i.m<n>`, under two stubs, each function and method called with five strings.
///
/// Expected behavior:
/// - every line of the recording is read;
/// - each string made at a place where the facts keep a folded string, or several, one for each way of its loops and of its joins' conditionals and starred items, starts with the anchor's text of one of them, and the rest is admitted by that folded string: by an open value whatever it is, and by known strings where it may name a module, which alone they keep;
/// - the recording reaches each anchor and each kind of value, the marks kept and not kept, and the strings that the package's anchor made in an `__init__.py`, each over a least number.
#[test]
fn every_string_that_python_made_of_a_kept_expression_is_one_that_its_folded_string_admits() {
    let (files, unread) = files(DRAWN);
    let mut counted: BTreeMap<&str, usize> = BTreeMap::new();
    let mut refused = Vec::new();

    for (number, file) in files.iter().enumerate() {
        let facts = read(&file.text);
        let mut kept: BTreeMap<Place, Vec<(Option<Anchor>, &Values)>> = BTreeMap::new();
        for each in &facts.folded {
            kept.entry(each.place)
                .or_default()
                .push((each.start, &each.value));
        }
        for (place, strings) in &file.marks {
            let Some(all) = kept.get(place) else {
                *counted.entry("marks not kept").or_default() += 1;
                continue;
            };
            *counted.entry("marks kept").or_default() += 1;
            if all.len() > 1 {
                *counted.entry("marks kept as several values").or_default() += 1;
            }
            for (start, values) in all {
                *counted.entry(kind(*start, values)).or_default() += 1;
            }
            for (module, string) in strings {
                *counted.entry("strings checked").or_default() += 1;
                if all.iter().any(|(start, _)| *start == Some(Anchor::Package))
                    && module.ends_with(".__init__")
                {
                    *counted
                        .entry("package strings of an __init__.py")
                        .or_default() += 1;
                }
                let admitted = all.iter().any(|(start, values)| {
                    anchored(&facts, *start, module).is_some_and(|anchor| {
                        string
                            .strip_prefix(anchor.as_str())
                            .is_some_and(|rest| admits(values, rest, *start))
                    })
                });
                if !admitted {
                    refused.push(format!(
                        "file {number} at {place:?} in {module}: {string:?} in {all:?}"
                    ));
                }
            }
        }
    }

    assert_eq!(unread, Vec::<&str>::new());
    assert_eq!(refused, Vec::<String>::new());
    let least = [
        ("marks kept", 1_500),
        ("marks not kept", 5_500),
        ("strings checked", 4_700),
        ("kept known", 190),
        ("kept open", 1_000),
        ("kept after the module", 40),
        ("kept after the package", 75),
        ("kept after an import", 125),
        ("package strings of an __init__.py", 60),
        ("marks kept as several values", 20),
    ];
    for (what, least) in least {
        let count = counted.get(what).copied().unwrap_or_default();
        assert!(
            count >= least,
            "{what}: {count}, fewer than {least}; all: {counted:?}"
        );
    }
}
