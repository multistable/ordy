// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states where this version does not read its form (1.31): the project is passed over, and its root inferred (1.19).

use super::super::super::{Beside, Reading, StatedRoot, TOP, Value, Why, stated};
use super::{
    DEV_DIRS, FLAT, Held, Keyed, LIB, MODULE, MODULES, PACKAGE_DIR, PACKAGES, SRC, WHERE,
    each_held, file, found, hatch, held, lib_dir, list, st, states, table, text,
};

/// Returns what a file of a form that is not read gives: the reading, `inferred` as the roots, the project passed over for its form, and no root dropped.
fn not_read(inferred: &[&str]) -> Held {
    (
        Reading::NotRead,
        Ok(found(inferred)),
        Some(Why::NotRead),
        Vec::new(),
    )
}

/// A project of setuptools whose file is of a form that this version does not read is not read, and its roots are inferred, whatever its other keys give.
///
/// Scenario: projects of `setuptools.build_meta` at the tree's top, each with its package in its folder unless said: with a `setup.py` beside the file, and with a `setup.cfg`; whose `package-dir` gives `demo_pkg` the folder `code/inner`; whose `where` is empty, its package under `src`; whose `packages` is an empty list, and an empty table; whose `py-modules` is empty; whose `package-dir` gives the empty name `lib` beside a `find` with no `where`, its package under `lib`; whose `packages` lists the package, beside a `setup.py`; whose `packages` lists the package beside an empty `py-modules`; and whose `package-dir` gives the empty name `lib`, its package there, beside an empty `packages`.
///
/// Expected behavior:
/// - each of the eleven is read as not read;
/// - the roots of the fourth are the top and then `src`, inferred, and those of the others the top alone, inferred.
#[test]
fn a_form_of_setuptools_that_this_version_does_not_read_leaves_the_root_inferred() {
    let find = || table(vec![("find", table(Vec::new()))]);
    let cases: [(Value, &[&str]); 11] = [
        (st(Vec::new()), &["demo_pkg/__init__.py", "setup.py"]),
        (st(Vec::new()), &["demo_pkg/__init__.py", "setup.cfg"]),
        (
            st(vec![(
                PACKAGE_DIR,
                table(vec![("demo_pkg", text("code/inner"))]),
            )]),
            &["code/inner/__init__.py"],
        ),
        (st(vec![(WHERE, list(&[]))]), SRC),
        (st(vec![(PACKAGES, list(&[]))]), FLAT),
        (st(vec![(PACKAGES, table(Vec::new()))]), FLAT),
        (st(vec![(MODULES, list(&[]))]), FLAT),
        (st(vec![(PACKAGE_DIR, lib_dir()), (PACKAGES, find())]), LIB),
        (
            st(vec![(PACKAGES, list(&["demo_pkg"]))]),
            &["demo_pkg/__init__.py", "setup.py"],
        ),
        (
            st(vec![(PACKAGES, list(&["demo_pkg"])), (MODULES, list(&[]))]),
            FLAT,
        ),
        (
            st(vec![(PACKAGE_DIR, lib_dir()), (PACKAGES, list(&[]))]),
            LIB,
        ),
    ];

    let got = each_held(&cases);

    let mut inferred = vec![not_read(&[TOP]); 11];
    inferred[3] = not_read(&[TOP, "src"]);
    assert_eq!(got, inferred);
}

/// A file of setuptools that names its folder itself is read beside either of setuptools' own two files, and one that only implies it is not, as these say nothing of a `package_dir` that either file may give (1.31, 5.14).
///
/// Scenario: projects of `setuptools.build_meta` at the tree's top, each beside a `setup.py` and then beside a `setup.cfg`: whose `where` is `lib`, its package there; whose `package-dir` gives the empty name `lib` beside a `packages` that lists the package, its package there; and, its package in its folder, whose `packages` lists it; whose `py-modules` lists it; and whose `find` gives no `where`.
///
/// Expected behavior:
/// - the first two state `lib`, which holds the package, beside each file;
/// - the other three are not read beside each file, and are rooted at the top, inferred.
#[test]
fn a_file_of_setuptools_that_names_its_folder_is_read_beside_its_own_files() {
    let listed = || list(&["demo_pkg"]);
    let find = || table(vec![("find", table(Vec::new()))]);
    let shapes: [(Value, &[&str]); 5] = [
        (st(vec![(WHERE, list(&["lib"]))]), LIB),
        (
            st(vec![(PACKAGE_DIR, lib_dir()), (PACKAGES, listed())]),
            LIB,
        ),
        (st(vec![(PACKAGES, listed())]), FLAT),
        (st(vec![(MODULES, listed())]), FLAT),
        (st(vec![(PACKAGES, find())]), FLAT),
    ];
    let beside = |own: &'static str| {
        shapes.clone().map(|(file, files)| {
            let files: Vec<&str> = files.iter().copied().chain([own]).collect();
            held(&file, &files)
        })
    };

    let (by_py, by_cfg) = (beside("setup.py"), beside("setup.cfg"));

    let lib = states(&["lib"]);
    let expected = [
        lib.clone(),
        lib,
        not_read(&[TOP]),
        not_read(&[TOP]),
        not_read(&[TOP]),
    ];
    assert_eq!(by_py, expected);
    assert_eq!(by_cfg, expected);
}

/// hatchling's keys that place files in a way that this version does not read.
const HATCH_FORMS: [&[&str]; 6] = [
    &["tool", "hatch", "build", "sources"],
    &["tool", "hatch", "build", "only-include"],
    &["tool", "hatch", "build", "dev-mode-exact"],
    &["tool", "hatch", "build", "targets", "wheel", "sources"],
    &["tool", "hatch", "build", "targets", "wheel", "only-include"],
    &[
        "tool",
        "hatch",
        "build",
        "targets",
        "wheel",
        "dev-mode-dirs",
    ],
];

/// A project of another backend whose file is of a form that this version does not read is not read, and its roots are inferred.
///
/// Scenario: projects at the tree's top, each with its package under `lib` unless said: of the backend `mesonpy`, its package in its folder; of hatchling, giving each of the build's `sources`, `only-include` and `dev-mode-exact` and the wheel's `sources`, `only-include` and `dev-mode-dirs`; giving the wheel's `dev-mode-dirs` of `src` beside the build's of `lib`, which a build in place passes over for the wheel's; and of flit-core, whose module `nowhere` stands in no folder, its package in its folder, and whose module `demo_pkg` stands both under `src` and in its folder.
///
/// Expected behavior:
/// - each of the ten is read as not read;
/// - each is rooted at the top alone, inferred, as no file of it stands under `src`, but the eighth and the last, rooted at the top and then `src`, inferred.
#[test]
fn a_form_of_another_backend_that_this_version_does_not_read_leaves_the_root_inferred() {
    let flit = |name: &str| file(Some("flit_core.buildapi"), vec![(MODULE, text(name))]);
    let mut cases: Vec<(Value, &[&str])> = vec![(file(Some("mesonpy"), Vec::new()), FLAT)];
    cases.extend(
        HATCH_FORMS
            .iter()
            .map(|keys| (hatch(vec![(*keys, list(&["lib"]))]), LIB)),
    );
    let wheel_dirs: Keyed<'_> = (HATCH_FORMS[5], list(&["src"]));
    let lib_and_src: &[&str] = &["lib/demo_pkg/__init__.py", "src/x.py"];
    cases.extend([
        (
            hatch(vec![(DEV_DIRS, list(&["lib"])), wheel_dirs]),
            lib_and_src,
        ),
        (flit("nowhere"), FLAT),
        (
            flit("demo_pkg"),
            &["demo_pkg/__init__.py", "src/demo_pkg/__init__.py"],
        ),
    ]);

    let got = each_held(&cases);

    let mut inferred = vec![not_read(&[TOP]); 10];
    inferred[7] = not_read(&[TOP, "src"]);
    inferred[9] = not_read(&[TOP, "src"]);
    assert_eq!(got, inferred);
}

/// A file beside which setuptools' own files stand is read for what stands in the project's folder, a file or a link, not for the tree's files.
///
/// Scenario: a project of `setuptools.build_meta` at `p` that states no key, its package in its folder, is read with, beside its file: a file `setup.py`; a file `setup.cfg`; a link `setup.py`; a link `setup.cfg`; a file `setup.pyc` and a link `other.py`; and nothing, the tree holding `setup.py` and `setup.cfg` at its top and `p/lib/setup.py` in a folder of the project.
///
/// Expected behavior:
/// - the first four are read as not read, a link counting as a file does;
/// - the fifth and the sixth state nothing: a file or a link of another name is none of the two, and nor is a file of either name that stands elsewhere in the tree.
#[test]
fn setuptools_own_files_are_looked_for_in_the_project_s_folder() {
    let file = st(Vec::new());
    let named = |name: &str| name.to_owned();
    let reading = |elsewhere: &[&str], beside: &[Beside]| {
        let mut paths: Vec<String> = elsewhere.iter().map(|path| (*path).to_owned()).collect();
        paths.extend([
            "p/demo_pkg/__init__.py".to_owned(),
            "p/pyproject.toml".to_owned(),
        ]);
        stated("p", Some(&file), &paths, beside)
    };

    let readings = [
        reading(&["p/setup.py"], &[Beside::File(named("setup.py"))]),
        reading(&["p/setup.cfg"], &[Beside::File(named("setup.cfg"))]),
        reading(&[], &[Beside::Link(named("setup.py"))]),
        reading(&[], &[Beside::Link(named("setup.cfg"))]),
        reading(
            &["p/setup.pyc"],
            &[
                Beside::File(named("setup.pyc")),
                Beside::Link(named("other.py")),
            ],
        ),
        reading(&["setup.py", "setup.cfg", "p/lib/setup.py"], &[]),
    ];

    assert_eq!(readings[0..4], vec![Reading::NotRead; 4]);
    assert_eq!(readings[4..6], vec![Reading::Nothing; 2]);
}

/// A link is no file where flit-core's module is looked for: a module stands where a file of the tree stands, and never where a link of its name does.
///
/// Scenario: a project of `flit_core.buildapi` at the tree's top whose `module.name` is `setup` is read three times: with the file `setup.py` among the tree's files and beside the project's file; with a link `setup.py` beside the project's file and no such file; and with the file `src/setup.py`, beside a link `setup.py`.
///
/// Expected behavior:
/// - with the file, the module stands in the project's folder, and the top is stated;
/// - with the link alone, the module stands nowhere, and the file is of a form that is not read;
/// - with the file under `src` and the link beside, `src` is stated: the link does not make the module stand in both.
#[test]
fn a_link_named_as_flit_core_s_module_is_no_file_of_it() {
    let file = file(Some("flit_core.buildapi"), vec![(MODULE, text("setup"))]);
    let link = [Beside::Link("setup.py".to_owned())];
    let paths = |files: &[&str]| -> Vec<String> {
        files
            .iter()
            .chain(&["pyproject.toml"])
            .map(|path| (*path).to_owned())
            .collect()
    };

    let as_file = stated(
        TOP,
        Some(&file),
        &paths(&["setup.py"]),
        &[Beside::File("setup.py".to_owned())],
    );
    let as_link = stated(TOP, Some(&file), &paths(&[]), &link);
    let under_src = stated(TOP, Some(&file), &paths(&["src/setup.py"]), &link);

    assert_eq!(as_file, Reading::Roots(vec![StatedRoot::itself(TOP)]));
    assert_eq!(as_link, Reading::NotRead);
    assert_eq!(under_src, Reading::Roots(vec![StatedRoot::itself("src")]));
}

/// One of setuptools' own two files is found wherever it stands among what is beside a project's file (1.31).
///
/// Scenario: a project of `setuptools.build_meta` at the tree's top that states no key is read four times, with beside its file: a file `setup.cfg` and then a file `LICENSE`; a file `LICENSE`, a link `setup.py` and a file `conftest.py`; a link `docs`, a file `LICENSE` and a file `setup.cfg`; and a file `setup.cfg.orig`, a link `presetup.py` and a file `LICENSE`.
///
/// Expected behavior:
/// - the first three are read as not read: the file stands first, in the middle and last among the entries;
/// - the fourth states nothing, a name that only holds one of the two being neither.
#[test]
fn setuptools_own_file_is_found_wherever_it_stands_among_what_is_beside() {
    let file = st(Vec::new());
    let a_file = |name: &str| Beside::File(name.to_owned());
    let a_link = |name: &str| Beside::Link(name.to_owned());
    let around = [
        vec![a_file("setup.cfg"), a_file("LICENSE")],
        vec![a_file("LICENSE"), a_link("setup.py"), a_file("conftest.py")],
        vec![a_link("docs"), a_file("LICENSE"), a_file("setup.cfg")],
        vec![
            a_file("setup.cfg.orig"),
            a_link("presetup.py"),
            a_file("LICENSE"),
        ],
    ];

    let readings = around.map(|beside| stated(TOP, Some(&file), &[], &beside));

    assert_eq!(readings[0..3], vec![Reading::NotRead; 3]);
    assert_eq!(readings[3], Reading::Nothing);
}
