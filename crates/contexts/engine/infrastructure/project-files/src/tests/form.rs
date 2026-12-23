// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which thing makes a file's form one that is not read, as the reader says it (1.31 of `docs/spec/graph.md`).

use ports::{Beside, Projects, Reading};

use crate::ProjectFiles;

/// Returns the reading of the file of `backend` whose tables are `tables`, of the project at `p`, with `paths` as the tree's and `beside` beside it.
fn read(backend: &str, tables: &str, paths: &[&str], beside: &[Beside]) -> Reading {
    let file = format!("[build-system]\nbuild-backend = \"{backend}\"\n{tables}");
    let paths: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();
    ProjectFiles.reading("p", file.as_bytes(), &paths, beside)
}

/// Returns the reading of a form that is not read for `why`.
fn not_read(why: &str) -> Reading {
    Reading::NotRead(why.to_owned())
}

/// A backend that is none of those read makes the form one that is not read, and the reader names it as the file writes it.
///
/// Scenario: two files of a project at `p` are read, one whose backend is `mesonpy` and one whose backend is `hatchling.build ` with a space after it.
///
/// Expected behavior:
/// - the first is of a form that is not read, the build backend `mesonpy` not being read;
/// - the second is of a form that is not read, the backend named with its space.
#[test]
fn a_backend_that_is_not_read_is_named_as_the_file_writes_it() {
    let (other, spaced) = (
        read("mesonpy", "", &[], &[]),
        read("hatchling.build ", "", &[], &[]),
    );

    assert_eq!(other, not_read("the build backend `mesonpy` is not read"));
    assert_eq!(
        spaced,
        not_read("the build backend `hatchling.build ` is not read")
    );
}

/// Each key of setuptools that makes the form one that is not read is named by its dotted path, with what it holds.
///
/// Scenario: six files of setuptools at `p` are read, with nothing beside them. The members are: a `package-dir` that gives the folder `lib` to the name `shop`; a `py-modules` that is an empty list; a `packages` that is an empty list; a `find` whose `where` is an empty list; a `packages` that is a table with no `find`; and a `package-dir` that gives the empty name the folder `src` beside a `find` with no `where`.
///
/// Expected behavior:
/// - the first names `tool.setuptools.package-dir` and the name `shop`;
/// - the second names `tool.setuptools.py-modules` as an empty list;
/// - the third names `tool.setuptools.packages` as an empty list;
/// - the fourth names `tool.setuptools.packages.find.where` as an empty list;
/// - the fifth names `tool.setuptools.packages` as a table that gives no `find`;
/// - the sixth names `tool.setuptools.package-dir` as giving the empty name a folder beside a `find` that gives no `where`.
#[test]
fn each_key_of_setuptools_that_makes_a_form_not_read_is_named() {
    let of = |tables: &str| read("setuptools.build_meta", tables, &[], &[]);

    let named = of("[tool.setuptools.package-dir]\nshop = \"lib\"\n");
    let modules = of("[tool.setuptools]\npy-modules = []\n");
    let packages = of("[tool.setuptools]\npackages = []\n");
    let wheres = of("[tool.setuptools.packages.find]\nwhere = []\n");
    let bare = of("[tool.setuptools.packages]\n");
    let both =
        of("[tool.setuptools.package-dir]\n\"\" = \"src\"\n[tool.setuptools.packages.find]\n");

    assert_eq!(
        named,
        not_read("`tool.setuptools.package-dir` gives a folder to the name `shop`")
    );
    assert_eq!(
        modules,
        not_read("`tool.setuptools.py-modules` is an empty list")
    );
    assert_eq!(
        packages,
        not_read("`tool.setuptools.packages` is an empty list")
    );
    assert_eq!(
        wheres,
        not_read("`tool.setuptools.packages.find.where` is an empty list")
    );
    assert_eq!(
        bare,
        not_read("`tool.setuptools.packages` is a table that gives no `find`")
    );
    assert_eq!(
        both,
        not_read(
            "`tool.setuptools.package-dir` gives the empty name a folder beside a `find` that gives no `where`"
        )
    );
}

/// Each key of hatchling that makes the form one that is not read is named by its dotted path.
///
/// Scenario: six files of hatchling at `p` are read. The members give, in turn: the wheel's own `dev-mode-dirs`; the build's `sources`; the build's `only-include`; the build's `dev-mode-exact`; the wheel's `sources`; and the wheel's `only-include`.
///
/// Expected behavior:
/// - each is of a form that is not read, the key that it gives named by its dotted path as given.
#[test]
fn each_key_of_hatchling_that_makes_a_form_not_read_is_named() {
    let of = |tables: &str| read("hatchling.build", tables, &[], &[]);

    let readings = [
        of("[tool.hatch.build.targets.wheel]\ndev-mode-dirs = [\"lib\"]\n"),
        of("[tool.hatch.build]\nsources = [\"src\"]\n"),
        of("[tool.hatch.build]\nonly-include = [\"lib\"]\n"),
        of("[tool.hatch.build]\ndev-mode-exact = true\n"),
        of("[tool.hatch.build.targets.wheel]\nsources = [\"src\"]\n"),
        of("[tool.hatch.build.targets.wheel]\nonly-include = [\"lib\"]\n"),
    ];

    assert_eq!(
        readings,
        [
            not_read("`tool.hatch.build.targets.wheel.dev-mode-dirs` is given"),
            not_read("`tool.hatch.build.sources` is given"),
            not_read("`tool.hatch.build.only-include` is given"),
            not_read("`tool.hatch.build.dev-mode-exact` is given"),
            not_read("`tool.hatch.build.targets.wheel.sources` is given"),
            not_read("`tool.hatch.build.targets.wheel.only-include` is given"),
        ]
    );
}

/// A module of flit-core that stands in neither place, or in both, makes the form one that is not read, and the reader says which.
///
/// Scenario: a file of flit-core at `p` whose module is `shop` is read twice: with no path of the tree; and with the paths `p/src/shop/__init__.py` and `p/shop.py`.
///
/// Expected behavior:
/// - the first names the module as standing neither under `src` nor in the project's folder;
/// - the second names it as standing under `src` and in the project's folder.
#[test]
fn a_module_of_flit_core_that_stands_in_neither_place_or_in_both_is_named() {
    let tables = "[tool.flit.module]\nname = \"shop\"\n";

    let neither = read("flit_core.buildapi", tables, &[], &[]);
    let both = read(
        "flit_core.buildapi",
        tables,
        &["p/src/shop/__init__.py", "p/shop.py"],
        &[],
    );

    assert_eq!(
        neither,
        not_read("the module `shop` stands neither under `src` nor in the project's folder")
    );
    assert_eq!(
        both,
        not_read("the module `shop` stands under `src` and in the project's folder")
    );
}

/// Where several things make a form one that is not read, the reader names the first of them in its order, whatever order the file and the tree give them in.
///
/// Scenario: four files at `p` are read. A file of setuptools with an empty `py-modules`, beside which stand the file `setup.cfg` and then the link `setup.py`; a file of setuptools with an empty `py-modules` whose `package-dir` gives folders to the names `zeta` and `alpha`; a file of hatchling whose build gives `only-include` and then `sources`, and whose wheel gives `sources`; and a file of hatchling whose build gives `sources` and whose wheel gives its own `dev-mode-dirs`.
///
/// Expected behavior:
/// - the first names `setup.py`, which stands beside the file;
/// - the second names `tool.setuptools.package-dir` and the name `alpha`;
/// - the third names `tool.hatch.build.sources`;
/// - the fourth names `tool.hatch.build.targets.wheel.dev-mode-dirs`.
#[test]
fn the_first_of_several_things_that_make_a_form_not_read_is_the_one_named() {
    let own = [
        Beside::File("setup.cfg".to_owned()),
        Beside::Link("setup.py".to_owned()),
    ];

    let beside = read(
        "setuptools.build_meta",
        "[tool.setuptools]\npy-modules = []\n",
        &[],
        &own,
    );
    let named = read(
        "setuptools.build_meta",
        "[tool.setuptools]\npy-modules = []\n[tool.setuptools.package-dir]\nzeta = \"z\"\nalpha = \"a\"\n",
        &[],
        &[],
    );
    let keys = read(
        "hatchling.build",
        "[tool.hatch.build]\nonly-include = [\"lib\"]\nsources = [\"src\"]\n[tool.hatch.build.targets.wheel]\nsources = [\"src\"]\n",
        &[],
        &[],
    );
    let wheel = read(
        "hatchling.build",
        "[tool.hatch.build]\nsources = [\"src\"]\n[tool.hatch.build.targets.wheel]\ndev-mode-dirs = [\"lib\"]\n",
        &[],
        &[],
    );

    assert_eq!(beside, not_read("`setup.py` stands beside the file"));
    assert_eq!(
        named,
        not_read("`tool.setuptools.package-dir` gives a folder to the name `alpha`")
    );
    assert_eq!(keys, not_read("`tool.hatch.build.sources` is given"));
    assert_eq!(
        wheel,
        not_read("`tool.hatch.build.targets.wheel.dev-mode-dirs` is given")
    );
}

/// A package of hatchling that leaves its project's folder and comes back into it by the folder's own name makes the file invalid, and the reader says that it leaves.
///
/// Scenario: the file of a project of hatchling at `apps/web` is read, its wheel's `packages` naming `../web/views`, a path that stands under the project's folder once it is read from there.
///
/// Expected behavior:
/// - the file is invalid, the package, named as it is written, leaving the project's folder.
#[test]
fn a_package_that_leaves_its_project_s_folder_and_comes_back_by_its_name_is_invalid() {
    let file = b"[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"../web/views\"]\n";

    let reading = ProjectFiles.reading("apps/web", file, &[], &[]);

    assert_eq!(
        reading,
        Reading::Invalid("the package `../web/views` leaves the project's folder".to_owned())
    );
}

/// A long name is cut inside the words of a form that is not read, which stand whole around it.
///
/// Scenario: three files at `p` are read. One names a backend of 130 characters, `a_backend_` thirteen times. One, of setuptools, gives a folder in `package-dir` to a name of 60 characters, `n` and then 59 times `7`. One, of flit-core, names a module of 90 characters, `m` and then 89 times `o`, with no path of the tree.
///
/// Expected behavior:
/// - the first is of a form that is not read, in the words below: the backend's first 48 characters, `…`, and then, whole, that it is not read;
/// - the second names the key and the name's first 48 characters with `…`, between the words' backticks;
/// - the third names the module's first 48 characters with `…`, and then, whole, that it stands neither under `src` nor in the project's folder;
/// - the third's words, the longest that the reader writes around a name, hold 117 characters, fewer than the 128 at which an output cuts a text.
#[test]
fn a_long_name_is_cut_inside_the_words_of_a_form_that_is_not_read() {
    let backend = "a_backend_".repeat(13);
    let name = format!("n{}", "7".repeat(59));
    let module = format!("m{}", "o".repeat(89));

    let unread = read(&backend, "", &[], &[]);
    let named = read(
        "setuptools.build_meta",
        &format!("[tool.setuptools.package-dir]\n{name} = \"lib\"\n"),
        &[],
        &[],
    );
    let placed = read(
        "flit_core.buildapi",
        &format!("[tool.flit.module]\nname = \"{module}\"\n"),
        &[],
        &[],
    );

    assert_eq!(
        unread,
        not_read(
            "the build backend `a_backend_a_backend_a_backend_a_backend_a_backen…` is not read"
        )
    );
    assert_eq!(
        named,
        not_read(&format!(
            "`tool.setuptools.package-dir` gives a folder to the name `n{}…`",
            "7".repeat(47)
        ))
    );
    let longest = format!(
        "the module `m{}…` stands neither under `src` nor in the project's folder",
        "o".repeat(47)
    );
    assert_eq!(placed, not_read(&longest));
    assert_eq!(longest.chars().count(), 117);
}

/// A backtick in a name is written as `\x60`, so that it ends no backticks of the words, and a name is never cut inside one.
///
/// Scenario: three files at `p` are read, each naming a backend that holds backticks: `` my`backend ``; 44 times `q`, a backtick and then `tail`, whose backtick as written ends at the 48th character; and 46 times `q`, a backtick and then `tail`, whose backtick as written would pass the 48th.
///
/// Expected behavior:
/// - the first's words name the backend as `my\x60backend`, between their own two backticks, and hold no third backtick;
/// - the second's name its 44 letters, `\x60` and then `…`;
/// - the third's name its 46 letters and then `…`, with no part of a `\x60`.
#[test]
fn a_backtick_in_a_name_is_written_so_that_it_ends_no_backticks_of_the_words() {
    let fits = format!("{}`tail", "q".repeat(44));
    let passes = format!("{}`tail", "q".repeat(46));

    let short = read("my`backend", "", &[], &[]);
    let (fits, passes) = (read(&fits, "", &[], &[]), read(&passes, "", &[], &[]));

    let words = "the build backend `my\\x60backend` is not read";
    assert_eq!(short, not_read(words));
    assert_eq!(words.matches('`').count(), 2);
    assert_eq!(
        fits,
        not_read(&format!(
            "the build backend `{}\\x60…` is not read",
            "q".repeat(44)
        ))
    );
    assert_eq!(
        passes,
        not_read(&format!(
            "the build backend `{}…` is not read",
            "q".repeat(46)
        ))
    );
}

/// A backslash in a name is written as two, so that the written name reads back to the name: a name that holds the four characters `\x60` is told from one that holds a backtick.
///
/// Scenario: two files at `p` are read, one naming the backend `` a`b `` and one naming the backend `a\x60b`, written out with its backslash. A third names 47 times `q` and then a backslash, whose two characters as written would pass the 48th.
///
/// Expected behavior:
/// - the first's words name the backend as `a\x60b`;
/// - the second's name it as `a\\x60b`, its backslash as two;
/// - the third's name its 47 letters and then `…`, with no part of a doubled backslash.
#[test]
fn a_backslash_in_a_name_is_written_as_two_so_that_the_name_reads_back() {
    let long = format!("{}\\\\", "q".repeat(47));

    let (ticked, slashed) = (read("a`b", "", &[], &[]), read("a\\\\x60b", "", &[], &[]));
    let cut = read(&long, "", &[], &[]);

    assert_eq!(ticked, not_read("the build backend `a\\x60b` is not read"));
    assert_eq!(
        slashed,
        not_read("the build backend `a\\\\x60b` is not read")
    );
    assert_eq!(
        cut,
        not_read(&format!(
            "the build backend `{}…` is not read",
            "q".repeat(47)
        ))
    );
}

/// A long name of a module of flit-core is cut inside the words, where the module stands in both places and where it stands in neither.
///
/// Scenario: a file of flit-core at `p` whose module's name is 60 times `m` is read twice: with the paths of that module under `p/src` and as a file in `p`; and with no path of the tree.
///
/// Expected behavior:
/// - each names the module by its first 48 letters and `…`, the first as standing under `src` and in the project's folder, the second as standing in neither.
#[test]
fn a_long_name_of_a_module_of_flit_core_is_cut_inside_the_words() {
    let name = "m".repeat(60);
    let tables = format!("[tool.flit.module]\nname = \"{name}\"\n");
    let paths = [format!("p/src/{name}/__init__.py"), format!("p/{name}.py")];
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();

    let both = read("flit_core.buildapi", &tables, &paths, &[]);
    let neither = read("flit_core.buildapi", &tables, &[], &[]);

    let cut = format!("{}…", "m".repeat(48));
    assert_eq!(
        both,
        not_read(&format!(
            "the module `{cut}` stands under `src` and in the project's folder"
        ))
    );
    assert_eq!(
        neither,
        not_read(&format!(
            "the module `{cut}` stands neither under `src` nor in the project's folder"
        ))
    );
}

/// The words of an invalid file quote a name as the words of a form that is not read do: cut at 48 characters, and a backtick written so that it ends no backticks of the words.
///
/// Scenario: three files of `uv_build` at `p` are read: one whose `module-root` is `/` and 60 times `r`, named from the system's root; one whose `module-root` is `` ../../a`b ``, above the tree's top; and a file of hatchling whose one package is `` ../we`b ``, which leaves the project's folder.
///
/// Expected behavior:
/// - the first is invalid, its words naming the folder by `/`, 47 times `r` and `…`;
/// - the second is invalid, its words naming the folder as `../../a\x60b`;
/// - the third is invalid, its words naming the package as `../we\x60b`.
#[test]
fn the_words_of_an_invalid_file_quote_a_name_cut_and_with_no_raw_backtick() {
    let root = |folder: &str| format!("[tool.uv.build-backend]\nmodule-root = \"{folder}\"\n");
    let long = format!("/{}", "r".repeat(60));

    let rooted = read("uv_build", &root(&long), &[], &[]);
    let above = read("uv_build", &root("../../a`b"), &[], &[]);
    let package = read(
        "hatchling.build",
        "[tool.hatch.build.targets.wheel]\npackages = [\"../we`b\"]\n",
        &[],
        &[],
    );

    let invalid = |why: String| Reading::Invalid(why);
    assert_eq!(
        rooted,
        invalid(format!(
            "the folder `/{}…` is named from the system's root",
            "r".repeat(47)
        ))
    );
    assert_eq!(
        above,
        invalid("the folder `../../a\\x60b` is above the tree's top".to_owned())
    );
    assert_eq!(
        package,
        invalid("the package `../we\\x60b` leaves the project's folder".to_owned())
    );
}
