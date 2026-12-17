// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of how each missing import fails: whether it is caught, whether the part that gives nothing is looked up in a module, and whether a file on its way reaches one that installs names, each against 2.60, 2.61 or 2.62 of `docs/spec/graph.md`; and of the line that one written several times keeps (2.35).

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use crate::graph::{Certainty, Loads};
use crate::written::{AsRead, Caught, Codebase, Fails, Found, Import, Raised, read};

use super::super::reading::{module, name, reading, relative};

/// Returns how each missing import of `app.py` fails, by its name, where
/// `files` and `app.py` are read with `imports`, each of `app.py`.
fn fails(files: &[&str], imports: &[Import]) -> BTreeMap<String, Fails> {
    let imports: Vec<(&str, Import)> = imports
        .iter()
        .map(|import| ("app.py", import.clone()))
        .collect();
    let files = [files, &["app.py"]].concat();
    let read = reading(&files, &imports);
    assert_eq!(read.missing_fails.len(), read.missing.len());
    read.missing_fails
        .into_iter()
        .map(|(missing, fails)| (missing.name, fails))
        .collect()
}

/// A missing import that is neither caught nor looked up in a module.
const DECIDED: Fails = Fails {
    caught: false,
    in_a_module: false,
    raised: Raised::ModuleNotFoundError,
    installed: false,
    certainty: Certainty::Certain,
};

/// A missing import that is caught, and looked up in no module.
const CAUGHT: Fails = Fails {
    caught: true,
    in_a_module: false,
    raised: Raised::ModuleNotFoundError,
    installed: false,
    certainty: Certainty::Certain,
};

/// A missing import that is neither caught nor looked up in a module, whose
/// failure raises a plain `ImportError`.
const PLAIN: Fails = Fails {
    raised: Raised::ImportError,
    ..DECIDED
};

/// A missing import that is looked up in a module, and not caught.
const IN_A_MODULE: Fails = Fails {
    caught: false,
    in_a_module: true,
    raised: Raised::ModuleNotFoundError,
    installed: false,
    certainty: Certainty::Certain,
};

/// A missing import is caught where each statement of its file that writes it at its hop word stands in a `try` clause that catches an import's failure.
///
/// Scenario: beside the regular package `pkg`, `app.py` imports `pkg.gone` caught; `pkg.lost` not caught; `pkg.twice` caught on its first line and not on its second; and `pkg.both` caught on its first line and on its second.
///
/// Expected behavior:
/// - `pkg.gone` and `pkg.both` are caught, and `pkg.lost` and `pkg.twice` are not;
/// - none is looked up in a module.
#[test]
fn a_missing_import_is_caught_where_each_statement_that_writes_it_is() {
    let second = NonZeroU32::MIN.saturating_add(1);
    let imports = [
        module("pkg.gone").caught(),
        module("pkg.lost"),
        module("pkg.twice").caught(),
        module("pkg.twice").on_line(second),
        module("pkg.both").caught(),
        module("pkg.both").caught().on_line(second),
    ];

    let fails = fails(&["pkg/__init__.py"], &imports);

    let expected = [
        ("pkg.both", CAUGHT),
        ("pkg.gone", CAUGHT),
        ("pkg.lost", DECIDED),
        ("pkg.twice", DECIDED),
    ];
    let expected: BTreeMap<String, Fails> = expected
        .map(|(name, fails)| (name.to_owned(), fails))
        .into();
    assert_eq!(fails, expected);
}

/// A missing import is looked up in a module where the part that gives nothing is asked of a module, and not where it is asked of a regular package, of a namespace package inside one, or where a level names nothing.
///
/// Scenario: under the regular package `pkg`, the module `pkg/mod.py` and the folder `pkg/ns` with no `__init__.py`; `app.py` imports `pkg.mod.gone`, standing later, `pkg.gone`, `pkg.ns.gone` and `from .. import x`, which names nothing from a module of one part.
///
/// Expected behavior:
/// - `pkg.mod.gone` is looked up in a module;
/// - `pkg.gone`, `pkg.ns.gone` and `..x` are not;
/// - none is caught, and `..x`, a level beyond the top, raises a plain `ImportError`.
#[test]
fn a_missing_import_is_looked_up_in_a_module_where_its_lacking_part_is_asked_of_one() {
    let imports = [
        Import::module("pkg.mod.gone", Loads::Later),
        module("pkg.gone"),
        module("pkg.ns.gone"),
        relative(2, "", "x"),
    ];

    let fails = fails(&["pkg/__init__.py", "pkg/mod.py", "pkg/ns/x.py"], &imports);

    let expected = [
        ("..x", PLAIN),
        ("pkg.gone", DECIDED),
        ("pkg.mod.gone", IN_A_MODULE),
        ("pkg.ns.gone", DECIDED),
    ];
    let expected: BTreeMap<String, Fails> = expected
        .map(|(name, fails)| (name.to_owned(), fails))
        .into();
    assert_eq!(fails, expected);
}

/// A clause of `ModuleNotFoundError` alone catches a missing import only where its failure raises that class, and a wider one catches every one.
///
/// Scenario: under the regular package `pkg`, with the folder `pkg/ns` that has no `__init__.py`, `app.py` writes, each under a handler of `ModuleNotFoundError` alone, `import pkg.gone`, `from pkg.ns import gone`, `from pkg.lost import x` and `from .. import y`; and under a handler of `ImportError`, `from pkg.ns import other`.
///
/// Expected behavior:
/// - `pkg.gone` and `pkg.lost.x` raise `ModuleNotFoundError`, a module asked for being found nowhere, and are caught;
/// - `pkg.ns.gone`, a name that the namespace package lacks, and `..y`, a level beyond the top, raise a plain `ImportError` and are not caught;
/// - `pkg.ns.other` raises a plain `ImportError`, and its wider handler catches it.
#[test]
fn a_clause_of_module_not_found_error_alone_catches_only_the_failures_that_raise_it() {
    let not_found = |import: Import| import.caught_as(Caught::ModuleNotFoundError);
    let imports = [
        not_found(module("pkg.gone")),
        not_found(name("pkg.ns", "gone")),
        not_found(name("pkg.lost", "x")),
        not_found(relative(2, "", "y")),
        name("pkg.ns", "other").caught(),
    ];

    let fails = fails(&["pkg/__init__.py", "pkg/ns/x.py"], &imports);

    let caught = |raised| Fails {
        caught: true,
        raised,
        ..DECIDED
    };
    let expected = [
        ("..y", PLAIN),
        ("pkg.gone", caught(Raised::ModuleNotFoundError)),
        ("pkg.lost.x", caught(Raised::ModuleNotFoundError)),
        ("pkg.ns.gone", PLAIN),
        ("pkg.ns.other", caught(Raised::ImportError)),
    ];
    let expected: BTreeMap<String, Fails> = expected
        .map(|(name, fails)| (name.to_owned(), fails))
        .into();
    assert_eq!(fails, expected);
}

/// Returns `files` under the top, each of `installs` installing names, read
/// with `imports`, each with its file.
fn installing(files: &[&str], imports: &[(&str, Import)], installs: &[&str]) -> AsRead {
    let owned = |texts: &[&str]| texts.iter().map(|&text| text.to_owned()).collect();
    read(&Codebase {
        files: owned(files),
        found: Found::Given(owned(&["."])),
        imports: imports
            .iter()
            .map(|(file, import)| ((*file).to_owned(), import.clone()))
            .collect(),
        binds: Vec::new(),
        installs: owned(installs),
    })
}

/// A missing import is installed where a file loaded on the way to its missing part reaches at import a file that installs names, that file itself among them, and not where the file is reached only later.
///
/// Scenario: `vpkg/__init__.py` installs names by `sys.modules[__name__ + ".virt"] = ...`; `reg/__init__.py` imports `reg.tools` at import, and `reg/tools.py` installs names; `deep/__init__.py` imports `deep.a`, `deep/a.py` imports `deep.b`, each at import, and `deep/b.py` installs names; `late/__init__.py` imports `late.tools` in a function, and `late/tools.py` installs names; `plain/__init__.py` installs nothing, and `app.py` installs names itself. `app.py` imports `vpkg.virt`, `from vpkg.virt import X`, `vpkg.ns.gone` (a folder with no `__init__.py` inside `vpkg`), `reg.virt`, `deep.virt`, `late.virt` and `plain.lost`.
///
/// Expected behavior:
/// - `vpkg.virt`, `vpkg.virt.X`, `vpkg.ns.gone`, `reg.virt` and `deep.virt` are installed: `vpkg/__init__.py` installs, `reg/__init__.py` loads `reg/tools.py`, which installs, at import, and `deep/__init__.py` loads `deep/b.py` through `deep/a.py`; `CPython` 3.15.2 loads `vpkg.virt` and its `X`, and `deep.virt`;
/// - `late.virt` and `plain.lost` are not: `late/tools.py` is loaded later, and nothing on the way to `plain.lost` installs;
/// - `app.py`, which installs, stands on no way: none of its own imports is installed for it;
/// - none is caught or looked up in a module.
#[test]
fn a_missing_import_is_installed_where_a_file_on_its_way_reaches_one_that_installs_names() {
    let files = [
        "vpkg/__init__.py",
        "vpkg/ns/x.py",
        "reg/__init__.py",
        "reg/tools.py",
        "deep/__init__.py",
        "deep/a.py",
        "deep/b.py",
        "late/__init__.py",
        "late/tools.py",
        "plain/__init__.py",
        "app.py",
    ];
    let imports = [
        ("reg/__init__.py", module("reg.tools")),
        ("deep/__init__.py", module("deep.a")),
        ("deep/a.py", module("deep.b")),
        (
            "late/__init__.py",
            Import::module("late.tools", Loads::Later),
        ),
        ("app.py", module("vpkg.virt")),
        ("app.py", name("vpkg.virt", "X")),
        ("app.py", module("vpkg.ns.gone")),
        ("app.py", module("reg.virt")),
        ("app.py", module("deep.virt")),
        ("app.py", module("late.virt")),
        ("app.py", module("plain.lost")),
    ];
    let installs = [
        "vpkg/__init__.py",
        "reg/tools.py",
        "deep/b.py",
        "late/tools.py",
        "app.py",
    ];

    let read = installing(&files, &imports, &installs);

    let fails: BTreeMap<String, bool> = read
        .missing_fails
        .into_iter()
        .map(|(missing, fails)| {
            assert!(!fails.caught && !fails.in_a_module, "{missing:?}");
            (missing.name, fails.installed)
        })
        .collect();
    let expected = [
        ("deep.virt", true),
        ("late.virt", false),
        ("plain.lost", false),
        ("reg.virt", true),
        ("vpkg.ns.gone", true),
        ("vpkg.virt", true),
        ("vpkg.virt.X", true),
    ];
    let expected: BTreeMap<String, bool> = expected
        .map(|(name, installed)| (name.to_owned(), installed))
        .into();
    assert_eq!(fails, expected);
}

/// A missing import written several times at one hop word keeps the least line of the statements that write it and are not caught, and the least of them all where each is caught.
///
/// Scenario: beside the regular package `pkg`, `app.py` imports `pkg.mixed` caught on line 2 and not caught on line 5, `pkg.bare` not caught on line 3 and on line 4, and `pkg.held` caught on line 6 and on line 7.
///
/// Expected behavior:
/// - `pkg.mixed` keeps line 5, where `CPython` fails, and not line 2, whose failure is caught;
/// - `pkg.bare` keeps line 3, and `pkg.held` line 6.
#[test]
fn a_missing_import_keeps_the_least_line_of_the_statements_that_are_not_caught() {
    let line = |line: u32| NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN);
    let imports = [
        ("app.py", module("pkg.mixed").caught().on_line(line(2))),
        ("app.py", module("pkg.bare").on_line(line(4))),
        ("app.py", module("pkg.bare").on_line(line(3))),
        ("app.py", module("pkg.mixed").on_line(line(5))),
        ("app.py", module("pkg.held").caught().on_line(line(7))),
        ("app.py", module("pkg.held").caught().on_line(line(6))),
    ];

    let read = installing(&["pkg/__init__.py", "app.py"], &imports, &[]);

    let lines: BTreeMap<String, u32> = read
        .missing_lines
        .into_iter()
        .map(|(missing, line)| (missing.name, line.get()))
        .collect();
    let expected = [("pkg.bare", 3), ("pkg.held", 6), ("pkg.mixed", 5)];
    let expected: BTreeMap<String, u32> =
        expected.map(|(name, line)| (name.to_owned(), line)).into();
    assert_eq!(lines, expected);
}
