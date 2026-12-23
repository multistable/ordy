// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each thing that makes no graph, with what a freeze names of it, and the order in which a freeze looks for them.

use super::given::{edge, labelled};
use crate::build::intern::Interner;
use crate::{BuildError, Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};
use crate::{Declared, Fails, Raised};

/// How a missing import fails where nothing catches it and it is looked up
/// in no module.
const NONE: Fails = Fails {
    caught: false,
    in_a_module: false,
    raised: Raised::ModuleNotFoundError,
    installed: false,
    declared: Declared::Nothing,
    certainty: Certainty::Certain,
};

/// A content that makes no graph: what gives it to a builder, and the
/// refusal that a freeze owes it.
type Refused = (fn(&mut Builder), BuildError);

/// Returns the refusal of `given` once it is frozen.
fn refused(given: fn(&mut Builder)) -> Option<BuildError> {
    let mut builder = Builder::default();
    given(&mut builder);
    builder.freeze().err()
}

/// Gives `builder` four files, `a.py`, `m.py`, `q.py` and `z.py`.
fn four_files(builder: &mut Builder) {
    for path in ["z.py", "q.py", "a.py", "m.py"] {
        builder.file(path, Kind::Source);
    }
}

/// Gives `builder` two files of both kinds, `z.py` before `a.py`.
fn both_kinds(builder: &mut Builder) {
    for path in ["z.py", "a.py"] {
        builder.file(path, Kind::Source);
        builder.file(path, Kind::Test);
    }
}

/// Gives `builder` one file, and edges from `z.py` and to `a.py`, no files.
fn edges_of_strangers(builder: &mut Builder) {
    builder.file("m.py", Kind::Source);
    edge(builder, "z.py", "m.py");
    edge(builder, "m.py", "a.py");
}

/// Gives `builder` the units `z` and `a`, each twice.
fn units_twice(builder: &mut Builder) {
    for unit in ["z", "a", "z", "a"] {
        builder.unit(unit, &[]);
    }
}

/// Gives `builder` one file, and a unit that holds it between `z.py` and
/// `a.py`, no files.
fn unit_of_strangers(builder: &mut Builder) {
    builder.file("m.py", Kind::Source);
    builder.unit("u", &["z.py", "m.py", "a.py"]);
}

/// Gives `builder` four files, and the units `o` and `n` of `a.py` and
/// `z.py`, and `m` of `a.py`.
fn files_in_three_units(builder: &mut Builder) {
    four_files(builder);
    builder.unit("o", &["a.py", "z.py"]);
    builder.unit("n", &["a.py", "z.py"]);
    builder.unit("m", &["a.py"]);
}

/// Gives `builder` module names for `z.py` and `a.py`, no files.
fn modules_of_strangers(builder: &mut Builder) {
    builder.module("z.py", "z");
    builder.module("a.py", "a");
}

/// Gives `builder` four files, a module name of two dots in a row for
/// `a.py`, and the empty module name for `z.py`.
fn hollow_modules(builder: &mut Builder) {
    four_files(builder);
    builder.module("z.py", "");
    builder.module("a.py", "a..b");
}

/// Gives `builder` four files, and two module names each for `z.py` and
/// `a.py`.
fn two_modules_each(builder: &mut Builder) {
    four_files(builder);
    for (path, module) in [("z.py", "z"), ("z.py", "y"), ("a.py", "b"), ("a.py", "c")] {
        builder.module(path, module);
    }
}

/// Says to `builder` that `z` gives `a.py` and that `a` gives `z.py`, no
/// files.
fn names_that_give_strangers(builder: &mut Builder) {
    builder.gives("z", "a.py");
    builder.gives("a", "z.py");
}

/// Gives `builder` edges into an external package from `z.py` and from
/// `a.py`, no files.
fn external_edges_of_strangers(builder: &mut Builder) {
    builder.external("z.py", "requests", Loads::AtImport, None);
    builder.external("a.py", "requests", Loads::AtImport, None);
}

/// Gives `builder` missing imports of `z.py` and of `a.py`, no files.
fn missing_imports_of_strangers(builder: &mut Builder) {
    builder.missing("z.py", "gone", Loads::AtImport, None, NONE);
    builder.missing("a.py", "gone", Loads::AtImport, None, NONE);
}

/// Gives `builder` two dotted names whose parents give nothing, `z.y`
/// before `b.c`.
fn names_with_no_parent(builder: &mut Builder) {
    four_files(builder);
    builder.gives("z.y", "a.py");
    builder.package("b.c");
}

/// Gives `builder` edges into two external packages of two parts whose
/// first part gives nothing, `z.y` before `b.c`.
fn packages_that_are_no_import_roots(builder: &mut Builder) {
    four_files(builder);
    builder.external("a.py", "z.y", Loads::AtImport, None);
    builder.external("a.py", "b.c", Loads::AtImport, None);
}

/// Gives `builder` three missing imports whose names have an empty part:
/// one of `z.py`, then `z..y` and `b..c` of `a.py`.
fn missing_imports_that_are_none(builder: &mut Builder) {
    four_files(builder);
    builder.missing("z.py", "a..b", Loads::AtImport, None, NONE);
    builder.missing("a.py", "z..y", Loads::AtImport, None, NONE);
    builder.missing("a.py", "b..c", Loads::AtImport, None, NONE);
}

/// Each thing that makes no graph is refused with its own error, which names what comes first in order.
///
/// Scenario: the members are 14 contents, each with one kind of fault planted twice, the later one in order given first: two files of both kinds; an edge from and an edge to paths that are no files; two pairs of units of one name; a unit that holds two paths that are no files; two files in two units, one of them in a third; module names given to two paths that are no files; two files given a module name with an empty part; two files given two module names each; two dotted names said to give paths that are no files; two dotted names whose parents give nothing; edges into an external package from two paths that are no files; edges into two external packages of two parts whose first part gives nothing; missing imports of two paths that are no files; and three missing imports whose names have an empty part.
///
/// Expected behavior:
/// - a graph with none of these, whose one file, one edge, one unit's file, one edge into an external package, one missing import and what one name gives are each given twice, and whose module name is also said to give its file, freezes;
/// - each content is refused with the error of its fault, which names the path, the unit or the dotted name that comes first in order: `a.py` and not `z.py`, the units `m` and `n` and not `o`, the empty name and not `a..b`, the name `b.c` and not `z.y`, and the missing import `b..c` of `a.py`.
#[test]
fn each_thing_that_makes_no_graph_is_refused_with_what_comes_first_in_order() {
    let text = |text: &str| text.to_owned();
    let path = text("a.py");
    let unit = BuildError::Unit {
        unit: text("u"),
        path: path.clone(),
    };
    let shared = BuildError::Shared {
        path: path.clone(),
        unit: text("m"),
        other: text("n"),
    };
    let gives = BuildError::Gives {
        module: text("a"),
        path: text("z.py"),
    };
    let none = BuildError::MissingName {
        path: path.clone(),
        name: text("b..c"),
    };
    let cases: [Refused; 14] = [
        (both_kinds, BuildError::Kinds { path: path.clone() }),
        (edges_of_strangers, BuildError::Edge { path: path.clone() }),
        (units_twice, BuildError::Named { unit: text("a") }),
        (unit_of_strangers, unit),
        (files_in_three_units, shared),
        (
            modules_of_strangers,
            BuildError::Module { path: path.clone() },
        ),
        (hollow_modules, BuildError::EmptyPart { module: text("") }),
        (two_modules_each, BuildError::Modules { path: path.clone() }),
        (names_that_give_strangers, gives),
        (
            names_with_no_parent,
            BuildError::Unparented {
                module: text("b.c"),
            },
        ),
        (
            external_edges_of_strangers,
            BuildError::External { path: path.clone() },
        ),
        (
            packages_that_are_no_import_roots,
            BuildError::ImportRoot {
                package: text("b.c"),
            },
        ),
        (missing_imports_of_strangers, BuildError::Missing { path }),
        (missing_imports_that_are_none, none),
    ];

    let control = refused(|builder| {
        builder.file("a.py", Kind::Source);
        builder.file("a.py", Kind::Source);
        builder.file("b.py", Kind::Source);
        builder.unit("u", &["a.py", "a.py"]);
        builder.module("a.py", "a");
        for _ in 0..2 {
            edge(builder, "a.py", "a.py");
            builder.external("a.py", "requests", Loads::AtImport, None);
            builder.missing("a.py", "ns.gone", Loads::AtImport, None, NONE);
            builder.gives("a", "a.py");
            builder.package("ns");
        }
    });

    assert_eq!(control, None);
    for (given, expected) in cases {
        assert_eq!(refused(given), Some(expected));
    }
}

/// Gives `builder` three files, and each fault from the one at `first` to
/// the one at `last`, in the order in which a freeze looks for them.
fn faults(builder: &mut Builder, first: usize, last: usize) {
    let faults: [fn(&mut Builder); 15] = [
        |builder| {
            builder.file("k.py", Kind::Source);
            builder.file("k.py", Kind::Test);
        },
        |builder| edge(builder, "a.py", "nowhere.py"),
        |builder| {
            builder.unit("twice", &[]);
            builder.unit("twice", &[]);
        },
        |builder| builder.unit("stray", &["nowhere.py"]),
        |builder| {
            builder.unit("one", &["a.py"]);
            builder.unit("two", &["a.py"]);
        },
        |builder| builder.module("nowhere.py", "nowhere"),
        |builder| builder.module("c.py", "c."),
        |builder| {
            builder.module("a.py", "a");
            builder.module("a.py", "also");
        },
        |builder| builder.gives("lost", "nowhere.py"),
        |builder| builder.package("lone.part"),
        |builder| builder.external("nowhere.py", "requests", Loads::AtImport, None),
        |builder| builder.external("a.py", "two.parts", Loads::AtImport, None),
        |builder| builder.missing("nowhere.py", "gone", Loads::AtImport, None, NONE),
        |builder| builder.missing("a.py", "gone", Loads::AtImport, None, NONE),
        |builder| {
            for label in 0..=65_536 {
                let label = label.to_string();
                labelled(builder, "a.py", "b.py", &label);
            }
        },
    ];
    for path in ["a.py", "b.py", "c.py"] {
        builder.file(path, Kind::Source);
    }
    for fault in &faults[first..=last] {
        fault(builder);
    }
}

/// A freeze looks for what makes no graph in one order, through its last step.
///
/// Scenario: the members are 15 contents of three files. The first holds one fault of each of the first 14 kinds, and each of the next 13 holds one kind fewer, the kind that the one before it was refused for; the fifteenth holds the fourteenth kind, a missing import from the top whose first part gives nothing, and the last kind, 65,537 labels.
///
/// Expected behavior:
/// - the first 14 contents are refused, in turn, as `Kinds`, `Edge`, `Named`, `Unit`, `Shared`, `Module`, `EmptyPart`, `Modules`, `Gives`, `Unparented`, `External`, `ImportRoot`, `Missing` and `MissingName`;
/// - the fifteenth is refused as `MissingName` too, and not as `TooLarge`.
#[test]
fn a_freeze_looks_for_what_makes_no_graph_in_one_order_through_its_last_step() {
    let text = |text: &str| text.to_owned();
    let path = text("nowhere.py");
    let unit = BuildError::Unit {
        unit: text("stray"),
        path: path.clone(),
    };
    let shared = BuildError::Shared {
        path: text("a.py"),
        unit: text("one"),
        other: text("two"),
    };
    let gives = BuildError::Gives {
        module: text("lost"),
        path: path.clone(),
    };
    let none = BuildError::MissingName {
        path: text("a.py"),
        name: text("gone"),
    };
    let expected = [
        (0, 13, BuildError::Kinds { path: text("k.py") }),
        (1, 13, BuildError::Edge { path: path.clone() }),
        (
            2,
            13,
            BuildError::Named {
                unit: text("twice"),
            },
        ),
        (3, 13, unit),
        (4, 13, shared),
        (5, 13, BuildError::Module { path: path.clone() }),
        (6, 13, BuildError::EmptyPart { module: text("c.") }),
        (7, 13, BuildError::Modules { path: text("a.py") }),
        (8, 13, gives),
        (
            9,
            13,
            BuildError::Unparented {
                module: text("lone.part"),
            },
        ),
        (10, 13, BuildError::External { path: path.clone() }),
        (
            11,
            13,
            BuildError::ImportRoot {
                package: text("two.parts"),
            },
        ),
        (12, 13, BuildError::Missing { path }),
        (13, 13, none.clone()),
        (13, 14, none),
    ];

    for (first, last, expected) in expected {
        let mut builder = Builder::default();
        faults(&mut builder, first, last);

        assert_eq!(
            builder.freeze().err(),
            Some(expected),
            "faults {first} to {last}"
        );
    }
}

/// A graph of 65,536 labels freezes, and one of 65,537 is refused as too large.
///
/// Scenario: two graphs of one file are given edges from the file to itself, each by a label of its own: 65,536 of them, as many as the two bytes of an edge's mechanism tell apart, and one more.
///
/// Expected behavior:
/// - the graph of 65,536 labels freezes, and its bytes open as a graph of 65,536 mechanisms;
/// - the graph of 65,537 labels is refused as `TooLarge`.
#[test]
fn a_graph_of_65_536_labels_freezes_and_one_of_65_537_is_refused_as_too_large() {
    let labelled = |labels: u32| {
        let mut builder = Builder::default();
        builder.file("a.py", Kind::Source);
        for label in 0..labels {
            let label = label.to_string();
            labelled(&mut builder, "a.py", "a.py", &label);
        }
        builder.freeze()
    };

    let (fits, one_more) = (labelled(65_536), labelled(65_537));

    let fits = fits.unwrap();
    let opened = Snapshot::open(fits.into_bytes()).unwrap();
    assert_eq!(Graph::<Head>::of(&opened).mechanisms().len(), 65_536);
    assert_eq!(one_more.err(), Some(BuildError::TooLarge));
}

/// A module name that is empty or has an empty part is refused, and a name of whole parts is not.
///
/// Scenario: the members are 7 module names, each given to the one file of a graph of its own: the empty name, `.`, `.a`, `a.` and `a..b`; then `a` and `a_b`.
///
/// Expected behavior:
/// - each of the first five is refused as `EmptyPart`, with the name;
/// - `a` and `a_b` freeze.
#[test]
fn a_module_name_that_is_empty_or_has_an_empty_part_is_refused_and_a_name_of_whole_parts_is_not() {
    let named = |module: &str| {
        let mut builder = Builder::default();
        builder.file("a.py", Kind::Source);
        builder.module("a.py", module);
        builder.freeze().err()
    };

    for module in ["", ".", ".a", "a.", "a..b"] {
        let refused = BuildError::EmptyPart {
            module: module.to_owned(),
        };
        assert_eq!(named(module), Some(refused), "{module}");
    }
    for module in ["a", "a_b"] {
        assert_eq!(named(module), None, "{module}");
    }
}

/// A dotted name said to give something that is empty or has an empty part is refused.
///
/// Scenario: the members are 3 graphs of one file: in the first the name `a..b` is said to give the file; in the second the empty name is said to give a package with no file; in the third `.a` is said to give a package with no file.
///
/// Expected behavior:
/// - each is refused as `EmptyPart`, with the name.
#[test]
fn a_dotted_name_said_to_give_something_that_has_an_empty_part_is_refused() {
    let said = |name: &str, gives_the_file: Option<()>| {
        let mut builder = Builder::default();
        builder.file("a.py", Kind::Source);
        match gives_the_file {
            Some(()) => builder.gives(name, "a.py"),
            None => builder.package(name),
        }
        builder.freeze().err()
    };

    for (name, gives_the_file) in [("a..b", Some(())), ("", None), (".a", None)] {
        let refused = BuildError::EmptyPart {
            module: name.to_owned(),
        };
        assert_eq!(said(name, gives_the_file), Some(refused), "{name}");
    }
}

/// A builder that keeps as many paths as it can keeps no further one, and its freeze is refused as too large.
///
/// Scenario: two builders keep 2 paths at most, where a builder keeps as many as there are numbers of 4 bytes below the last, which stands for none. Each is given 2 files, the first of them twice; the second is then given a third file.
///
/// Expected behavior:
/// - the first freezes, to a graph of 2 files;
/// - the second is refused as `TooLarge`.
#[test]
fn a_builder_that_keeps_as_many_paths_as_it_can_is_refused_as_too_large_at_one_more() {
    let given = |paths: &[&str]| {
        let mut builder = Builder {
            paths: Interner::keeping(2),
            ..Builder::default()
        };
        for path in paths {
            builder.file(path, Kind::Source);
        }
        builder.freeze()
    };

    let fits = given(&["a.py", "b.py", "a.py"]);
    let one_more = given(&["a.py", "b.py", "a.py", "c.py"]);

    let fits = fits.unwrap();
    assert_eq!(Graph::<Head>::of(&fits).files().len(), 2);
    assert_eq!(one_more.err(), Some(BuildError::TooLarge));
}

/// A graph of 65,536 external packages freezes, and one of 65,537 is refused as too large.
///
/// Scenario: two graphs of one file are given edges from the file into external packages, each of an import root of its own: 65,536 of them, and one more.
///
/// Expected behavior:
/// - the graph of 65,536 external packages freezes, and holds 65,536 of them;
/// - the graph of 65,537 is refused as `TooLarge`.
#[test]
fn a_graph_of_65_536_external_packages_freezes_and_one_of_65_537_is_refused_as_too_large() {
    let entering = |packages: u32| {
        let mut builder = Builder::default();
        builder.file("a.py", Kind::Source);
        for package in 0..packages {
            builder.external("a.py", &package.to_string(), Loads::AtImport, None);
        }
        builder.freeze()
    };

    let (fits, one_more) = (entering(65_536), entering(65_537));

    let fits = fits.unwrap();
    assert_eq!(Graph::<Head>::of(&fits).externals().len(), 65_536);
    assert_eq!(one_more.err(), Some(BuildError::TooLarge));
}
