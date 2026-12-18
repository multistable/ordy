// SPDX-License-Identifier: MIT OR Apache-2.0
//! The modules that a forbid's two sets are written as, held to those that compat's own table gives the files of each set, on trees drawn from files of which the graph names some, and grimp others (7.3 of `docs/spec/migrate.md`).

use std::collections::BTreeSet;

use graph::{Builder, Graph, Head, Kind, Selector, Snapshot};
use rules::Forbids;

use super::{Modules, apart, modules};
use crate::freeze::names::{Names, covers};
use crate::modules::Scope;
use crate::table::Table;

/// The folders that a drawn tree's files stand in: one whose name is a keyword, and one whose name is no identifier.
const FOLDERS: [&str; 6] = [
    "app",
    "app/core",
    "app/pass",
    "app/migrations",
    "app/migrations/old",
    "app/a-b",
];

/// The names that a drawn tree's files bear in a folder: two that an import statement writes, three that grimp reads and no statement writes, and one that grimp does not read.
const NAMES: [&str; 6] = [
    "__init__.py",
    "m.py",
    "0001_initial.py",
    "a-b.py",
    "class.py",
    "x.y.py",
];

/// The sets that a forbid is drawn from: folders, files and globs, each against the rest of `app`.
const SETS: [&str; 9] = [
    "app/core",
    "app/pass",
    "app/migrations",
    "app/migrations/old",
    "app/migrations/0001_initial.py",
    "app/core/m.py",
    "app/migrations/*",
    "app/*/0001_initial.py",
    "app/**/class.py",
];

/// Returns the files of the drawn tree `draw`: `app/m.py` and `tools/c.py`, and each file of every folder and name whose bit of `draw`, counted on from one draw to the next, is set.
fn drawn(draw: u64) -> BTreeSet<String> {
    let mut paths = BTreeSet::from(["app/m.py".to_owned(), "tools/c.py".to_owned()]);
    let mut bits = draw.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for folder in FOLDERS {
        for name in NAMES {
            if bits & 1 == 1 {
                paths.insert(format!("{folder}/{name}"));
            }
            bits = bits.rotate_right(1) ^ (bits >> 7);
        }
    }
    paths
}

/// Returns the graph of the files `paths`, each with the module name that the graph gives it: none where an import statement cannot write a part of it.
fn graph_of(paths: &BTreeSet<String>) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
        let stem = path.trim_end_matches(".py").trim_end_matches("/__init__");
        let parts: Vec<&str> = stem.split('/').collect();
        if parts
            .iter()
            .all(|part| facts::identifier(part) && !["class", "pass"].contains(part))
        {
            builder.module(path, &parts.join("."));
            for above in 1..parts.len() {
                builder.package(&parts[..above].join("."));
            }
        }
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// A set of a drawn forbid: the path or glob that it keeps, and the one that it leaves out.
type Set<'s> = (&'s str, Option<&'s str>);

/// Returns the selector of `set`.
fn selector((kept, taken): Set<'_>) -> Selector {
    let written = |path: &str| Selector::written_path(path);
    let text = match taken {
        Some(taken) => format!("{} except {}", written(kept), written(taken)),
        None => written(kept),
    };
    Selector::read(&text, "").unwrap()
}

/// Each set of a forbid written module by module is written as exactly the modules that import-linter reads of the files that it names, as compat's table gives them, whatever their names; and one written with the modules below names no other, unless it lists what it leaves out.
///
/// Scenario: 100 trees are drawn from files in six folders of `app`, among them `pass` and `a-b`, each file named `__init__.py`, `m.py`, `0001_initial.py`, `a-b.py`, `class.py` or `x.y.py`; on each, nine folders, files and globs, each to the rest of `app` and back, to `app/__init__.py` and back, and to `tools`, each reaching and direct.
///
/// Expected behavior:
/// - the modules of each set are those of compat's table in the files that the set names, where it names one there;
/// - no set written module by module names a module outside that table.
#[test]
fn a_set_is_written_as_the_modules_that_compat_reads_of_its_files() {
    let (mut alone, mut whole) = (0, 0);
    for draw in 0..100 {
        let paths = drawn(draw);
        let snapshot = graph_of(&paths);
        let graph = Graph::<Head>::of(&snapshot);
        let roots = ["app", "tools"].map(str::to_owned);
        let table = Table::of(&graph, &[graph::TOP.to_owned()], &roots).unwrap();
        let every: BTreeSet<&str> = table.names.values().map(String::as_str).collect();
        let bare = table.modules.iter().filter(|(_, files)| files.is_empty());
        let bare: BTreeSet<&str> = bare.map(|(module, _)| module.as_str()).collect();
        let names = Names::of(&graph);
        let of = |(kept, taken): Set<'_>| -> BTreeSet<&str> {
            let stands = |path: &str, file: &str| Selector::at(path).names_path(file).unwrap();
            let held = table.names.iter().filter(|(file, _)| {
                let file = graph.path(**file).unwrap();
                stands(kept, file) && !taken.is_some_and(|taken| stands(taken, file))
            });
            held.map(|(_, module)| module.as_str()).collect()
        };
        for set in SETS {
            let (this, rest) = ((set, None), ("app", Some(set)));
            let own = ("app/__init__.py", None);
            let pairs = [
                (this, rest),
                (rest, this),
                (own, this),
                (this, own),
                (this, ("tools", None)),
            ];
            for (from, to) in pairs {
                for forbids in [Forbids::Reaching, Forbids::Naming] {
                    let Ok(read) = apart(&names, (&selector(from), &selector(to)), forbids) else {
                        continue;
                    };
                    for (side, set) in [(&read.sources, from), (&read.targets, to)] {
                        let expected = of(set);
                        if expected.is_empty() || !side.taken.is_empty() {
                            continue;
                        }
                        let found: BTreeSet<String> =
                            written(&names, side, (read.scope, &every, &bare));
                        let found: BTreeSet<&str> = found.iter().map(String::as_str).collect();
                        assert_eq!(
                            found, expected,
                            "{set:?} of {from:?} to {to:?} on {paths:?}"
                        );
                        match read.scope {
                            Scope::Module => alone += 1,
                            Scope::Package => whole += 1,
                        }
                    }
                }
            }
        }
    }
    assert!(
        alone > 2_000 && whole > 2_000,
        "{alone} alone, {whole} whole"
    );
}

/// Returns the modules that `side` stands for, its globs read on `names`: those that it writes but the folders `bare`, which have no file and so no import, or, where each stands for those below it too, those of `every` that they hold.
fn written(
    names: &Names,
    side: &Modules,
    (scope, every, bare): (Scope, &BTreeSet<&str>, &BTreeSet<&str>),
) -> BTreeSet<String> {
    let mut written = modules(names, side.names.clone());
    match scope {
        Scope::Module => {
            written.retain(|module| !bare.contains(module.as_str()));
            written
        }
        Scope::Package => {
            let held = |module: &&&str| written.iter().any(|above| covers(above, module));
            let held = every.iter().filter(held);
            held.map(|module| (*module).to_owned()).collect()
        }
    }
}
