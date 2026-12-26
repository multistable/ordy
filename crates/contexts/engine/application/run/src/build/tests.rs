// SPDX-License-Identifier: MIT OR Apache-2.0
//! The build: which entries of a tree are the codebase's files and which are left out, what their facts say was not read, its projects, and the roots that the codebase is linked under.

use std::num::NonZeroU32;

use facts::{
    Cap, ContentId, Extractor, Facts, Header, Import, Imported, ParseStatus, Place, Unparsed,
};
use ports::{
    Beside, MemoryCache, MemoryParser, MemoryProjects, MemoryTree, Parser, Projects, Reading,
    Revision, StatedRoot, TreePath,
};

use super::{Stated, Threads, read};
use crate::profile::NotThrough;

use linking::{cycles, passed_over, profile_of};

/// No cache: a codebase read here reads every file from the tree.
const NO_CACHE: Option<&MemoryCache> = None;

mod beside;
mod cache;
mod digest;
mod dropped;
mod environments;
mod founding;
mod judged;
mod left;
mod linking;
mod links;
mod projects;
mod recording;
mod spawned;
mod threads;
mod through;

use recording::Recording;

/// Returns the path that `bytes` spell, which a test gives as a place inside a tree.
fn at(bytes: &[u8]) -> TreePath {
    TreePath::new(bytes).unwrap()
}

/// Returns the facts of a file that says nothing and that the grammar admits whole.
fn blank() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

/// The codebase's files are the files that stand once the tree is read through its links, whose name ends in `.py` and holds at least one character before it, and whose path is text; a link that the reading leaves out, with why, a nested tree and such a file whose path is no text are left out, each by its written path; a file named `.py` alone is neither, whatever its path.
///
/// Scenario: a tree holds the files `pkg/core.py`, `app.py`, `README.md`, `bin/mypy`, whose name ends in `py` with no dot, `.py`, `pkg/.py` and `odd\xfd/.py`, each named `.py` alone, the last in a folder named by a byte that is no UTF-8, `odd\xff.py` and `odd\xfe.txt`, the last two named by a byte that is no UTF-8; the links `venv` and `odd\xfc.py`, whose name holds a byte that is no UTF-8, which each lead outside the tree, `back\slash`, whose name holds a backslash, which leads to nothing, and `alias.py`, which leads to `app.py`; and the nested tree `vendor/lib`. It is read with a parser that reads every file as saying nothing.
///
/// Expected behavior:
/// - the codebase's files are `alias.py`, at the path of a link that is read through, `app.py` and `pkg/core.py`, in that order, each with the facts that the parser gives for the bytes that it holds;
/// - the links left out are `back\\slash`, the backslash written as two, as leading to nothing, and `odd\xfc.py`, its byte written as `\xfc`, and `venv`, each as leading outside, in that order, and the link that is read through is not left out;
/// - the nested tree left out is `vendor/lib`;
/// - the file left out for its path is `odd\xff.py`, its byte written as `\xff`, and `odd\xfe.txt`, `bin/mypy`, `.py`, `pkg/.py` and `odd\xfd/.py` are neither read nor left out.
#[test]
fn the_codebase_s_files_are_the_tree_s_files_ending_in_py_whose_path_is_text() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"pkg/core.py"), "import app\n")
        .and_then(|tree| tree.with_file(at(b"app.py"), "x = 1\n"))
        .and_then(|tree| tree.with_file(at(b"README.md"), "# app\n"))
        .and_then(|tree| tree.with_file(at(b"bin/mypy"), "import sys\n"))
        .and_then(|tree| tree.with_file(at(b".py"), "a = 1\n"))
        .and_then(|tree| tree.with_file(at(b"pkg/.py"), "b = 1\n"))
        .and_then(|tree| tree.with_file(at(b"odd\xfd/.py"), "c = 1\n"))
        .and_then(|tree| tree.with_file(at(b"odd\xff.py"), "y = 2\n"))
        .and_then(|tree| tree.with_file(at(b"odd\xfe.txt"), "z\n"))
        .and_then(|tree| tree.with_link(at(b"venv"), "/opt/env"))
        .and_then(|tree| tree.with_link(at(b"alias.py"), "app.py"))
        .and_then(|tree| tree.with_link(at(b"back\\slash"), "gone"))
        .and_then(|tree| tree.with_link(at(b"odd\xfc.py"), "/opt/env"))
        .and_then(|tree| tree.with_nested(at(b"vendor/lib")))
        .unwrap();
    let parser = MemoryParser::new(blank());

    let read = read(
        &tree,
        &parser,
        &MemoryProjects::new(),
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    let expected = vec![
        ("alias.py".to_owned(), parser.facts(b"x = 1\n")),
        ("app.py".to_owned(), parser.facts(b"x = 1\n")),
        ("pkg/core.py".to_owned(), parser.facts(b"import app\n")),
    ];
    assert_eq!(read.files, expected);
    assert_eq!(
        read.left_out.links(),
        [
            ("back\\\\slash".to_owned(), NotThrough::Nothing),
            ("odd\\xfc.py".to_owned(), NotThrough::Outside),
            ("venv".to_owned(), NotThrough::Outside)
        ]
    );
    assert_eq!(read.left_out.nested(), ["vendor/lib"]);
    assert_eq!(read.left_out.not_text(), ["odd\\xff.py"]);
}

/// A file is not admitted when its bytes are not UTF-8, it declares another encoding or the grammar refuses it, and capped when a part of it passes a cap and is not read.
///
/// Scenario: a tree holds `ok.py`, which the parser reads whole; `broken.py`, which it reads as refused at line 1; `latin.py`, whose bytes are no UTF-8; `old.py`, which it reads as declaring the encoding `latin-1`; and `deep.py`, which it reads with a part past a cap of depth, and `both.py`, as refused and with a part past a cap.
///
/// Expected behavior:
/// - the files not admitted are `both.py`, `broken.py`, `latin.py` and `old.py`, in that order;
/// - the files capped are `both.py` and `deep.py`, in that order.
#[test]
fn a_file_is_not_admitted_when_the_grammar_refuses_it_and_capped_when_a_part_passes_a_cap() {
    let line = NonZeroU32::MIN;
    let refused = ParseStatus::Invalid(vec![Unparsed {
        line,
        message: "expected an expression".to_owned(),
    }]);
    let cap = Cap::Depth { bound: 64, line };
    let mut broken = blank();
    broken.header.parse = refused.clone();
    let mut deep = blank();
    deep.header.caps = vec![cap];
    let mut both = blank();
    both.header.parse = refused;
    both.header.caps = vec![cap];
    let mut encoded = blank();
    encoded.header.parse = ParseStatus::Encoded {
        encoding: "latin-1".to_owned(),
    };
    let parser = MemoryParser::new(blank())
        .with(b"# coding: latin-1\n", encoded)
        .with(b"def (\n", broken)
        .with(b"if a:\n  pass\n", deep)
        .with(b"def (:\n", both);
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"ok.py"), "x = 1\n")
        .and_then(|tree| tree.with_file(at(b"broken.py"), "def (\n"))
        .and_then(|tree| tree.with_file(at(b"latin.py"), b"x = '\xe9'\n".to_vec()))
        .and_then(|tree| tree.with_file(at(b"deep.py"), "if a:\n  pass\n"))
        .and_then(|tree| tree.with_file(at(b"both.py"), "def (:\n"))
        .and_then(|tree| tree.with_file(at(b"old.py"), "# coding: latin-1\n"))
        .unwrap();

    let read = read(
        &tree,
        &parser,
        &MemoryProjects::new(),
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    assert_eq!(
        read.not_admitted(),
        ["both.py", "broken.py", "latin.py", "old.py"]
    );
    assert_eq!(read.capped(), ["both.py", "deep.py"]);
}

/// Returns the facts of a file that imports `module` at its top level.
fn importing(module: &str) -> Facts {
    let place = Place {
        line: NonZeroU32::MIN,
        column: NonZeroU32::MIN,
    };
    let mut facts = blank();
    facts.imports = vec![Import {
        imported: Imported::Module {
            module: module.to_owned(),
            alias: None,
        },
        place,
        within: None,
        lazy: false,
        used_while_loading: None,
    }];
    facts
}

/// Returns the codebase read from a tree of `files`, each with its text, each of whose facts import the modules that a line `import <module>` of its text names.
fn reading(files: &[(&[u8], &str)]) -> super::read::AsRead {
    reading_with(files, &MemoryProjects::new())
}

/// Returns the codebase read from a tree of `files`, as [`reading`] reads it, each project's file read by `projects`.
fn reading_with(files: &[(&[u8], &str)], projects: &impl Projects) -> super::read::AsRead {
    let mut tree = MemoryTree::new(Revision::Working);
    let mut parser = MemoryParser::new(blank());
    for (path, text) in files {
        tree = tree.with_file(at(path), *text).unwrap();
        let mut facts = blank();
        for line in text.lines() {
            if let Some(module) = line.strip_prefix("import ") {
                facts.imports.extend(importing(module).imports);
            }
        }
        parser = parser.with(text.as_bytes(), facts);
    }
    read(&tree, &parser, projects, Threads::ONE, NO_CACHE).unwrap()
}

/// The codebase is linked under the roots given, or under those inferred from its projects, and a given root under which no file stands is named.
///
/// Scenario: a tree holds `pkg/a.py`, which imports `pkg.b`, and `pkg/b.py`, which imports `pkg.a`. It is linked with no root given, then with the root `pkg`, then with the roots `pkg` and `lib`, the root `.`, and the root `pk`.
///
/// Expected behavior:
/// - with no root given, its root is the top, and its one cycle holds `pkg/a.py` and `pkg/b.py`;
/// - under `pkg`, where `pkg.a` and `pkg.b` name an external package, it holds no cycle;
/// - under `pkg` and `lib`, the root `lib`, which holds no file, is named as given;
/// - under `.`, its one cycle is the same;
/// - under `pk`, the start of a folder's name and no folder, `pk` is named as given.
#[test]
fn the_codebase_is_linked_under_the_roots_given_or_inferred() {
    let read = reading(&[
        (b"pkg/a.py", "import pkg.b\n"),
        (b"pkg/b.py", "import pkg.a\n"),
    ]);
    let both = vec![vec!["pkg/a.py".to_owned(), "pkg/b.py".to_owned()]];
    let given = |root: &str| graph::Unfound::Given {
        root: root.to_owned(),
    };

    assert_eq!(cycles(&read, &[]), Ok(both.clone()));
    assert_eq!(cycles(&read, &["pkg"]), Ok(Vec::new()));
    assert_eq!(cycles(&read, &["pkg", "lib"]), Err(given("lib")));
    assert_eq!(cycles(&read, &["."]), Ok(both));
    assert_eq!(cycles(&read, &["pk"]), Err(given("pk")));
}

/// A folder that holds a `pyproject.toml` is a project, whose file is read for its roots: the folders that it states are roots, and a file of a form that is not read leaves the root inferred and is named.
///
/// Scenario: a tree holds `pyproject.toml` at its top, which the reader reads as a form that is not read; `lib/pyproject.toml`, which it reads as stating `lib/src`; `odd\xff/pyproject.toml`, under a folder named by a byte that is no UTF-8; and `lib/src/kit/a.py` and `lib/src/kit/b.py`, which import `kit.b` and `kit.a`. It is read, and linked with no root given. Then the same tree with no `pyproject.toml` is.
///
/// Expected behavior:
/// - the reader is asked of `lib` and of `.`, in the order of their files' paths, each with the paths of the tree's files that are text, and never of the folder whose path is no text;
/// - the projects are `lib`, of `lib/pyproject.toml`, stating `lib/src`, and `.`, of `pyproject.toml`, of a form that is not read;
/// - the one cycle holds `lib/src/kit/a.py` and `lib/src/kit/b.py`, under the root `lib/src`;
/// - the one project passed over is `.`, by `pyproject.toml`, for its form;
/// - with no project, `kit` names an external package, there is no cycle, and no project is passed over.
#[test]
fn a_folder_that_holds_a_pyproject_toml_is_a_project_whose_file_is_read_for_its_roots() {
    let kit: [(&[u8], &str); 2] = [
        (b"lib/src/kit/a.py", "import kit.b\n"),
        (b"lib/src/kit/b.py", "import kit.a\n"),
    ];
    let recording = Recording::of(
        MemoryProjects::new()
            .with(
                b"[lib]\n",
                Reading::Roots(vec![StatedRoot::itself("lib/src")]),
            )
            .with(
                b"[top]\n",
                Reading::NotRead("`setup.py` stands beside the file".to_owned()),
            ),
    );
    let project = reading_with(
        &[
            kit[0],
            kit[1],
            (b"lib/pyproject.toml", "[lib]\n"),
            (b"odd\xff/pyproject.toml", "[odd]\n"),
            (b"pyproject.toml", "[top]\n"),
        ],
        &recording,
    );
    let none = reading(&kit);

    let paths: Vec<String> = [
        "lib/pyproject.toml",
        "lib/src/kit/a.py",
        "lib/src/kit/b.py",
        "pyproject.toml",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
        recording.asked.into_inner(),
        [("lib".to_owned(), paths.clone()), (".".to_owned(), paths)]
    );
    let stated = |folder: &str, file: &str, reading: Reading| Stated {
        folder: folder.to_owned(),
        file: file.to_owned(),
        reading,
    };
    assert_eq!(
        project.projects,
        [
            stated(
                "lib",
                "lib/pyproject.toml",
                Reading::Roots(vec![StatedRoot::itself("lib/src")])
            ),
            stated(
                ".",
                "pyproject.toml",
                Reading::NotRead("`setup.py` stands beside the file".to_owned())
            ),
        ]
    );
    assert_eq!(
        cycles(&project, &[]),
        Ok(vec![vec![
            "lib/src/kit/a.py".to_owned(),
            "lib/src/kit/b.py".to_owned()
        ]])
    );
    assert_eq!(passed_over(&project), Ok(vec!["pyproject.toml".to_owned()]));
    assert_eq!(cycles(&none, &[]), Ok(Vec::new()));
    assert_eq!(passed_over(&none), Ok(Vec::new()));
}

/// The codebase is linked under the roots given in their order, which decides the file that a name gives.
///
/// Scenario: a tree holds `a/m.py`, which imports `n`, `a/n.py`, which imports `m`, and `b/m.py`, which imports nothing. It is linked under the roots `a` and `b`, given in that order, and then under `b` and `a`.
///
/// Expected behavior:
/// - under `a` and `b`, `m` gives `a/m.py`, and the one cycle holds `a/m.py` and `a/n.py`;
/// - under `b` and `a`, `m` gives `b/m.py`, and there is no cycle.
#[test]
fn the_codebase_is_linked_under_the_roots_given_in_their_order() {
    let read = reading(&[
        (b"a/m.py", "import n\n"),
        (b"a/n.py", "import m\n"),
        (b"b/m.py", "x = 1\n"),
    ]);

    assert_eq!(
        cycles(&read, &["a", "b"]),
        Ok(vec![vec!["a/m.py".to_owned(), "a/n.py".to_owned()]])
    );
    assert_eq!(cycles(&read, &["b", "a"]), Ok(Vec::new()));
}

/// The codebase is linked under the roots that a project's file states, in their order, which decides the file that a name gives.
///
/// Scenario: a tree holds `a/m.py`, which imports `n`, `a/n.py`, which imports `m`, `b/m.py`, which imports nothing, and the top's `pyproject.toml`. It is read with the file read as stating the roots `a` and `b`, in that order, and then `b` and `a`, and linked under the roots of its projects.
///
/// Expected behavior:
/// - under `a` and `b`, `m` gives `a/m.py`, and the one cycle holds `a/m.py` and `a/n.py`;
/// - under `b` and `a`, `m` gives `b/m.py`, and there is no cycle.
#[test]
fn the_codebase_is_linked_under_the_roots_that_a_project_states_in_their_order() {
    let stating = |roots: &[&str]| {
        let projects = MemoryProjects::new().with(
            b"[project]\n",
            Reading::Roots(roots.iter().map(|root| StatedRoot::itself(root)).collect()),
        );
        reading_with(
            &[
                (b"a/m.py", "import n\n"),
                (b"a/n.py", "import m\n"),
                (b"b/m.py", "x = 1\n"),
                (b"pyproject.toml", "[project]\n"),
            ],
            &projects,
        )
    };

    let first = stating(&["a", "b"]);
    let second = stating(&["b", "a"]);

    assert_eq!(
        cycles(&first, &[]),
        Ok(vec![vec!["a/m.py".to_owned(), "a/n.py".to_owned()]])
    );
    assert_eq!(cycles(&second, &[]), Ok(Vec::new()));
}

/// A project's file is read with what stands beside it in its own folder once the tree is read through its links, each file and each link by its name: a link that is read through to a file as a file, a link that is left out as a link, and a link that is read through to a folder as neither; the paths that it is read with are those of the files that stand, at paths through links too.
///
/// Scenario: a tree holds `pyproject.toml`, `app.py` and `notes.txt` at its top, and there the links `alias.py`, to `app.py`, `build.cfg`, to `/etc/build.cfg`, outside the tree, and `mirror`, to the folder `lib/deep`; the nested tree `vendor`, and `odd\xff.txt`, named by a byte that is no UTF-8; and, in the folder `lib`, `lib/pyproject.toml`, `lib/core.py`, the link `lib/alias.cfg`, to `../notes.txt`, and `lib/deep/more.py`, in a folder of that project. It is read with a reader that keeps what it is asked.
///
/// Expected behavior:
/// - the reader is asked of `lib` and then of `.`, each with the paths of the nine files that stand and whose path is text, `alias.py`, `lib/alias.cfg` and `mirror/more.py` among them, and not `build.cfg`, which is left out;
/// - beside the file of `lib` stand the files `alias.cfg` and `core.py`, and nothing of its folder `deep` or of the top;
/// - beside the top's file stand the file `alias.py`, the file `app.py`, the link `build.cfg` and the file `notes.txt`: not the project's own file, the link `mirror`, the nested tree, the file whose name is no text, or anything of the folder `lib`.
#[test]
fn a_project_s_file_is_read_with_each_file_and_each_link_that_stands_beside_it() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"pyproject.toml"), "[top]\n")
        .and_then(|tree| tree.with_file(at(b"app.py"), "x = 1\n"))
        .and_then(|tree| tree.with_file(at(b"notes.txt"), "notes\n"))
        .and_then(|tree| tree.with_link(at(b"alias.py"), "app.py"))
        .and_then(|tree| tree.with_link(at(b"build.cfg"), "/etc/build.cfg"))
        .and_then(|tree| tree.with_link(at(b"mirror"), "lib/deep"))
        .and_then(|tree| tree.with_nested(at(b"vendor")))
        .and_then(|tree| tree.with_file(at(b"odd\xff.txt"), "odd\n"))
        .and_then(|tree| tree.with_file(at(b"lib/pyproject.toml"), "[lib]\n"))
        .and_then(|tree| tree.with_file(at(b"lib/core.py"), "y = 2\n"))
        .and_then(|tree| tree.with_link(at(b"lib/alias.cfg"), "../notes.txt"))
        .and_then(|tree| tree.with_file(at(b"lib/deep/more.py"), "z = 3\n"))
        .unwrap();
    let recording = Recording::of(MemoryProjects::new());

    read(
        &tree,
        &MemoryParser::new(blank()),
        &recording,
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    let paths: Vec<String> = [
        "alias.py",
        "app.py",
        "lib/alias.cfg",
        "lib/core.py",
        "lib/deep/more.py",
        "lib/pyproject.toml",
        "mirror/more.py",
        "notes.txt",
        "pyproject.toml",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
        recording.asked.into_inner(),
        [("lib".to_owned(), paths.clone()), (".".to_owned(), paths)]
    );
    let file = |name: &str| Beside::File(name.to_owned());
    let link = |name: &str| Beside::Link(name.to_owned());
    let mut beside = recording.beside.into_inner();
    assert_eq!(
        beside.first(),
        Some(&("lib".to_owned(), vec![file("alias.cfg"), file("core.py")]))
    );
    assert_eq!(
        beside.pop(),
        Some((
            ".".to_owned(),
            vec![
                file("alias.py"),
                file("app.py"),
                link("build.cfg"),
                file("notes.txt")
            ]
        ))
    );
}

/// The paths of the tree's files that a project's file is read with are those whose path is text: a nested tree, and a file whose path is no text, are none of them.
///
/// Scenario: a tree holds `pyproject.toml` and `app.py`; the nested tree `vendor`; and `odd\xff.py`, named by a byte that is no UTF-8. It is read with a reader that keeps what it is asked.
///
/// Expected behavior:
/// - the reader is asked once, of `.`, with the paths `app.py` and `pyproject.toml` alone.
#[test]
fn the_paths_beside_a_project_s_file_are_the_tree_s_files_whose_path_is_text() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"pyproject.toml"), "[top]\n")
        .and_then(|tree| tree.with_file(at(b"app.py"), "x = 1\n"))
        .and_then(|tree| tree.with_nested(at(b"vendor")))
        .and_then(|tree| tree.with_file(at(b"odd\xff.py"), "y = 2\n"))
        .unwrap();
    let recording = Recording::of(MemoryProjects::new());

    read(
        &tree,
        &MemoryParser::new(blank()),
        &recording,
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    let beside = vec!["app.py".to_owned(), "pyproject.toml".to_owned()];
    assert_eq!(recording.asked.into_inner(), [(".".to_owned(), beside)]);
}
