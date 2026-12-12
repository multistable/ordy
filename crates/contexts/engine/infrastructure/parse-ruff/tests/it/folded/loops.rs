// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that a loop binds over constants, each item a way of what
//! reads them, and the names of the modules that a call listing modules
//! gives, read as its prefix and any string after it.

use facts::{Anchor, Callee, Values};

use super::{known, open, values};
use crate::given::read;

/// Returns each call of the file whose text is `source` as its callee, its
/// anchor and its value, in the order of where they start.
fn calls(source: &str) -> Vec<(Callee, Option<Anchor>, Values)> {
    read(source)
        .calls
        .into_iter()
        .map(|call| (call.callee, call.start, call.value))
        .collect()
}

/// A loop's name over a tuple, a list, a set or a mapping written in the loop, or bound plainly by a name of the module, is each of its items, and what reads it is folded once for each.
///
/// Scenario: a module binds `ROOTS = {"src": 1, "lib": 2}` and `NAMES = ("pkg.a", "pkg.b")`, then writes `f"{package}.{rest}"` in a loop over `ROOTS.items()` as `package, root`; `f"{key}.x"` in a loop over `ROOTS`; `f"{name}.{rest}"` in a loop over `NAMES`; `f"{part}.y"` in a loop over the list `["m", "n"]` written in it; and `f"{one}.{two}.z"` in a comprehension over the set `{"p", "q"}` as `one` and over `("r",)` as `two`.
///
/// Expected behavior:
/// - the first is any string after `src.` and any string after `lib.`, two values kept;
/// - the second is the known strings `lib.x` and `src.x`;
/// - the third is any string after `pkg.a.` and after `pkg.b.`;
/// - the fourth the strings `m.y` and `n.y`, and the fifth `p.r.z` and `q.r.z`.
#[test]
fn a_loop_over_constants_is_each_of_its_items_and_what_reads_it_is_folded_for_each() {
    let source = "ROOTS = {\"src\": 1, \"lib\": 2}\nNAMES = (\"pkg.a\", \"pkg.b\")\nfor package, root in ROOTS.items():\n    f\"{package}.{rest}\"\nfor key in ROOTS:\n    f\"{key}.x\"\nfor name in NAMES:\n    f\"{name}.{rest}\"\nfor part in [\"m\", \"n\"]:\n    f\"{part}.y\"\n[f\"{one}.{two}.z\" for one in {\"p\", \"q\"} for two in (\"r\",)]\n";

    let found = values(source);

    assert_eq!(
        found,
        [
            (None, open("src.", "")),
            (None, open("lib.", "")),
            (None, known(&["lib.x", "src.x"])),
            (None, open("pkg.a.", "")),
            (None, open("pkg.b.", "")),
            (None, known(&["m.y", "n.y"])),
            (None, known(&["p.r.z", "q.r.z"])),
        ]
    );
}

/// A loop's name is any value where what it goes through is no constant: a collection that the file may change, one bound in a function, a name bound twice, one of more items than a width, and a starred item.
///
/// Scenario: a module binds `GROWN = ["pkg.a"]`, of which it later calls `GROWN.append(extra)`, `SET = ("pkg.b",)` and `SET = ("pkg.c",)`, `WIDE` a tuple of 101 names, then writes `f"{a}.{x}"` in a loop over `GROWN` as `a`, over `SET` as `b`, over `WIDE` as `c` and over `("pkg.d", *more)` as `d`; and in a function binds `LOCAL = ("pkg.e",)` and writes `f"{e}.{x}"` in a loop over it as `e`.
///
/// Expected behavior:
/// - no value is kept.
#[test]
fn a_loop_over_what_is_no_constant_is_any_value() {
    let wide = (0..101)
        .map(|at| format!("\"pkg.w{at}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!(
        "GROWN = [\"pkg.a\"]\nGROWN.append(extra)\nSET = (\"pkg.b\",)\nSET = (\"pkg.c\",)\nWIDE = ({wide})\nfor a in GROWN:\n    f\"{{a}}.{{x}}\"\nfor b in SET:\n    f\"{{b}}.{{x}}\"\nfor c in WIDE:\n    f\"{{c}}.{{x}}\"\nfor d in (\"pkg.d\", *more):\n    f\"{{d}}.{{x}}\"\ndef f():\n    LOCAL = (\"pkg.e\",)\n    for e in LOCAL:\n        f\"{{e}}.{{x}}\"\n"
    );

    let found = values(&source);

    assert_eq!(found, []);
}

/// A string that a loop's items make after an anchor is kept only where the way of every item is: an item after which the string names a module of its own, as `b` after `__name__` does, leaves the string kept by no value.
///
/// Scenario: a module writes `f"{__name__}{suffix}"` in a loop over `(".x", ".y")` as `suffix`, and `f"{__name__}{other}"` in a loop over `(".x", "b")` as `other`.
///
/// Expected behavior:
/// - the first is `.x` and `.y` after the module's name;
/// - the second keeps no value.
#[test]
fn a_string_that_a_loop_makes_after_an_anchor_is_kept_only_where_each_item_s_way_is() {
    let source = "for suffix in (\".x\", \".y\"):\n    f\"{__name__}{suffix}\"\nfor other in (\".x\", \"b\"):\n    f\"{__name__}{other}\"\n";

    let found = values(source);

    assert_eq!(found, [(Some(Anchor::Module), known(&[".x", ".y"]))]);
}

/// A tuple's name joined with a starred item, in a loop over a mapping's keys, is each key alone or followed by a dot and any string; a slice of it by literal integers, or either of two such, is read by how many items the starred item holds.
///
/// Scenario: a module binds `ROOTS = {"src": 1, "lib": 2}` and, in a function, loops over `ROOTS.items()` as `package, root`, binds `parts = (package, *rest)` and writes `".".join(parts[:-1] if flag else parts)`; another function, given `parts` and `ROOTS` of its own, returns `len(parts)` and calls `ROOTS.clear()`.
///
/// Expected behavior:
/// - the value is any string after `src.` and any string after `lib.`; the key alone, of one part, and the empty text, which the slice makes of the key alone, are not kept;
/// - what the other function does with names of its own changes neither the module's `ROOTS` nor the first function's `parts`.
#[test]
fn a_join_of_a_loop_s_name_and_a_starred_item_is_each_item_followed_by_any_dotted_rest() {
    let source = "ROOTS = {\"src\": 1, \"lib\": 2}\ndef modules(rest, flag):\n    for package, root in ROOTS.items():\n        parts = (package, *rest)\n        \".\".join(parts[:-1] if flag else parts)\ndef count(parts, ROOTS):\n    ROOTS.clear()\n    return len(parts)\n";

    let found = values(source);

    assert_eq!(found, [(None, open("src.", "")), (None, open("lib.", ""))]);
}

/// A call's argument that reads a loop's name is folded once for each item: its known strings are one value, and each open value is a call of its own at the same place.
///
/// Scenario: a module imports `importlib` and `pkgutil`, binds `WALKED = ("pkg.a", "pkg.b")`, and in a function loops over it as `name`, calling `importlib.import_module(name)`, `pkgutil.walk_packages(path, f"{name}.")` and `importlib.import_module(f"{name}.{kind}")`.
///
/// Expected behavior:
/// - `import_module(name)` is one call of the known strings `pkg.a` and `pkg.b`, and `walk_packages` one of the prefixes `pkg.a.` and `pkg.b.`;
/// - the third is two calls, any string after `pkg.a.` and any string after `pkg.b.`.
#[test]
fn a_call_that_reads_a_loop_s_name_is_kept_once_for_each_open_value() {
    let source = "import importlib\nimport pkgutil\nWALKED = (\"pkg.a\", \"pkg.b\")\ndef load(path, kind):\n    for name in WALKED:\n        importlib.import_module(name)\n        pkgutil.walk_packages(path, f\"{name}.\")\n        importlib.import_module(f\"{name}.{kind}\")\n";

    let found = calls(source);

    assert_eq!(
        found,
        [
            (Callee::ImportModule, None, known(&["pkg.a", "pkg.b"])),
            (Callee::WalkPackages, None, known(&["pkg.a.", "pkg.b."])),
            (Callee::ImportModule, None, open("pkg.a.", "")),
            (Callee::ImportModule, None, open("pkg.b.", "")),
        ]
    );
}

/// The name of each module that a call listing modules gives, `info.name` or the second of the names of each item, is its prefix followed by any string, and any string where it is given no prefix.
///
/// Scenario: a module imports `importlib`, `pkgutil` and `pkg.plugins as plugins`, binds `WALKED = ("pkg.a", "pkg.b")`, then calls `importlib.import_module(info.name)` for each `info` of `pkgutil.walk_packages(plugins.__path__, plugins.__name__ + ".")`; `importlib.import_module(name)` for each `_, name, _` of `pkgutil.iter_modules(path, "pkg.tools.")`; `[importlib.import_module(found.name) for found in pkgutil.walk_packages(path, "pkg.x.")]`; `importlib.import_module(entry.name)` for each `entry` of `pkgutil.iter_modules(plugins.__path__)`; and for each `package_name` of `WALKED`, `package = importlib.import_module(package_name)` and, for each `module` of `pkgutil.walk_packages(package.__path__, f"{package_name}.")`, `importlib.import_module(module.name)`.
///
/// Expected behavior:
/// - the first import is any string after `.`, after the import of `pkg.plugins`, the third import of the file;
/// - the second is any string after `pkg.tools.`, and the comprehension's any string after `pkg.x.`;
/// - the import of the names that `iter_modules` gives with no prefix is any string;
/// - the last walk is one call of the prefixes `pkg.a.` and `pkg.b.`, and the import of its names two calls, any string after each.
#[test]
fn the_name_of_each_module_that_a_listing_gives_is_its_prefix_and_any_string() {
    let source = "import importlib\nimport pkgutil\nimport pkg.plugins as plugins\nWALKED = (\"pkg.a\", \"pkg.b\")\nfor info in pkgutil.walk_packages(plugins.__path__, plugins.__name__ + \".\"):\n    importlib.import_module(info.name)\nfor _, name, _ in pkgutil.iter_modules(path, \"pkg.tools.\"):\n    importlib.import_module(name)\n[importlib.import_module(found.name) for found in pkgutil.walk_packages(path, \"pkg.x.\")]\nfor entry in pkgutil.iter_modules(plugins.__path__):\n    importlib.import_module(entry.name)\nfor package_name in WALKED:\n    package = importlib.import_module(package_name)\n    for module in pkgutil.walk_packages(package.__path__, f\"{package_name}.\"):\n        importlib.import_module(module.name)\n";

    let found = calls(source);

    let plugins = Some(Anchor::Imported(2));
    let walk = Callee::WalkPackages;
    let list = Callee::IterModules;
    let import = Callee::ImportModule;
    assert_eq!(
        found,
        [
            (walk, plugins, known(&["."])),
            (import, plugins, open(".", "")),
            (list, None, known(&["pkg.tools."])),
            (import, None, open("pkg.tools.", "")),
            (import, None, open("pkg.x.", "")),
            (walk, None, known(&["pkg.x."])),
            (list, plugins, known(&["."])),
            (import, None, open("", "")),
            (import, None, known(&["pkg.a", "pkg.b"])),
            (walk, None, known(&["pkg.a.", "pkg.b."])),
            (import, None, open("pkg.a.", "")),
            (import, None, open("pkg.b.", "")),
        ]
    );
}

/// `a.b.__path__` and `a.b.__name__`, where `import a.b` or an import of a module beneath it binds `a`, are read as the module `a.b`'s: the first part that the import binds, followed by the rest; any other chain is any string.
///
/// Scenario: a module imports `pkgutil`, `pkg.plugins.deep` and `other`, then calls `pkgutil.iter_modules(pkg.plugins.__path__)`, `pkgutil.walk_packages(pkg.plugins.__path__, pkg.plugins.__name__ + ".")`, `pkgutil.iter_modules(other.sub.__path__)` and `pkgutil.iter_modules(pkg.elsewhere.__path__)`.
///
/// Expected behavior:
/// - the first two start with the import of `pkg.plugins.deep`, the second of the file, and are `.plugins.`;
/// - the last two are any string: `other` imports no `other.sub`, and `pkg.plugins.deep` no `pkg.elsewhere`.
#[test]
fn a_module_written_after_the_first_part_that_its_import_binds_is_read_as_that_module() {
    let source = "import pkgutil\nimport pkg.plugins.deep\nimport other\npkgutil.iter_modules(pkg.plugins.__path__)\npkgutil.walk_packages(pkg.plugins.__path__, pkg.plugins.__name__ + \".\")\npkgutil.iter_modules(other.sub.__path__)\npkgutil.iter_modules(pkg.elsewhere.__path__)\n";

    let found = calls(source);

    let deep = Some(Anchor::Imported(1));
    assert_eq!(
        found,
        [
            (Callee::IterModules, deep, known(&[".plugins."])),
            (Callee::WalkPackages, deep, known(&[".plugins."])),
            (Callee::IterModules, None, open("", "")),
            (Callee::IterModules, None, open("", "")),
        ]
    );
}
