// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which declarations of loads settle a call whose name its file does not work out: one that lists nothing, or whose names each give something whole or name an outside package, and none that lists a text that is no dotted name or a name of which the codebase holds a part and not the whole, on the roots or through pytest's basedirs, nor, in a file that stands in no basedir, one that a basedir alone holds (2.82 and 2.86 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Call, Callee, Facts};

use super::{at, built_of, nothing, open, pragma};

/// Returns the facts of a file that imports a module of any name by a call
/// written from line 2 to line 4, beside a declaration of loads for each
/// of `declared`, the names that it lists, one to a line from line 2.
fn calling(declared: &[&[&str]]) -> Facts {
    let mut facts = nothing();
    facts.calls = vec![Call {
        callee: Callee::ImportModule,
        called: None,
        start: None,
        value: open(""),
        place: at(2),
        last: NonZeroU32::new(4).unwrap(),
        within: None,
    }];
    let on_its_line = (2..).zip(declared);
    facts.pragmas = on_its_line
        .map(|(line, names)| pragma("ordy", "loads", names, line))
        .collect();
    facts.pragmas_within = vec![None; declared.len()];
    facts
}

/// Returns each of `members`, the declarations beside a call of the file at `path` of the codebase of `paths` and `app.py`, that leaves the call not worked out.
fn left<'a>(
    paths: &[&str],
    path: &str,
    members: &[&'a [&'a [&'a str]]],
) -> Vec<&'a [&'a [&'a str]]> {
    let is_left = |declared: &&[&[&str]]| {
        let facts = calling(declared);
        let builder = if path == "app.py" {
            built_of(paths, &facts, &[])
        } else {
            built_of(paths, &nothing(), &[(path, &facts)])
        };
        !builder.unresolved_calls().is_empty()
    };
    members.iter().copied().filter(is_left).collect()
}

/// A declaration settles the call that it stands beside where it lists nothing, or where each of its names gives a module, a package or a folder whole, or has a first part of which the codebase holds nothing; one that lists a slip settles nothing, whatever else it lists and whatever stands beside it.
///
/// Scenario: beside the package `pkg`, of the module `models`, and the folder `tools`, which holds `zip.py` and no `__init__.py`, `app.py` imports a module of any name by a call written over three lines. The members are the declarations on those lines: those that settle it are one of no name, `pkg.models`, `pkg`, `tools.zip`, `tools`, the outside names `yaml` and `yaml.nothing`, and two on two lines, of `pkg.models` and of `yaml`; those that do not are none at all, `pkg.typo`, below a package, `pkg.models.Thing`, below a module, `tools.typo`, below a folder that an outside package may share, `<module>` and `pkg..models`, no dotted names, `pkg.models` with `pkg.typo`, and two on two lines, of `pkg.models` and of `pkg.typo`.
///
/// Expected behavior:
/// - the call is worked out under each member of the first eight, and under none of the others.
#[test]
fn a_declaration_settles_a_call_only_where_each_of_its_names_gives_something_whole() {
    let paths = ["pkg/__init__.py", "pkg/models.py", "tools/zip.py"];
    let settling: [&[&[&str]]; 8] = [
        &[&[]],
        &[&["pkg.models"]],
        &[&["pkg"]],
        &[&["tools.zip"]],
        &[&["tools"]],
        &[&["yaml"]],
        &[&["yaml.nothing"]],
        &[&["pkg.models"], &["yaml"]],
    ];
    let leaving: [&[&[&str]]; 8] = [
        &[],
        &[&["pkg.typo"]],
        &[&["pkg.models.Thing"]],
        &[&["tools.typo"]],
        &[&["<module>"]],
        &[&["pkg..models"]],
        &[&["pkg.models", "pkg.typo"]],
        &[&["pkg.models"], &["pkg.typo"]],
    ];

    let settled = left(&paths, "app.py", &settling);
    let not_settled = left(&paths, "app.py", &leaving);

    assert_eq!(settled, [] as [&[&[&str]]; 0]);
    assert_eq!(not_settled, leaving);
}

/// A name that a test's basedirs hold a part of and not the whole is a slip too, though it is no missing name of its declaration, which is named from the roots.
///
/// Scenario: `tests` holds no `__init__.py`; it holds `conftest.py`, `helpers.py`, the folder `data`, which holds `one.py` and no `__init__.py`, and `test_a.py`, which imports a module of any name; `other/tests`, another folder of tests, holds `conftest.py`, `shared.py`, the package `kit`, which holds `part.py`, and the folders `bits` and `json`, which hold `one.py` each and no `__init__.py`. The members are the names that the test declares: `helpers`, `data.one`, `data`, `shared`, `kit.part`, `bits.one` and `bits`, which a basedir gives whole, and `json.tool`, of the standard library, which a folder of that name gives no part of; and `helpers.nothing` and `data.typo`, of which its own gives a part, and `shared.tpyo`, `kit.prt` and `bits.typo`, of which the other folder's does.
///
/// Expected behavior:
/// - the call is worked out under each of the first eight, and under none of the last five.
#[test]
fn a_name_that_a_basedir_holds_a_part_of_settles_nothing() {
    let paths = [
        "tests/conftest.py",
        "tests/helpers.py",
        "tests/data/one.py",
        "tests/test_a.py",
        "other/tests/conftest.py",
        "other/tests/shared.py",
        "other/tests/kit/__init__.py",
        "other/tests/kit/part.py",
        "other/tests/bits/one.py",
        "other/tests/json/one.py",
    ];
    let whole: [&[&[&str]]; 8] = [
        &[&["helpers"]],
        &[&["data.one"]],
        &[&["data"]],
        &[&["shared"]],
        &[&["kit.part"]],
        &[&["bits.one"]],
        &[&["bits"]],
        &[&["json.tool"]],
    ];
    let short: [&[&[&str]]; 5] = [
        &[&["helpers.nothing"]],
        &[&["data.typo"]],
        &[&["shared.tpyo"]],
        &[&["kit.prt"]],
        &[&["bits.typo"]],
    ];

    let settled = left(&paths, "tests/test_a.py", &whole);
    let not_settled = left(&paths, "tests/test_a.py", &short);

    assert_eq!(settled, [] as [&[&[&str]]; 0]);
    assert_eq!(not_settled, short);
}

/// In a file that stands in no folder of tests, a name that only such a folder holds settles nothing, right or not: a run may load it from there, and no edge says so.
///
/// Scenario: `tests` holds `conftest.py`, `helpers.py` and the folders `bits` and `json`, which hold `one.py` each and no `__init__.py`; `shop/loader.py`, beside `shop/models.py`, imports a module of any name. The members are the names that it declares: `shop.models`, which the roots give whole, `yaml`, which nothing holds, `bits`, of which `tests` holds only a folder, as an outside package's may be, and `json.tool`, of the standard library; and `helpers`, `helpers.tpyo` and `bits.one`, which `tests` alone holds or holds a part of.
///
/// Expected behavior:
/// - the call is worked out under each of the first four, and under none of the last three.
#[test]
fn a_name_that_a_folder_of_tests_alone_holds_settles_no_call_of_a_file_outside_it() {
    let paths = [
        "shop/__init__.py",
        "shop/loader.py",
        "shop/models.py",
        "tests/conftest.py",
        "tests/helpers.py",
        "tests/bits/one.py",
        "tests/json/one.py",
    ];
    let settling: [&[&[&str]]; 4] = [
        &[&["shop.models"]],
        &[&["yaml"]],
        &[&["bits"]],
        &[&["json.tool"]],
    ];
    let leaving: [&[&[&str]]; 3] = [&[&["helpers"]], &[&["helpers.tpyo"]], &[&["bits.one"]]];

    let settled = left(&paths, "shop/loader.py", &settling);
    let not_settled = left(&paths, "shop/loader.py", &leaving);

    assert_eq!(settled, [] as [&[&[&str]]; 0]);
    assert_eq!(not_settled, leaving);
}
