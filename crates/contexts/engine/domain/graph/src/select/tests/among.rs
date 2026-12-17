// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a path atom looks at: the run of ids that its text begins, found by binary search, and never every file of the graph; and, through a graph's atoms, once for every selector that asks it; and the units that a unit's glob looks at, likewise (1.2 and 1.8 to 1.13 of `docs/spec/selector.md`).

use crate::select::among::{LOOKED, named, units};
use crate::select::path::{is_named, names};
use crate::{
    Atoms, Builder, Certainty, Followed, Forest, Graph, Head, Kind, Point, Selector, Signs,
    Snapshot,
};

/// How many folders the graph has, and how many files each holds.
const FOLDERS: usize = 32;

/// Returns a graph of 1,024 files, 32 in each of the folders `f00` to
/// `f31`, each `m00.py` to `m31.py`, frozen.
fn snapshot() -> Snapshot {
    let mut builder = Builder::default();
    for folder in 0..FOLDERS {
        for file in 0..FOLDERS {
            builder.file(&format!("f{folder:02}/m{file:02}.py"), Kind::Source);
        }
    }
    builder.freeze().unwrap()
}

/// Returns the paths of the files that `path` names on `graph`, and how
/// many paths it looked at to find them.
fn asked<'graph>(graph: &Graph<'graph, Head>, path: &str) -> (Vec<&'graph str>, usize) {
    LOOKED.with(|looked| looked.set(0));
    let files = named(graph, path);
    let looked = LOOKED.with(std::cell::Cell::get);
    let paths = files.into_iter().filter_map(|file| graph.path(file));
    (paths.collect(), looked)
}

/// A path atom looks at the run of files that its text begins and a few binary searches, and not at the graph's other files.
///
/// Scenario: on a graph of 1,024 files in 32 folders of 32, a file, a folder, a glob under one folder, a glob over ten folders, a glob of no literal start, the top, a path that names nothing, and a file's own path with `/**` after it are asked.
///
/// Expected behavior:
/// - each names the files that it stands for, the last its file, for which `**` stands for no part;
/// - each looks at three binary searches of 11 paths over 1,024 files and one path more, 34, and a glob at the files of its run besides: 32 for one folder, 320 for ten;
/// - a path looks at no file of its run, and the top names every file looking at 34 paths at most;
/// - only a glob of no literal start looks at every file.
#[test]
fn a_path_atom_looks_at_its_run_of_files_and_not_at_the_graph() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let search = 3 * 11 + 1;

    let (file, file_looked) = asked(&graph, "f07/m03.py");
    let (folder, folder_looked) = asked(&graph, "f07");
    let (glob, glob_looked) = asked(&graph, "f07/*3.py");
    let (wide, wide_looked) = asked(&graph, "f0*/m03.py");
    let (anywhere, anywhere_looked) = asked(&graph, "*/m03.py");
    let (top, top_looked) = asked(&graph, "");
    let (none, none_looked) = asked(&graph, "f07/m03");
    let (itself, itself_looked) = asked(&graph, "f07/m03.py/**");

    assert_eq!(file, ["f07/m03.py"]);
    assert!(file_looked <= search, "{file_looked}");
    assert_eq!(folder.len(), 32);
    assert!(folder.iter().all(|path| path.starts_with("f07/")));
    assert!(folder_looked <= search, "{folder_looked}");
    assert_eq!(glob, ["f07/m03.py", "f07/m13.py", "f07/m23.py"]);
    assert!(glob_looked <= 32 + search, "{glob_looked}");
    assert_eq!(wide.len(), 10);
    assert!(wide_looked <= 320 + search, "{wide_looked}");
    assert_eq!(anywhere.len(), 32);
    assert!(anywhere_looked >= 1024, "{anywhere_looked}");
    assert_eq!(top.len(), 1024);
    assert!(top_looked <= search, "{top_looked}");
    assert_eq!(none, Vec::<&str>::new());
    assert!(none_looked <= search, "{none_looked}");
    assert_eq!(itself, ["f07/m03.py"]);
    assert!(itself_looked <= 1 + search, "{itself_looked}");
}

/// A glob that many selectors share, asked through the atoms of their graph, looks at its run of files once, and each selector names what it names alone.
///
/// Scenario: on the graph of 1,024 files in 32 folders of 32, each of the 32 selectors `//f*/m03.py except //fNN`, one for each folder, as a glob of `reads` that each of many units reads alike less the unit, is asked through one graph's atoms, and alone.
///
/// Expected behavior:
/// - each names the 31 files `m03.py` of the other folders, through the atoms and alone;
/// - through the atoms the 32 look at the glob's 1,024 files once, and at a folder's binary searches each: 2,200 paths at most, where alone they look at 32 times the 1,024.
#[test]
fn a_glob_that_many_selectors_share_looks_at_its_files_once_through_their_atoms() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let every = Followed::up_to(Point::Mentioned);
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &every,
    };
    let selectors: Vec<Selector> = (0..FOLDERS)
        .map(|folder| Selector::read(&format!("//f*/m03.py except //f{folder:02}"), "").unwrap())
        .collect();
    let atoms = Atoms::of(&graph);
    let asked = |through: bool| {
        LOOKED.with(|looked| looked.set(0));
        let sets: Vec<usize> = selectors
            .iter()
            .map(|selector| {
                let set = if through {
                    atoms.set(selector, signs, None)
                } else {
                    selector.set(&graph, signs, None)
                };
                set.unwrap().files(&graph).count()
            })
            .collect();
        (sets, LOOKED.with(std::cell::Cell::get))
    };

    let (kept, kept_looked) = asked(true);
    let (alone, alone_looked) = asked(false);

    assert_eq!(kept, vec![31; FOLDERS]);
    assert_eq!(alone, kept);
    assert!(kept_looked <= 2200, "{kept_looked}");
    assert!(alone_looked >= 32 * 1024, "{alone_looked}");
}

/// The paths of the files of the graph that [`named`] is compared on: a file at a folder's own path among them.
const FILES: [&str; 9] = [
    "a",
    "a.py",
    "a/b.py",
    "a/b.py/c.py",
    "a-b/c.py",
    "ab",
    "b/a.py",
    "b/b/b.py",
    "c/ab.py",
];

/// The parts of which the paths and globs asked of the graph are made.
const PARTS: [&str; 10] = ["a", "b", "ab", "b.py", "*", "a*", "*b*", "**", "*.py", "c"];

/// Returns every path and glob of none to four of [`PARTS`].
fn globs() -> Vec<String> {
    let mut globs: Vec<String> = vec![String::new()];
    let mut last: Vec<String> = vec![String::new()];
    for _ in 0..4 {
        last = last
            .iter()
            .flat_map(|glob| {
                PARTS.iter().map(move |part| {
                    if glob.is_empty() {
                        (*part).to_owned()
                    } else {
                        format!("{glob}/{part}")
                    }
                })
            })
            .collect();
        globs.extend(last.iter().cloned());
    }
    globs
}

/// A path atom names, of the files of its run, those that the path or glob stands for, as testing every file of the graph would.
///
/// Scenario: on a graph of nine files, a file at a folder's own path among them, every path and glob of one to four of ten parts, those whose tails after their literal start are `**` parts alone among them (`a/**/**`, `b.py/**/**/**`), is asked.
///
/// Expected behavior:
/// - each names the files, in the order of their paths, that [`names`] says it stands for when every file of the graph is tested;
/// - so a glob whose tail is `**` parts alone names the file at its own literal start.
#[test]
fn a_path_atom_names_what_testing_every_file_names() {
    let mut builder = Builder::default();
    for file in FILES {
        builder.file(file, Kind::Source);
    }
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    for glob in &globs() {
        let (asked, _) = asked(&graph, glob);
        let every: Vec<&str> = graph
            .files()
            .filter_map(|file| graph.path(file))
            .filter(|file| names(glob, file))
            .collect();
        assert_eq!(asked, every, "{glob}");
    }
    assert_eq!(asked(&graph, "a/b.py/**/**").0, ["a/b.py", "a/b.py/c.py"]);
    assert_eq!(
        asked(&graph, "a/**/**/**").0,
        ["a", "a/b.py", "a/b.py/c.py"]
    );
}

/// The names of the units that [`units`] is compared on: a unit at the name of a folder of others among them, and one whose name sorts between the two.
const UNITS: [&str; 9] = [
    "a", "a-b/c", "a/b", "a/b.py", "a/b/c", "ab", "b/b", "b/b/b", "c/ab",
];

/// A unit's glob names the units that it stands for, as testing every unit of the graph would: the unit named by what stands before a tail of `**` parts among them, since `**` may stand for no part.
///
/// Scenario: nine units of one file each, whose names are `a`, `a/b` and others beneath and beside them, are frozen with their graph, and given to it after the freeze in the reverse of their order; on each, every glob of none to four of ten parts is asked, those whose tails after their literal start are `**` parts alone among them.
///
/// Expected behavior:
/// - each names the units, in the order of their names, that [`is_named`] says it stands for when every unit is tested, on both graphs;
/// - so `a/**` names the unit `a`, with those beneath it, and not `a-b/c`, whose name stands between theirs.
#[test]
fn a_unit_glob_names_what_testing_every_unit_names() {
    let mut builder = Builder::default();
    for (at, unit) in UNITS.iter().enumerate() {
        let file = format!("m{at}.py");
        builder.file(&file, Kind::Source);
        builder.unit(unit, &[&file]);
    }
    let snapshot = builder.freeze().unwrap();
    let frozen: Graph<'_, Head> = Graph::of(&snapshot);
    let each = UNITS.iter().zip(frozen.files());
    let mut each: Vec<_> = each
        .map(|(unit, file)| ((*unit).to_owned(), vec![file]))
        .collect();
    each.reverse();
    let forest = Forest::of(&frozen, each).unwrap();
    let given = frozen.with_units(&forest);

    for graph in [frozen, given] {
        let asked = |glob: &str| -> Vec<&str> {
            let units = units(&graph, glob).into_iter();
            units.filter_map(|unit| graph.unit_name(unit)).collect()
        };
        for glob in &globs() {
            let every = graph.units().filter_map(|unit| graph.unit_name(unit));
            let every: Vec<&str> = every.filter(|unit| is_named(glob, unit)).collect();
            assert_eq!(asked(glob), every, "{glob}");
        }
        assert_eq!(asked("a/**"), ["a", "a/b", "a/b.py", "a/b/c"]);
        assert_eq!(asked("a/b/**/**"), ["a/b", "a/b/c"]);
    }
}

/// A selector's unit glob looks at the run of units that its text begins and two binary searches, and not at the graph's other units.
///
/// Scenario: the graph of 1,024 files in 32 folders of 32 is given 1,056 units: each folder, `f00` to `f31`, and each file in it, as `f07/m03`; a glob under one folder, the folder with all beneath it, a glob over ten folders, and a glob of no literal start are asked as selectors.
///
/// Expected behavior:
/// - each names its units: 32, the folder's own unit and those 32, 10, and 32;
/// - each looks at two binary searches of 11 names and the names of its run: 32, 33 and 330;
/// - only the glob of no literal start looks at every unit.
#[test]
fn a_unit_glob_looks_at_its_run_of_units_and_not_at_the_graph() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let folders = (0..FOLDERS).map(|folder| format!("f{folder:02}"));
    let folders = folders.map(|folder| {
        let files = named(&graph, &folder);
        (folder, files)
    });
    let modules = graph.files().map(|file| {
        let name = graph.path(file).unwrap().trim_end_matches(".py");
        (name.to_owned(), vec![file])
    });
    let forest = Forest::of(&graph, folders.chain(modules)).unwrap();
    let graph = graph.with_units(&forest);
    let every = Followed::up_to(Point::Mentioned);
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &every,
    };
    let asked = |glob: &str| {
        let selector = Selector::read(&format!("unit:{glob}"), "").unwrap();
        LOOKED.with(|looked| looked.set(0));
        let set = selector.set(&graph, signs, None).unwrap();
        let looked = LOOKED.with(std::cell::Cell::get);
        (set.units(&graph).count(), looked)
    };
    let search = 2 * 11;

    let (under, under_looked) = asked("f07/*");
    let (whole, whole_looked) = asked("f07/**");
    let (wide, wide_looked) = asked("f0*/m03");
    let (anywhere, anywhere_looked) = asked("*/m03");

    assert_eq!(under, 32);
    assert!(under_looked <= 32 + search, "{under_looked}");
    assert_eq!(whole, 33);
    assert!(whole_looked <= 33 + search, "{whole_looked}");
    assert_eq!(wide, 10);
    assert!(wide_looked <= 330 + search, "{wide_looked}");
    assert_eq!(anywhere, 32);
    assert!(anywhere_looked >= 1056, "{anywhere_looked}");
}
