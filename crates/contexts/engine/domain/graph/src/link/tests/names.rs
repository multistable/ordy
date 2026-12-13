// SPDX-License-Identifier: MIT OR Apache-2.0
//! Module names and what the dotted names give, under two roots and on drawn projects, and the parts that a statement can write (1.8 to 1.11, 2.19, 2.20 and 2.56 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use fastrand::Rng;

use super::super::Within;
use super::super::lookup::Lookup;
use super::super::names::Named;
use super::super::order::NOTHING;
use super::super::table::{Asker, given};
use super::super::walk::Lookups;
use super::super::{Codebase, LazyMode, Written};
use super::{defines, linked, says, stated};
use crate::{Given, Graph, Head, Kind};

/// A file's module name is its name under the deepest root by which the lookup gives it, and each dotted name gives what the roots hold in their order.
///
/// Scenario: a codebase has the roots `src` and then the top, and nine files: the package `src/app/__init__.py` with `core.py`, `__main__.py`, `class.py` and the stub `core.pyi` beside it; `app.py` at the top, a module that the package of `src` hides; `src/ns/tool.py` and `ns/other.py`, in folders with no `__init__.py` of the two roots; and `src/__init__.py`, an `__init__.py` that stands in its root. It is linked, frozen and opened.
///
/// Expected behavior:
/// - the files of the package are `app`, `app.core` and `app.__main__`, their names under `src`, the deeper root; `src/ns/tool.py` is `ns.tool` and `ns/other.py` is `ns.other`; and `src/__init__.py`, which has no name under its root, is `src`, its name under the top;
/// - `app.py`, whose name gives the package's file, has no module name, and nor has `class.py`, whose name holds a keyword, or the stub;
/// - the dotted names that give something are twelve, in their order: `app`, `ns` and `src` with what stands under each, `ns` and `src.ns` each a package with no file, and each file of `src` under its name from the top too, as `src.app.core`;
/// - `app.class`, which no statement can write, gives nothing, and nor does `app.gone`.
#[test]
fn a_file_s_module_name_is_its_name_under_the_deepest_root_by_which_the_lookup_gives_it() {
    let files = [
        "app.py",
        "ns/other.py",
        "src/__init__.py",
        "src/app/__init__.py",
        "src/app/__main__.py",
        "src/app/class.py",
        "src/app/core.py",
        "src/app/core.pyi",
        "src/ns/tool.py",
    ]
    .map(|path| (path, says(vec![], vec![])));

    let snapshot = linked(&files, &["src", "."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let named: Vec<Option<&str>> = graph.files().map(|file| graph.module(file)).collect();
    let expected = [
        None,
        Some("ns.other"),
        Some("src"),
        Some("app"),
        Some("app.__main__"),
        None,
        Some("app.core"),
        None,
        Some("ns.tool"),
    ];
    assert_eq!(named, expected);
    let given: Vec<(&str, Option<&str>)> = graph
        .given()
        .map(|(name, given)| match given {
            Given::File(file) => (name, graph.path(file)),
            Given::Several(_) | Given::Package | Given::Nothing => (name, None),
        })
        .collect();
    let expected = [
        ("app", Some("src/app/__init__.py")),
        ("app.__main__", Some("src/app/__main__.py")),
        ("app.core", Some("src/app/core.py")),
        ("ns", None),
        ("ns.other", Some("ns/other.py")),
        ("ns.tool", Some("src/ns/tool.py")),
        ("src", Some("src/__init__.py")),
        ("src.app", Some("src/app/__init__.py")),
        ("src.app.__main__", Some("src/app/__main__.py")),
        ("src.app.core", Some("src/app/core.py")),
        ("src.ns", None),
        ("src.ns.tool", Some("src/ns/tool.py")),
    ];
    assert_eq!(given, expected);
    assert_eq!(graph.gives("ns"), Given::Package);
    assert_eq!(graph.gives("app.class"), Given::Nothing);
    assert_eq!(graph.gives("app.gone"), Given::Nothing);
}

/// A part of a dotted name is one that an import statement can write by Unicode's rule of identifiers, taken as it is written.
///
/// Scenario: a codebase under the top has seven files, each of which says nothing: `café.py` and `名.py`, whose names are letters outside ASCII; `_x.py`, which opens with `_`; `a\u{203f}b.py`, which holds the undertie, a character that may continue an identifier and is no letter or digit; `a\u{b2}.py`, which holds the superscript two, a digit of Unicode that may not continue an identifier; `1a.py`, which opens with a digit; and `a-b.py`. It is linked, frozen and opened.
///
/// Expected behavior:
/// - `café.py`, `名.py`, `_x.py` and the file whose name holds the undertie each have their name as their module name;
/// - the file whose name holds the superscript two, `1a.py` and `a-b.py` have no module name;
/// - the dotted names that give something are those four, and no other.
#[test]
fn a_part_is_one_that_a_statement_can_write_by_unicode_s_rule_of_identifiers() {
    let files = [
        "1a.py",
        "_x.py",
        "a-b.py",
        "a\u{b2}.py",
        "a\u{203f}b.py",
        "café.py",
        "名.py",
    ]
    .map(|path| (path, says(vec![], vec![])));

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let named: Vec<Option<&str>> = graph.files().map(|file| graph.module(file)).collect();
    let expected = [
        None,
        Some("_x"),
        None,
        None,
        Some("a\u{203f}b"),
        Some("café"),
        Some("名"),
    ];
    assert_eq!(named, expected);
    let given: Vec<&str> = graph.given().map(|(name, _)| name).collect();
    assert_eq!(given, ["_x", "a\u{203f}b", "café", "名"]);
}

/// A name is found to be what one way alone gives, in one folder at most, where it is one thing on every order, and in no other case.
///
/// Scenario: the projects `pa`, `pb` and `pc` each state their own folder. Under `pa` stand the module `one.py`; the regular package `reg`, with a folder `sub` that holds a module and no `__init__.py`; the folder `ns` with a module and no `__init__.py`; `two`, a regular package with a module `m`, which `pb` holds too; `wide`, a folder that `pb` has too, with no `__init__.py`; `half`, a regular package that holds the regular package `deep` with a module `m`, where the `half` of `pb` is a regular package that holds nothing; and `ext`, whose `__init__.py` binds `__path__`, as that of the package `ext.sub` in it does, where `pb` holds the module `ext.py` and, beside it, a folder `ext` with a package `sub` of such a file. `pc` holds a module alone. Each name is asked of its prefix with one project first.
///
/// Expected behavior:
/// - with `pa` first, `one` gives its file in no folder, `reg` its file in a folder, and `ns` no file in a folder with every part a namespace package;
/// - `reg.sub` gives no file in a folder, and not every part of it is a namespace package;
/// - `two`, of which `pa` decides among several holders, `wide`, which two folders are, and `gone`, which nothing holds, are found to be none of these;
/// - `ext.sub` is not either: it passes through a package of which two roots hold an `__init__.py`, though one folder alone is looked up in;
/// - with `pc` first, `two.m` is not, since two ways give `two`; and `half.deep.m` gives its file in no folder, since the way through `pb` lacks `half.deep`.
#[test]
fn a_name_is_found_alone_where_one_way_gives_it_as_one_thing_in_one_folder_at_most() {
    let empty = || says(vec![], vec![]);
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let files = [
        ("pa/ext/__init__.py", extending()),
        ("pa/ext/sub/__init__.py", extending()),
        ("pa/half/__init__.py", empty()),
        ("pa/half/deep/__init__.py", empty()),
        ("pa/half/deep/m.py", empty()),
        ("pa/ns/m.py", empty()),
        ("pa/one.py", empty()),
        ("pa/reg/__init__.py", empty()),
        ("pa/reg/sub/m.py", empty()),
        ("pa/two/__init__.py", empty()),
        ("pa/two/m.py", empty()),
        ("pa/wide/m.py", empty()),
        ("pb/ext.py", empty()),
        ("pb/ext/sub/__init__.py", extending()),
        ("pb/half/__init__.py", empty()),
        ("pb/two/__init__.py", empty()),
        ("pb/two/m.py", empty()),
        ("pb/wide/n.py", empty()),
        ("pc/c.py", empty()),
    ];
    let found = stated(&[("pa", &["pa"]), ("pb", &["pb"]), ("pc", &["pc"])]);
    let written = files.iter().map(|(path, facts)| Written {
        path,
        kind: Kind::Source,
        facts,
    });
    let codebase = Codebase {
        files: written.collect(),
        found: &found,
        lazy: LazyMode::Normal,
    };
    let (index, orders) = Lookup::of(&codebase);
    let mut lookups = Lookups::new(&index, orders);
    let mut asked = |first: u32, prefix: &str, part: &str| {
        let state = match prefix {
            "" => lookups.top(Some(first), NOTHING),
            _ => lookups.look_up(Some(first), NOTHING, prefix),
        };
        let name = format!("{prefix}.{part}");
        let alone = lookups.alone(state, part, name.trim_start_matches('.'))?;
        let file = alone.file.map(|file| files[file].0);
        Some((file, alone.place.is_some(), alone.open))
    };

    let [one, reg, ns] = ["one", "reg", "ns"].map(|part| asked(0, "", part));
    let below_a_regular = asked(0, "reg", "sub");
    let others = ["two", "wide", "gone"].map(|part| asked(0, "", part));
    let passing = asked(0, "ext", "sub");
    let of_two_ways = asked(2, "two", "m");
    let of_one_way_left = asked(2, "half.deep", "m");

    assert_eq!(one, Some((Some("pa/one.py"), false, false)));
    assert_eq!(reg, Some((Some("pa/reg/__init__.py"), true, false)));
    assert_eq!(ns, Some((None, true, true)));
    assert_eq!(below_a_regular, Some((None, true, false)));
    assert_eq!(others, [None; 3]);
    assert_eq!(passing, None);
    assert_eq!(of_two_ways, None);
    let left = (Some("pa/half/deep/m.py"), false, false);
    assert_eq!(of_one_way_left, Some(left));
}

/// Returns each file of `codebase` as it asks names: with the project that stands first for it, its module name and the orders that count for it.
fn askers(codebase: &Codebase<'_>, lookups: &mut Lookups<'_, '_>) -> Vec<Asker> {
    let mut askers = Vec::new();
    for (file, written) in codebase.files.iter().enumerate() {
        let first = lookups.index().stands_first(file);
        let named = Named::of(written.path, file, lookups);
        let module = named.as_ref().map(Named::module);
        let own = lookups.counted(first, file, module.as_deref());
        askers.push(Asker {
            first,
            file,
            module,
            own,
        });
    }
    askers
}

/// Puts the files drawn from `rng` under `folder` into `paths`: for each of the parts `a` and `b`, one time in six each, nothing; a module; a package's file; both; a folder with no file of its own; or that and a module. What a folder holds is drawn alike, down to `deeper` folders below it.
fn put(rng: &mut Rng, folder: &str, deeper: usize, paths: &mut BTreeSet<String>) {
    for part in ["a", "b"] {
        let drawn = rng.usize(0..6);
        if matches!(drawn, 1 | 3 | 5) {
            paths.insert(format!("{folder}/{part}.py"));
        }
        if matches!(drawn, 2 | 3) {
            paths.insert(format!("{folder}/{part}/__init__.py"));
        }
        if drawn > 1 && deeper > 0 {
            put(rng, &format!("{folder}/{part}"), deeper - 1, paths);
        }
    }
}

/// What the dotted names give is, for all the files of a codebase together, what they give the files that ask alike alone: a name that one folder alone holds is read once for them all, and no file that it gives is lost.
///
/// Scenario: 150 codebases are drawn from the seeds 0 to 149: three projects, each of which states its own folder as a root and then, in an order of its own, none to two of two shared folders, which no project holds, or, half the time, which the top does, a project that states both; and under each root names of one to three parts of two, as modules, as packages, half of whose `__init__.py` bind `__path__`, as folders with none, or as a module beside such a folder. The names are read for all the files together, where the names that one project's files met under one folder are not read again for another project's; and for the files that ask alike alone, those that have one project first and the same orders that count, in lookups of their own, where no name is met again, so that each is read.
///
/// Expected behavior:
/// - the names that give something to all the files, each with the files that it gives, are those that give something to the files that ask alike, for some of these, each with every file that it gives them;
/// - the draws hold at least 100 codebases in which a name gives several files.
#[test]
fn the_names_give_all_the_files_together_what_they_give_those_that_ask_alike_alone() {
    let mut of_several = 0;
    for seed in 0..150 {
        let mut rng = Rng::with_seed(seed);
        let mut paths = BTreeSet::new();
        for root in ["p0", "p1", "p2", "s0", "s1"] {
            put(&mut rng, root, 2, &mut paths);
        }
        let facts: Vec<_> = paths
            .iter()
            .map(|path| {
                let extends = path.ends_with("__init__.py") && rng.bool();
                let path = extends.then(|| defines("__path__", &[]));
                says(vec![], path.into_iter().collect())
            })
            .collect();
        let mut roots: Vec<Vec<&str>> = Vec::new();
        for own in ["p0", "p1", "p2"] {
            let mut shared = ["s0", "s1"];
            rng.shuffle(&mut shared);
            let listed = shared.into_iter().take(rng.usize(0..=2));
            roots.push(std::iter::once(own).chain(listed).collect());
        }
        roots.push(vec!["s0", "s1"]);
        let folders = ["p0", "p1", "p2", "."];
        let projects: Vec<(&str, &[&str])> = folders
            .into_iter()
            .zip(roots.iter().map(Vec::as_slice))
            .take(rng.usize(3..=4))
            .collect();
        let found = stated(&projects);
        let files = paths.iter().zip(&facts).map(|(path, facts)| Written {
            path,
            kind: Kind::Source,
            facts,
        });
        let codebase = Codebase {
            files: files.collect(),
            found: &found,
            lazy: LazyMode::Normal,
        };
        let names_for = |asks: &dyn Fn(&Asker) -> bool| {
            let (index, orders) = Lookup::of(&codebase);
            let mut lookups = Lookups::new(&index, orders);
            let mut asking = askers(&codebase, &mut lookups);
            let alike = |asker: &Asker| (asker.first, asker.own);
            let alike: BTreeSet<_> = asking.iter().map(alike).collect();
            asking.retain(asks);
            (given(&mut lookups, &asking, Within::Every), alike)
        };

        let (together, alike) = names_for(&|_| true);

        let mut alone: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for one in alike {
            let (names, _) = names_for(&|asker| (asker.first, asker.own) == one);
            for (name, files) in names {
                alone.entry(name).or_default().extend(files);
            }
        }
        assert_eq!(together, alone, "seed {seed}: {paths:?} {roots:?}");
        of_several += usize::from(alone.values().any(|files| files.len() > 1));
    }
    assert!(of_several >= 100, "{of_several}");
}
