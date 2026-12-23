// SPDX-License-Identifier: MIT OR Apache-2.0
//! A missing import whose missing part the tree declares an extension module, by a stub or by a Cython source or a template of one where the part's file would stand, and one beside such a file that the tree does not declare (2.90 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use facts::Facts;

use super::super::{from, given, module, says};
use crate::link::{Codebase, Declaring, LazyMode, Written, link_spread};
use crate::{Declared, Graph, Head, InTurn, Kind, Snapshot};

/// The files of the codebase under the root `src`: the package `fast`, its
/// plain module `models`, and the files whose imports are asked.
const FILES: [&str; 6] = [
    "src/fast/__init__.py",
    "src/fast/models.py",
    "src/fast/from_it.py",
    "src/fast/whole.py",
    "src/fast/below.py",
    "src/fast/app.py",
];

/// The other paths of the tree: a stub and a folder of stubs, a Cython
/// source and two templates of one, a stub of the plain module, a file
/// named for a module that is no declaration, a stub at the top of the
/// root, and a Cython source in a folder whose name starts as a
/// template's.
const BESIDE: [&str; 9] = [
    "src/fast/_stubbed.pyi",
    "src/fast/_folded/__init__.pyi",
    "src/fast/_cython.pyx",
    "src/fast/_template.pyx.tp",
    "src/fast/_filled.pyx.in",
    "src/fast/models.pyi",
    "src/fast/settings.yaml",
    "src/_elsewhere.pyi",
    "src/fast/_odd.pyx.d/inner.pyx",
];

/// The parts under `fast` that `app.py` imports whole: a Cython source and
/// two templates of one, then slips beside a stub, a source and a template,
/// a file of another ending, a stub in another folder and a source under a
/// folder named as a template.
const PARTS: [&str; 9] = [
    "_cython",
    "_template",
    "_filled",
    "_stubbedd",
    "_cytho",
    "_templat",
    "settings",
    "_elsewhere",
    "_odd",
];

/// The files that import `fast._stubbed`, each in its own form.
const STUBBED: [&str; 3] = [
    "src/fast/from_it.py",
    "src/fast/whole.py",
    "src/fast/below.py",
];

/// Returns what the file at `path` says: the imports that the test below
/// asks of it.
fn said(path: &str) -> Facts {
    match path {
        "src/fast/from_it.py" => says(vec![from("fast", "_stubbed")], Vec::new()),
        "src/fast/whole.py" => says(vec![module("fast._stubbed")], Vec::new()),
        "src/fast/below.py" => says(vec![from("fast._stubbed", "go")], Vec::new()),
        "src/fast/app.py" => {
            let mut imports = vec![module("fast._folded.x"), module("fast._foldedd.x")];
            imports.extend(PARTS.iter().map(|part| module(&format!("fast.{part}"))));
            imports.extend([from("fast.models", "Thing"), module("fast.models.sub")]);
            says(imports, Vec::new())
        }
        _ => says(Vec::new(), Vec::new()),
    }
}

/// Returns the graph of `FILES` under the root `src`, each file saying what
/// `facts` gives for its path, linked with `BESIDE` and the files as the
/// tree's paths, of which those that may declare an extension module are
/// read.
fn linked(facts: &dyn Fn(&str) -> Facts) -> Snapshot {
    let said: Vec<Facts> = FILES.iter().map(|path| facts(path)).collect();
    let found = given(&["src"]);
    let codebase = Codebase {
        files: FILES
            .iter()
            .zip(&said)
            .map(|(path, facts)| Written {
                path,
                kind: Kind::Source,
                facts,
            })
            .collect(),
        found: &found,
        lazy: LazyMode::Normal,
    };
    let declaring = Declaring::of(FILES.iter().chain(&BESIDE).copied());
    let builder = link_spread(&codebase, (&|_| false, &declaring), &InTurn).unwrap();
    builder.freeze().unwrap()
}

/// A missing import is declared an extension module where a stub, `<part>.pyi` or `<part>/__init__.pyi`, or a Cython source or a template of one, a file named as the part followed by `.pyx`, whole or up to a dot, stands in the folder in which its missing part is looked up, whichever part of the name is the missing one and whatever the form of the statement; it then writes no missing name. A slip beside each such file, a file of another ending, a stub in another folder, a folder whose name starts as a template's and a name below a plain module with a stub beside it are declared nothing.
///
/// Scenario: under the root `src`, the package `fast` holds the plain module `models.py` beside `models.pyi`, and the tree holds `BESIDE`. the files of `STUBBED` hold `from fast import _stubbed`, `import fast._stubbed` and `from fast._stubbed import go`; and `app.py` holds `import fast._folded.x` and `import fast._foldedd.x`, an import of each part of `PARTS` under `fast`, then `from fast.models import Thing` and `import fast.models.sub`.
///
/// Expected behavior:
/// - `from_it.py` keeps no missing import, its statement naming `fast/__init__.py` (2.17); `whole.py` and `below.py` each keep their one, `fast._stubbed` and `fast._stubbed.go`, declared an extension module by a stub alone; none of the three writes a missing name;
/// - of `app.py`, `fast._folded.x` is declared an extension module by a stub alone, and `fast._cython`, `fast._template` and `fast._filled` by a Cython source; the slips, `fast.settings`, `fast._elsewhere`, `fast._odd` and `fast.models.sub` are not, and `from fast.models import Thing` names `fast/models.py` (2.17), whatever its stub says;
/// - `app.py` writes a missing name by each that is declared nothing and not looked up in a module: the slips, `fast._elsewhere`, `fast._odd` and `fast.settings`, and not `fast.models.sub`, looked up in the module `models.py` (2.61).
#[test]
fn a_missing_part_that_a_stub_or_a_cython_source_declares_is_an_extension_module() {
    let snapshot = linked(&said);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let declared = |path: &str| -> BTreeMap<&str, Declared> {
        let file = graph.file(path).unwrap();
        graph
            .missing_from(file)
            .map(|import| (import.name, graph.missing_fails(import).unwrap().declared))
            .collect()
    };
    let writing = |path: &str| -> Vec<&str> {
        let file = graph.file(path).unwrap();
        graph
            .writing_from(file)
            .filter_map(|written| graph.written(written))
            .collect()
    };
    assert_eq!(
        STUBBED.map(declared),
        [
            BTreeMap::new(),
            BTreeMap::from([("fast._stubbed", Declared::Stub)]),
            BTreeMap::from([("fast._stubbed.go", Declared::Stub)]),
        ]
    );
    assert!(STUBBED.iter().all(|path| writing(path).is_empty()));
    assert_eq!(
        declared("src/fast/app.py"),
        BTreeMap::from([
            ("fast._cython", Declared::Cython),
            ("fast._cytho", Declared::Nothing),
            ("fast._elsewhere", Declared::Nothing),
            ("fast._filled", Declared::Cython),
            ("fast._folded.x", Declared::Stub),
            ("fast._foldedd.x", Declared::Nothing),
            ("fast._odd", Declared::Nothing),
            ("fast._stubbedd", Declared::Nothing),
            ("fast._templat", Declared::Nothing),
            ("fast._template", Declared::Cython),
            ("fast.models.sub", Declared::Nothing),
            ("fast.settings", Declared::Nothing),
        ])
    );
    assert_eq!(
        writing("src/fast/app.py"),
        [
            "fast._cytho",
            "fast._elsewhere",
            "fast._foldedd.x",
            "fast._odd",
            "fast._stubbedd",
            "fast._templat",
            "fast.settings",
        ]
    );
}
