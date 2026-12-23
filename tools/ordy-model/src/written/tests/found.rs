// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of which entries of a tree are the codebase's files, and of how its roots are found, each against a statement of section 1 of `docs/spec/graph.md`; and, in `environments.rs`, the environments left out (1.80).

use crate::written::{
    Dropped, Entry, Left, NotThrough, Passed, Project, Root, Source, Stands, States, TOP, Unfound,
    Why, held,
};

use super::{Lists, itself, lists, owned, project, stated};

mod environments;

/// Returns the root `folder`, given.
fn given(folder: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Given,
    }
}

/// Returns the roots `folders`, each inferred.
fn inferred(folders: &[&str]) -> Vec<Root> {
    folders
        .iter()
        .map(|&folder| Root {
            folder: folder.to_owned(),
            source: Source::Inferred,
        })
        .collect()
}

/// The codebase's files are the files that stand in the tree and end in `.py`, one at the path of a link to a file among them, and a link that leads to nothing, a nested tree and such a file whose path is no text are left out, each with why, whatever order the entries were given in.
///
/// Scenario: a tree gives thirteen entries: the files `a.py`, `pkg/__init__.py`, `b.pyi`, `notes.txt` and `data.npy`, whose name ends in `py` with no dot before it; `.py` and `pkg/.py`, each named `.py` alone; a link at `link.py`, whose target is `a.py`, and one at `gone.py`, whose target, `absent.py`, names nothing of the tree; a nested tree at `vendor`; two files whose names are no UTF-8, one that ends in `.py` and one that ends in `.txt`; and a file named `.py` alone in a folder whose name is no UTF-8. They are read as given, and again in the reverse order.
///
/// Expected behavior:
/// - the codebase's files are `a.py`, `link.py`, which stands at the path of the link that leads to `a.py`, and `pkg/__init__.py`, in the order of their paths;
/// - left out are the file whose path is no text and ends in `.py`, the link `gone.py`, as one that leads to nothing, and the nested tree, in the order of their paths, each with which it is;
/// - the stub, the text file, `data.npy`, the three files named `.py` alone, the one whose path is no text among them, and the file of no text that ends in `.txt` are neither;
/// - the entries given in the reverse order are read alike.
#[test]
fn the_codebase_s_files_are_the_tree_s_files_that_end_in_py_and_a_link_and_a_nested_tree_are_left_out()
 {
    let no_text = |ending: &[u8]| [&b"caf\xe9"[..], ending].concat();
    let mut entries = vec![
        Entry::at("a.py", Stands::File),
        Entry::at("pkg/__init__.py", Stands::File),
        Entry::at("b.pyi", Stands::File),
        Entry::at("notes.txt", Stands::File),
        Entry::at("data.npy", Stands::File),
        Entry::at(".py", Stands::File),
        Entry::at("pkg/.py", Stands::File),
        Entry::at("link.py", Stands::Link(b"a.py".to_vec())),
        Entry::at("gone.py", Stands::Link(b"absent.py".to_vec())),
        Entry::at("vendor", Stands::Nested),
        Entry {
            path: no_text(b".py"),
            stands: Stands::File,
        },
        Entry {
            path: no_text(b".txt"),
            stands: Stands::File,
        },
        Entry {
            path: no_text(b"/.py"),
            stands: Stands::File,
        },
    ];

    let read = held(&entries).expect("the entries are a tree's");
    entries.reverse();
    let otherwise = held(&entries).expect("the entries are a tree's");

    assert_eq!(read.files, owned(&["a.py", "link.py", "pkg/__init__.py"]));
    assert_eq!(
        read.left_out,
        [
            (no_text(b".py"), Left::NotText),
            (b"gone.py".to_vec(), Left::Link(NotThrough::Nothing)),
            (b"vendor".to_vec(), Left::Nested),
        ]
    );
    assert_eq!(read, otherwise);
}

/// Returns the lists where no project is passed over and no root dropped: `roots`, and nothing beside them.
fn alone(roots: Vec<Root>) -> Lists {
    Lists {
        roots,
        dropped: Vec::new(),
        passed: Vec::new(),
    }
}

/// Roots that are given are the codebase's roots, in the order given and each once, and nothing is stated or inferred beside them, were it one root alone, an invalid project among what is not passed over.
///
/// Scenario: the codebase holds `lib/a.py`, `src/shop/__init__.py` and `tools/gen.py`, under a project at the top that states the root `src`, and a project at `lib` whose file is invalid. Its roots are asked with `lib`, the top, `tools` and `lib` again given; and again with `lib` alone given.
///
/// Expected behavior:
/// - with four given, the roots are `lib`, the top and then `tools`, each given: the second `lib` is no second root, `src` is no root, and the invalid project is not passed over, its file being read for nothing;
/// - with `lib` alone given, it is the one root: no root is stated or inferred beside one that is given.
#[test]
fn roots_that_are_given_are_the_roots_in_the_order_given_and_nothing_beside_them() {
    let files = owned(&["lib/a.py", "src/shop/__init__.py", "tools/gen.py"]);
    let projects = [
        project(TOP, States::Roots(itself(&["src"]))),
        project("lib", States::Invalid),
    ];

    let four = lists(&files, &owned(&["lib", TOP, "tools", "lib"]), &projects);
    let one = lists(&files, &owned(&["lib"]), &projects);

    let kept = vec![given("lib"), given(TOP), given("tools")];
    assert_eq!(four, Ok(alone(kept)));
    assert_eq!(one, Ok(alone(vec![given("lib")])));
}

/// Where no root is given, each project gives its own roots, the top first and then the projects in the order of their paths: those that it states, with the file that states them, or those inferred from its own files.
///
/// Scenario: the codebase holds `-old/a.py`, `packages/alpha/src/alpha/__init__.py`, `packages/beta/beta/__init__.py` and `tools/gen.py`. A project at the top states nothing, and nor does the project `-old`, whose path comes before the top's as text; the project `packages/alpha` states the root `packages/alpha/src`; and the project `packages/beta` states the root `packages/beta`. The projects are given with the top last.
///
/// Expected behavior:
/// - the roots are the top, inferred; `-old`, inferred; `packages/alpha/src`, stated by `packages/alpha/pyproject.toml`; and `packages/beta`, stated by `packages/beta/pyproject.toml`: the top stands first whatever its path, and its own files are `tools/gen.py` alone, so no folder `src` is inferred for it.
#[test]
fn each_project_gives_the_roots_that_it_states_or_those_inferred_from_its_own_files() {
    let files = owned(&[
        "-old/a.py",
        "packages/alpha/src/alpha/__init__.py",
        "packages/beta/beta/__init__.py",
        "tools/gen.py",
    ]);
    let projects = [
        project("packages/beta", States::Roots(itself(&["packages/beta"]))),
        project(
            "packages/alpha",
            States::Roots(itself(&["packages/alpha/src"])),
        ),
        project("-old", States::Nothing),
        project(TOP, States::Nothing),
    ];

    let found = lists(&files, &[], &projects);

    let [top, old] = [TOP, "-old"].map(|folder| inferred(&[folder]).remove(0));
    assert_eq!(
        found,
        Ok(alone(vec![
            top,
            old,
            stated("packages/alpha/src", "packages/alpha/pyproject.toml"),
            stated("packages/beta", "packages/beta/pyproject.toml"),
        ]))
    );
}

/// A project at the top that states its roots gives those alone: nothing is inferred for the top beside them.
///
/// Scenario: the codebase holds `lib/shop/__init__.py` and `tools/gen.py`, under one project, at the top, whose file states the root `lib`.
///
/// Expected behavior:
/// - the one root is `lib`, stated by `pyproject.toml`: the top's own folder, which would be inferred for a top that states nothing, is no root.
#[test]
fn a_top_that_states_its_roots_gives_those_alone() {
    let files = owned(&["lib/shop/__init__.py", "tools/gen.py"]);
    let projects = [project(TOP, States::Roots(itself(&["lib"])))];

    let found = lists(&files, &[], &projects);

    assert_eq!(found, Ok(alone(vec![stated("lib", "pyproject.toml")])));
}

/// A project's inferred roots are its own folder, and then its folder `src` where a file of its own stands under it, a folder of the project's own name being no root.
///
/// Scenario: the members are nine codebases, each with the roots that 1.18 of the graph page infers: a project at the top with `src/shop/__init__.py` and a test beside it; one with the package `shop/__init__.py` at its top; one with `shop/main.py` in a folder with no `__init__.py`; one with both `src/a.py` and `shop/lib/b.py`; one with `srcc/a.py`, in a folder whose name only begins with `src`; a tree with no project and the file `a.py`; a tree with no project and no file; a project at `packages/alpha` that holds `src/alpha/x.py`, under a top with no file of its own; and a project `app` whose folder `src` is itself a project, which holds `lib/x.py`.
///
/// Expected behavior:
/// - the first infers the top and then `src`, and the fourth too: the project's own folder stands first, so that a test or a package beside `src` has a name;
/// - the second, the third and the fifth infer the project's own folder, the top, alone: neither a package of any name nor a folder with no `__init__.py` is a root, and `srcc` is no `src`;
/// - the tree with no project infers its top, with a file and with none;
/// - the eighth infers the top, then `packages/alpha` and then `packages/alpha/src`;
/// - the last infers the top, then `app` for `app`, no file of its own standing under its `src`, and then `app/src` for the project inside, which has no `src` of its own.
#[test]
fn a_project_s_inferred_roots_are_its_folder_and_then_its_src_where_a_file_of_its_own_stands_under_it()
 {
    let top = [project(TOP, States::Nothing)];
    let alpha = [project("packages/alpha", States::Nothing)];
    let nested = [
        project("app", States::Nothing),
        project("app/src", States::Nothing),
    ];
    let members: [(&[&str], &[Project], &[&str]); 9] = [
        (
            &["src/shop/__init__.py", "tests/test_shop.py"],
            &top,
            &[TOP, "src"],
        ),
        (&["shop/__init__.py", "tests/test_shop.py"], &top, &[TOP]),
        (&["shop/main.py"], &top, &[TOP]),
        (&["shop/lib/b.py", "src/a.py"], &top, &[TOP, "src"]),
        (&["srcc/a.py"], &top, &[TOP]),
        (&["a.py"], &[], &[TOP]),
        (&[], &[], &[TOP]),
        (
            &["packages/alpha/src/alpha/x.py"],
            &alpha,
            &[TOP, "packages/alpha", "packages/alpha/src"],
        ),
        (&["app/src/lib/x.py"], &nested, &[TOP, "app", "app/src"]),
    ];

    let found = members.map(|(files, projects, _)| lists(&owned(files), &[], projects));

    for ((files, _, expected), found) in members.iter().zip(found) {
        assert_eq!(found, Ok(alone(inferred(expected))), "{files:?}");
    }
}

/// A root that is given and holds no file of the codebase leaves the codebase with no roots, named as given, and nothing is inferred in its place.
///
/// Scenario: the codebase holds `src/shop/__init__.py`, and its roots are asked with `srcc` given after `src`. Then two more are asked: a codebase that holds `srcc/a.py` alone, with `src` given, whose name only begins the folder's; and a codebase of no file, with the top given.
///
/// Expected behavior:
/// - the first has no roots, by the given root `srcc`;
/// - the second has none, by the given root `src`, under which `srcc/a.py` does not stand;
/// - the last has none, by the given top, under which no file stands.
#[test]
fn a_root_that_is_given_and_names_nothing_leaves_no_roots() {
    let no_root = |root: &str| Err(Unfound::Given(root.to_owned()));

    let given = lists(
        &owned(&["src/shop/__init__.py"]),
        &owned(&["src", "srcc"]),
        &[],
    );
    let begins = lists(&owned(&["srcc/a.py"]), &owned(&["src"]), &[]);
    let empty = lists(&[], &owned(&[TOP]), &[]);

    assert_eq!(given, no_root("srcc"));
    assert_eq!(begins, no_root("src"));
    assert_eq!(empty, no_root(TOP));
}

/// Returns the project at `folder`, passed over for `why`.
fn passed(folder: &str, why: Why) -> Passed {
    Passed {
        project: folder.to_owned(),
        why,
    }
}

/// Returns the root `root`, dropped from the file of the project at `folder`.
fn dropped(folder: &str, root: &str) -> Dropped {
    Dropped {
        project: folder.to_owned(),
        root: root.to_owned(),
        judged: root.to_owned(),
    }
}

/// A project whose file is invalid, or of a form not read, is passed over: its roots are inferred from its own files, and it is kept with why.
///
/// Scenario: the codebase holds `lib/x.py` and `src/shop/__init__.py`. Its roots are found three times with one project at the top: one whose file is invalid; one whose file is of a form not read; and, beside the top stating `src`, a project `lib` whose file is invalid.
///
/// Expected behavior:
/// - the first two each give the top and then `src`, inferred, and pass the top over, for an invalid file and for a form not read;
/// - the last gives `src`, stated by `pyproject.toml`, and then `lib`, inferred, and passes `lib` over for its invalid file.
#[test]
fn a_project_passed_over_is_rooted_where_its_roots_are_inferred_and_kept_with_why() {
    let files = owned(&["lib/x.py", "src/shop/__init__.py"]);
    let at_the_top = |states| [project(TOP, states)];
    let inferring = |why: Why| {
        Ok(Lists {
            roots: inferred(&[TOP, "src"]),
            dropped: Vec::new(),
            passed: vec![passed(TOP, why)],
        })
    };

    let invalid = lists(&files, &[], &at_the_top(States::Invalid));
    let not_read = lists(&files, &[], &at_the_top(States::NotRead));
    let beside = lists(
        &files,
        &[],
        &[
            project(TOP, States::Roots(itself(&["src"]))),
            project("lib", States::Invalid),
        ],
    );

    assert_eq!(invalid, inferring(Why::Invalid));
    assert_eq!(not_read, inferring(Why::NotRead));
    let mut roots = vec![stated("src", "pyproject.toml")];
    roots.extend(inferred(&["lib"]));
    assert_eq!(
        beside,
        Ok(Lists {
            roots,
            dropped: Vec::new(),
            passed: vec![passed("lib", Why::Invalid)],
        })
    );
}

/// Each root that a project states is judged alone: one under which a file stands is a root, and one under which none stands is dropped, kept in the order stated, and changes nothing else.
///
/// Scenario: the codebase holds `lib/x.py` and `src/shop/__init__.py`, under a project at the top. Its file states `lib` and `nowhere`, which holds no file; then `nowhere` and `lib`; then `plugins`, `lib` and `nowhere`, two of which hold no file.
///
/// Expected behavior:
/// - each gives the one root `lib`, stated by `pyproject.toml`, and passes no project over;
/// - the first two drop `nowhere`, and the third drops `plugins` and then `nowhere`, each kept with the top's project.
#[test]
fn each_stated_root_is_judged_alone_and_one_that_holds_no_file_is_dropped() {
    let files = owned(&["lib/x.py", "src/shop/__init__.py"]);
    let stating =
        |folders: &[&str]| lists(&files, &[], &[project(TOP, States::Roots(itself(folders)))]);

    let last = stating(&["lib", "nowhere"]);
    let first = stating(&["nowhere", "lib"]);
    let two = stating(&["plugins", "lib", "nowhere"]);

    let lib = |dropping: &[&str]| {
        Ok(Lists {
            roots: vec![stated("lib", "pyproject.toml")],
            dropped: dropping.iter().map(|root| dropped(TOP, root)).collect(),
            passed: Vec::new(),
        })
    };
    assert_eq!(last, lib(&["nowhere"]));
    assert_eq!(first, lib(&["nowhere"]));
    assert_eq!(two, lib(&["plugins", "nowhere"]));
}

/// A project none of whose stated roots holds a file drops each of them and is rooted where its roots are inferred, and it is not passed over.
///
/// Scenario: the codebase holds `src/shop/__init__.py`, under a project at the top whose file states `plugins` and then `nowhere`, neither of which holds a file.
///
/// Expected behavior:
/// - the roots are the top and then `src`, inferred;
/// - `plugins` and then `nowhere` are dropped, each kept with the top's project, and no project is passed over.
#[test]
fn a_project_none_of_whose_stated_roots_holds_a_file_drops_each_and_is_rooted_where_inferred() {
    let files = owned(&["src/shop/__init__.py"]);
    let projects = [project(TOP, States::Roots(itself(&["plugins", "nowhere"])))];

    let found = lists(&files, &[], &projects);

    assert_eq!(
        found,
        Ok(Lists {
            roots: inferred(&[TOP, "src"]),
            dropped: vec![dropped(TOP, "plugins"), dropped(TOP, "nowhere")],
            passed: Vec::new(),
        })
    );
}

/// The projects passed over in one codebase are each kept with why, in the order of their paths, the top first, and each is rooted where its own roots are inferred; beside them, a project whose one stated root holds no file drops it and is rooted where inferred, and is not passed over.
///
/// Scenario: the codebase holds `app.py`, `b/src/b/__init__.py`, `a/a.py` and `c/c.py`. The top's file states `nowhere`, which holds no file; the project `b` is invalid; the project `a` is of a form not read; and the project `c` is invalid. The projects are given `b` first.
///
/// Expected behavior:
/// - the roots are the top, `a`, `b`, `b/src` and `c`, each inferred;
/// - the top drops `nowhere`;
/// - the projects passed over are `a`, for a form not read, then `b` and `c`, each for its invalid file, in that order.
#[test]
fn the_projects_passed_over_in_one_codebase_are_each_kept_with_why_in_the_order_of_their_paths() {
    let files = owned(&["app.py", "b/src/b/__init__.py", "a/a.py", "c/c.py"]);
    let projects = [
        project("b", States::Invalid),
        project(TOP, States::Roots(itself(&["nowhere"]))),
        project("a", States::NotRead),
        project("c", States::Invalid),
    ];

    let found = lists(&files, &[], &projects);

    assert_eq!(
        found,
        Ok(Lists {
            roots: inferred(&[TOP, "a", "b", "b/src", "c"]),
            dropped: vec![dropped(TOP, "nowhere")],
            passed: vec![
                passed("a", Why::NotRead),
                passed("b", Why::Invalid),
                passed("c", Why::Invalid),
            ],
        })
    );
}

/// A folder that one project's file states and that holds no file is dropped, though another project's inferred root is that folder and stands among the roots: a project with no file of its own, whose file states its own folder, is dropped there and rooted there, as inferred.
///
/// Scenario: the codebase holds `a/x.py`. The top's file states `a` and `b`; the project `b` holds no file; and, in a second codebase of `a/x.py` alone, the project `p` holds no file and its file states its own folder, `p`.
///
/// Expected behavior:
/// - the first gives `a`, stated by `pyproject.toml`, and `b`, inferred for the project `b`, and drops `b` from the top's file: the folder stands in both lists;
/// - the second gives the top and `p`, each inferred, and drops `p` from `p`'s own file.
#[test]
fn a_dropped_folder_may_also_stand_among_the_roots_as_an_inferred_one() {
    let files = owned(&["a/x.py"]);
    let other = [
        project(TOP, States::Roots(itself(&["a", "b"]))),
        project("b", States::Nothing),
    ];
    let own = [project("p", States::Roots(itself(&["p"])))];

    let across = lists(&files, &[], &other);
    let itself = lists(&files, &[], &own);

    let mut both = vec![stated("a", "pyproject.toml")];
    both.extend(inferred(&["b"]));
    assert_eq!(
        across,
        Ok(Lists {
            roots: both,
            dropped: vec![dropped(TOP, "b")],
            passed: Vec::new(),
        })
    );
    assert_eq!(
        itself,
        Ok(Lists {
            roots: inferred(&[TOP, "p"]),
            dropped: vec![dropped("p", "p")],
            passed: Vec::new(),
        })
    );
}

/// A project passed over whose folder `src` is a project of its own is rooted at its own folder: the files under that `src` are the inner project's, and none of its own stands there.
///
/// Scenario: the codebase holds `tools/gen.py` and `src/shop/__init__.py`. The top's file is invalid, and its folder `src` is a project whose file states nothing.
///
/// Expected behavior:
/// - the roots are the top, inferred for the top passed over, and `src`, inferred for the project inside;
/// - the top is passed over for its invalid file.
#[test]
fn a_project_passed_over_with_a_project_in_its_src_is_rooted_at_its_own_folder() {
    let files = owned(&["tools/gen.py", "src/shop/__init__.py"]);
    let projects = [
        project(TOP, States::Invalid),
        project("src", States::Nothing),
    ];

    let found = lists(&files, &[], &projects);

    assert_eq!(
        found,
        Ok(Lists {
            roots: inferred(&[TOP, "src"]),
            dropped: Vec::new(),
            passed: vec![passed(TOP, Why::Invalid)],
        })
    );
}

/// A project passed over whose inferred root an earlier project already gave adds no root to the codebase's roots: the folder is one root there, at its first place and with its first source.
///
/// Scenario: the codebase holds `lib/a.py`. The top's file states the root `lib`, which holds it, and the project `lib`, whose folder that is, is invalid.
///
/// Expected behavior:
/// - the codebase's one root is `lib`, stated by `pyproject.toml`: the root inferred for the project `lib` is the same folder, found a second time, and is one root at its first place, with its first source;
/// - `lib` is passed over for its invalid file.
#[test]
fn a_project_passed_over_whose_root_an_earlier_project_gave_lists_no_inferred_root() {
    let files = owned(&["lib/a.py"]);
    let projects = [
        project(TOP, States::Roots(itself(&["lib"]))),
        project("lib", States::Invalid),
    ];

    let found = lists(&files, &[], &projects);

    assert_eq!(
        found,
        Ok(Lists {
            roots: vec![stated("lib", "pyproject.toml")],
            dropped: Vec::new(),
            passed: vec![passed("lib", Why::Invalid)],
        })
    );
}
