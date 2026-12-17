// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a file's module name and of what a dotted name gives, each against a statement of `docs/spec/graph.md`; `tests/reading.rs` holds those of the edges read, `tests/possible.rs` those of the one edge read as possible, `tests/namespace.rs` those of a namespace package, `tests/several.rs` those of a file's own project and of the names that several files bear, `tests/lacking.rs` those of a part that a package lacks, `tests/orders.rs` those of the names that extend a path, `tests/exact.rs` those of the lookup where no root is given, held to every allowed order gone over, `tests/statements.rs` that of the statements of one file told apart, `tests/lines.rs` those of the line that each edge keeps, `tests/found.rs` those of a tree's files and of the roots, `tests/by_project.rs` those of what finding the roots gives, project by project, `tests/judged.rs` those of the path judged for a stated root, `tests/stated.rs` those of what a project's file states of its roots, and `tests/kinds.rs` those of a file's kind.

use super::{
    Codebase, Dropped, Found, Given, KEYWORDS, Passed, Project, Root, Source, StatedRoot, States,
    Unfound, look_up, module_name, package, roots, writable,
};

mod by_project;
mod exact;
mod found;
mod judged;
mod kinds;
mod lacking;
mod lines;
mod links;
mod namespace;
mod orders;
mod possible;
mod reading;
mod several;
mod stated;
mod statements;

/// Returns the list of `texts`, each owned.
fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|&text| text.to_owned()).collect()
}

/// Returns `roots` as a file states them where the path judged for each is the root itself.
fn itself(roots: &[&str]) -> Vec<StatedRoot> {
    roots.iter().map(|root| StatedRoot::itself(root)).collect()
}

/// Returns the project at `folder`, whose file says `states`.
fn project(folder: &str, states: States) -> Project {
    Project {
        folder: folder.to_owned(),
        states,
    }
}

/// Returns the root `folder` that the file `states` states.
fn stated(folder: &str, states: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Stated(states.to_owned()),
    }
}

/// The three lists that are read from what finding roots gives: the codebase's roots in their order, the stated roots dropped, and the projects passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Lists {
    /// The roots, in their order.
    roots: Vec<Root>,
    /// The stated roots dropped.
    dropped: Vec<Dropped>,
    /// The projects passed over.
    passed: Vec<Passed>,
}

/// Returns the three lists read from what `roots` finds for `files`, `given` and `projects`, or why it finds none.
fn lists(files: &[String], given: &[String], projects: &[Project]) -> Result<Lists, Unfound> {
    roots(files, given, projects).map(|found| Lists {
        roots: found.roots(),
        dropped: found.dropped(),
        passed: found.passed(),
    })
}

/// Returns the codebase of `files` under the given `roots`, with no import.
fn codebase(files: &[&str], roots: &[&str]) -> Codebase {
    Codebase {
        files: owned(files),
        found: Found::Given(owned(roots)),
        imports: Vec::new(),
        binds: Vec::new(),
        installs: Vec::new(),
    }
}

/// Returns what `name` gives in `codebase`: the files on the way, what the
/// whole name gives, and whether its first part gives something.
fn looked(name: &str, codebase: &Codebase) -> (Vec<String>, Given, bool) {
    let none = (Vec::new(), Given::Nothing, false);
    look_up(name, "", codebase)
        .into_iter()
        .next()
        .map_or(none, |looked| {
            (looked.on_the_way, looked.gives, looked.first)
        })
}

/// Returns the file `path` as what a name gives.
fn file(path: &str) -> Given {
    Given::File(path.to_owned())
}

/// A file's name under a root is its path from the root, its ending dropped and its parts joined by dots, an `__init__.py` naming its folder, and a file that no statement can write has none.
///
/// Scenario: the members are seventeen files, each alone in its codebase, beside its root and the module name that 1.8 to 1.10 of the graph page give it: a module, an `__init__.py` and a `__main__.py`, names that are a soft keyword, not ASCII and in capitals, and a file under a root that is a folder; then an `__init__.py` in its root, parts that are no identifier or are a keyword, two other endings, a stub's among them, a file that its root does not hold, and a file of a folder whose name its root's name only opens.
///
/// Expected behavior:
/// - each of the seven files that a statement can write has the module name beside it;
/// - each of the ten others has none.
#[test]
fn a_file_s_module_name_is_its_path_from_its_root_and_a_file_that_no_statement_writes_has_none() {
    let named = [
        ("billing/ledger.py", ".", "billing.ledger"),
        ("billing/__init__.py", ".", "billing"),
        ("pkg/__main__.py", ".", "pkg.__main__"),
        ("match.py", ".", "match"),
        ("caf\u{e9}.py", ".", "caf\u{e9}"),
        ("Upper.py", ".", "Upper"),
        ("src/pkg/x.py", "src", "pkg.x"),
    ];
    let unnamed = [
        ("__init__.py", "."),
        ("src/__init__.py", "src"),
        ("my-mod.py", "."),
        ("1x.py", "."),
        ("class.py", "."),
        ("pkg/class/x.py", "."),
        ("notes.txt", "."),
        ("p.pyi", "."),
        ("tools/gen.py", "src"),
        ("srcx/a.py", "src"),
    ];
    let name = |file: &str, root: &str| module_name(file, &codebase(&[file], &[root]));

    let read = named.map(|(file, root, _)| name(file, root));
    let lacking = unnamed.map(|(file, root)| name(file, root));

    assert_eq!(
        read,
        named.map(|(_, _, name)| Some(name.to_owned())),
        "{named:?}"
    );
    assert_eq!(lacking, [const { None }; 10], "{unnamed:?}");
}

/// A file whose name is a keyword of Python has no module name, each of the thirty-five, which are the model's public list, and one whose name is a soft keyword has one.
///
/// Scenario: the members are the thirty-five keywords of Python, written out here, each as the name of a file under the top, alone in its codebase; and the four soft keywords `match`, `case`, `type` and `_`, each likewise.
///
/// Expected behavior:
/// - no file named for a keyword has a module name;
/// - each file named for a soft keyword has that name;
/// - the model's public list of keywords is the thirty-five, in their order.
#[test]
fn a_file_named_for_a_keyword_has_no_module_name_and_one_named_for_a_soft_keyword_has() {
    let keywords = [
        "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
        "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global",
        "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return",
        "try", "while", "with", "yield",
    ];
    let soft = ["match", "case", "type", "_"];
    let name = |word: &str| {
        let file = format!("{word}.py");
        module_name(&file, &codebase(&[&file], &["."]))
    };

    let of_keywords = keywords.map(name);
    let of_soft = soft.map(name);

    assert_eq!(of_keywords, [const { None }; 35]);
    assert_eq!(of_soft, soft.map(|word| Some(word.to_owned())));
    assert_eq!(KEYWORDS, keywords);
}

/// A part is one that an import statement can write where its first character is `_` or starts an identifier of Python and each other continues one, by Unicode's tables, and a part is taken as it is written, with no normal form.
///
/// Scenario: the members are twelve parts, each asked whether a statement can write it. Seven that Python compiles: `l`, U+00B7 and `l`, whose middle dot continues an identifier and is no letter or digit; U+0915, U+094D and U+0937, whose sign in the middle continues one; U+2118 alone, which starts one and is no letter; U+00AA alone; `_`; `a9`; and U+FB01 and `le`, whose normal form NFKC is `file`. And five that it refuses: `a` and U+00B2, a digit of a sort that continues none; U+24B6 alone, a letter of a sort that starts none; U+00B7 and `l`, whose first character only continues one; `9a`; and the empty part. Then the file named U+FB01 and `le.py`, alone under the top, is asked its module name.
///
/// Expected behavior:
/// - each of the seven can be written, and none of the five;
/// - the file's module name is its name as it is written, with U+FB01, where Python folds it to `file`.
#[test]
fn a_part_is_an_identifier_by_unicode_s_tables_and_is_taken_as_it_is_written() {
    let compiled = [
        "l\u{b7}l",
        "\u{915}\u{94d}\u{937}",
        "\u{2118}",
        "\u{aa}",
        "_",
        "a9",
        "\u{fb01}le",
    ];
    let refused = ["a\u{b2}", "\u{24b6}", "\u{b7}l", "9a", ""];
    let ligature = "\u{fb01}le.py";

    let can = compiled.map(writable);
    let cannot = refused.map(writable);
    let named = module_name(ligature, &codebase(&[ligature], &["."]));

    assert_eq!(can, [true; 7], "{compiled:?}");
    assert_eq!(cannot, [false; 5], "{refused:?}");
    assert_eq!(named, Some("\u{fb01}le".to_owned()));
}

/// A file's module name is its name under the deepest root by which the lookup gives that file, and a file that no root's name gives has none.
///
/// Scenario: four codebases. Under the top and `src`, in both orders, `src/pkg/x.py` and `tests/t.py`. Under the top and then `src`, the package `src` itself, with `src/__init__.py` and `src/mod.py`. Under the top and `src`, in both orders, `src/pkg/x.py` beside a package `pkg` at the top, which hides it. And under the top, the module `p.py` beside the package `p`.
///
/// Expected behavior:
/// - `src/pkg/x.py` is `pkg.x` and `tests/t.py` is `tests.t`, in both orders of the roots;
/// - `src/__init__.py` is `src`, its name under the top, and `src/mod.py` is `mod`, its name under `src`;
/// - the hidden `src/pkg/x.py` is `src.pkg.x`, its name under the top, in both orders, since `pkg.x` gives no file;
/// - `p/__init__.py` is `p`, and `p.py`, which the name `p` does not give, has no module name.
#[test]
fn a_file_s_module_name_is_its_name_under_the_deepest_root_by_which_the_lookup_gives_it() {
    let orders = [[".", "src"], ["src", "."]];
    let plain = orders.map(|roots| codebase(&["src/pkg/x.py", "tests/t.py"], &roots));
    let package = codebase(&["src/__init__.py", "src/mod.py"], &[".", "src"]);
    let hidden = orders.map(|roots| codebase(&["pkg/__init__.py", "src/pkg/x.py"], &roots));
    let beside = codebase(&["p.py", "p/__init__.py"], &["."]);
    let some = |name: &str| Some(name.to_owned());

    let inner = plain
        .each_ref()
        .map(|given| module_name("src/pkg/x.py", given));
    let outer = plain
        .each_ref()
        .map(|given| module_name("tests/t.py", given));
    let of_package = ["src/__init__.py", "src/mod.py"].map(|file| module_name(file, &package));
    let of_hidden = hidden
        .each_ref()
        .map(|given| module_name("src/pkg/x.py", given));
    let of_beside = ["p/__init__.py", "p.py"].map(|file| module_name(file, &beside));

    assert_eq!(inner, [some("pkg.x"), some("pkg.x")]);
    assert_eq!(outer, [some("tests.t"), some("tests.t")]);
    assert_eq!(of_package, [some("src"), some("mod")]);
    assert_eq!(of_hidden, [some("src.pkg.x"), some("src.pkg.x")]);
    assert_eq!(of_beside, [some("p"), None]);
}

/// A file's package is its module name where it is an `__init__.py`, and that name less its last part otherwise, and a file directly under its root or with no module name has none.
///
/// Scenario: under the top, the package `a.b` with its module `q` in a folder `a` with no `__init__.py`, the module `ns.q` in a folder with no `__init__.py`, the module `m` and the file `my-mod.py`; the package of each of five files is asked.
///
/// Expected behavior:
/// - `a/b/q.py` and `a/b/__init__.py` are each of the package `a.b`, and `ns/q.py` of `ns`;
/// - `m.py` and `my-mod.py` have no package.
#[test]
fn a_file_s_package_is_its_module_name_for_an_init_and_that_name_less_its_last_part_otherwise() {
    let files = [
        "a/b/q.py",
        "a/b/__init__.py",
        "ns/q.py",
        "m.py",
        "my-mod.py",
    ];
    let given = codebase(&files, &["."]);

    let packages = files.map(|file| package(file, &given));

    assert_eq!(
        packages,
        [
            Some("a.b".to_owned()),
            Some("a.b".to_owned()),
            Some("ns".to_owned()),
            None,
            None
        ]
    );
}

/// A dotted name is looked up part by part, and gives the file of its last part with the file of each part before it on the way, or nothing from the first part that no place holds.
///
/// Scenario: under the top, the packages `a` and `a.b`, the modules `a.b.c`, `a.b.d` and `a.e`, and the module `m`; nine names are looked up: three that give a file, four whose later part is held nowhere or is asked of a module, one whose first part is held nowhere, and a package named by the word `__init__`.
///
/// Expected behavior:
/// - `a.b.c`, `a.b` and `a` each give their file, with `a/__init__.py` and then `a/b/__init__.py` on the way as far as the name goes;
/// - `a.b.nothing`, `a.b.c.deeper`, `a.x.y` and `m.sub` each give nothing, their first part held, with every file up to the part that fails on the way, the module `a/b/c.py` and the module `m.py` among them;
/// - `zz_external.sub` gives nothing, its first part held nowhere, with nothing on the way;
/// - `a.__init__` gives nothing, with `a/__init__.py` on the way.
#[test]
fn a_dotted_name_is_looked_up_part_by_part_with_each_file_before_its_last_part_on_the_way() {
    let given = codebase(
        &[
            "a/__init__.py",
            "a/b/__init__.py",
            "a/b/c.py",
            "a/b/d.py",
            "a/e.py",
            "m.py",
        ],
        &["."],
    );
    let (a, b) = ("a/__init__.py", "a/b/__init__.py");

    let found = ["a.b.c", "a.b", "a"].map(|name| looked(name, &given));
    let failed = ["a.b.nothing", "a.b.c.deeper", "a.x.y", "m.sub"].map(|name| looked(name, &given));
    let external = looked("zz_external.sub", &given);
    let init = looked("a.__init__", &given);

    assert_eq!(
        found,
        [
            (owned(&[a, b]), file("a/b/c.py"), true),
            (owned(&[a]), file(b), true),
            (Vec::new(), file(a), true),
        ]
    );
    assert_eq!(
        failed,
        [
            (owned(&[a, b]), Given::Nothing, true),
            (owned(&[a, b, "a/b/c.py"]), Given::Nothing, true),
            (owned(&[a]), Given::Nothing, true),
            (owned(&["m.py"]), Given::Nothing, true),
        ]
    );
    assert_eq!(external, (Vec::new(), Given::Nothing, false));
    assert_eq!(init, (owned(&[a]), Given::Nothing, true));
}

/// In one place a package's `__init__.py` is taken before a module of the same name, and a module before a folder with no `__init__.py`, which is a package with no file where a file stands under it.
///
/// Scenario: under the top, `p/__init__.py` and `p/q.py` beside `p.py`; `s.py` beside `s/t.py`, whose folder has no `__init__.py`; `w/x.py` alone in its folder; `docs/readme.md`; and `a/__init__.py` with `a/sub/m.py`, whose folder has no `__init__.py`. Twelve names are looked up.
///
/// Expected behavior:
/// - `p` gives `p/__init__.py` and `p.q` gives `p/q.py`: the package is taken, and nothing names `p.py`;
/// - `s` gives `s.py`, and `s.t` gives nothing, a module being no package, with `s.py` on the way: nothing names `s/t.py`;
/// - `w` and `docs` each give a package with no file, `w.x` gives `w/x.py` with nothing on the way, and `nope` and `do` each give nothing, their first part held nowhere, `do` only opening the name of the folder `docs`;
/// - `a.sub` gives a package with no file and `a.sub.m` gives `a/sub/m.py`, each with `a/__init__.py` alone on the way.
#[test]
fn a_package_is_taken_before_a_module_and_a_module_before_a_folder_with_no_init() {
    let given = codebase(
        &[
            "p/__init__.py",
            "p.py",
            "p/q.py",
            "s.py",
            "s/t.py",
            "w/x.py",
            "docs/readme.md",
            "a/__init__.py",
            "a/sub/m.py",
        ],
        &["."],
    );

    let taken = ["p", "p.q", "s", "s.t"].map(|name| looked(name, &given));
    let folders = ["w", "docs", "w.x", "nope", "do"].map(|name| looked(name, &given));
    let inside = ["a.sub", "a.sub.m"].map(|name| looked(name, &given));

    assert_eq!(
        taken,
        [
            (Vec::new(), file("p/__init__.py"), true),
            (owned(&["p/__init__.py"]), file("p/q.py"), true),
            (Vec::new(), file("s.py"), true),
            (owned(&["s.py"]), Given::Nothing, true),
        ]
    );
    assert_eq!(
        folders,
        [
            (Vec::new(), Given::Package, true),
            (Vec::new(), Given::Package, true),
            (Vec::new(), file("w/x.py"), true),
            (Vec::new(), Given::Nothing, false),
            (Vec::new(), Given::Nothing, false),
        ]
    );
    assert_eq!(
        inside,
        [
            (owned(&["a/__init__.py"]), Given::Package, true),
            (owned(&["a/__init__.py"]), file("a/sub/m.py"), true),
        ]
    );
}

/// The first root, in the order given, that holds a package with an `__init__.py` or a module decides a name's first part, before any folder with no `__init__.py` of any root, and such folders of several roots are one package with no file.
///
/// Scenario: the roots are `r1` and then `r2`. `r1` holds the module `a.py`, the folders `n`, `k` and `h` with no `__init__.py`, each holding `x.py`, and the package `g`; `r2` holds the package `a` with `a/z.py`, the package `n` with `n/y.py`, the folder `k` holding `y.py`, `g/z.py` in a folder with no `__init__.py`, and the module `h.py`. Eleven names are looked up, and then `a` with the roots in the other order.
///
/// Expected behavior:
/// - `a` gives `r1/a.py`, the first root's, and `a.z` nothing; with `r2` first, `a` gives `r2/a/__init__.py`;
/// - `n` gives `r2/n/__init__.py`, a package with an `__init__.py` being taken before the first root's folder, `n.y` gives `r2/n/y.py`, and `n.x` nothing;
/// - `k` gives a package with no file, and `k.x` and `k.y` give `r1/k/x.py` and `r2/k/y.py`;
/// - `g.z` gives nothing, the package of `r1` being the whole of `g`;
/// - `h` gives `r2/h.py`, a module being taken before the first root's folder, and `h.x` nothing.
#[test]
fn the_first_root_that_holds_a_package_or_a_module_decides_and_folders_with_no_init_are_one_package()
 {
    let files = [
        "r1/a.py",
        "r1/n/x.py",
        "r1/k/x.py",
        "r1/g/__init__.py",
        "r1/h/x.py",
        "r2/a/__init__.py",
        "r2/a/z.py",
        "r2/n/__init__.py",
        "r2/n/y.py",
        "r2/k/y.py",
        "r2/g/z.py",
        "r2/h.py",
    ];
    let both = codebase(&files, &["r1", "r2"]);
    let gives = |name: &str| looked(name, &both).1;

    let first = [
        gives("a"),
        gives("a.z"),
        looked("a", &codebase(&files, &["r2", "r1"])).1,
    ];
    let with_init = [gives("n"), gives("n.y"), gives("n.x")];
    let portions = [gives("k"), gives("k.x"), gives("k.y")];
    let rest = [gives("g.z"), gives("h"), gives("h.x")];

    assert_eq!(
        first,
        [file("r1/a.py"), Given::Nothing, file("r2/a/__init__.py")]
    );
    assert_eq!(
        with_init,
        [file("r2/n/__init__.py"), file("r2/n/y.py"), Given::Nothing]
    );
    assert_eq!(
        portions,
        [Given::Package, file("r1/k/x.py"), file("r2/k/y.py")]
    );
    assert_eq!(rest, [Given::Nothing, file("r2/h.py"), Given::Nothing]);
}

/// Where roots nest, a file is given by its module name and also by the longer name that passes through the inner root's folder, a package with no file of the outer root.
///
/// Scenario: the roots are the top and then `src`, which holds the package `pkg` and its module `x`; `pkg.x`, `src.pkg.x` and `src` are looked up.
///
/// Expected behavior:
/// - `pkg.x` and `src.pkg.x` each give `src/pkg/x.py`, with `src/pkg/__init__.py` on the way;
/// - `src` gives a package with no file.
#[test]
fn where_roots_nest_a_file_is_given_by_the_name_through_the_inner_root_s_folder_too() {
    let given = codebase(&["src/pkg/__init__.py", "src/pkg/x.py"], &[".", "src"]);

    let names = ["pkg.x", "src.pkg.x", "src"].map(|name| looked(name, &given));

    let init = owned(&["src/pkg/__init__.py"]);
    assert_eq!(
        names,
        [
            (init.clone(), file("src/pkg/x.py"), true),
            (init, file("src/pkg/x.py"), true),
            (Vec::new(), Given::Package, true),
        ]
    );
}
