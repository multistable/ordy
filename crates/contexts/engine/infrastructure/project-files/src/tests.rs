// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a file is invalid, as the reader says it.

use std::collections::BTreeMap;

use ports::{Beside, Projects, Reading, StatedRoot, Value};

use crate::ProjectFiles;

mod form;
mod table;

/// Returns why the file of `text`, of the project at `p`, is invalid, or what it states otherwise.
fn why(text: &[u8]) -> Result<String, Reading> {
    match ProjectFiles.reading("p", text, &[], &[]) {
        Reading::Invalid(why) => Ok(why),
        reading @ (Reading::Roots(..) | Reading::Nothing | Reading::NotRead(_)) => Err(reading),
    }
}

/// An invalid file says why, in the reader's words: its bytes, its TOML, the key of another kind, or the folder that it names.
///
/// Scenario: the files of a project at `p` are read: bytes whose fourth byte is `0xff`; a table that is not closed; a backend that is a number; a `module-root` of `uv_build` that is a date and one that is a list; a `packages` of poetry-core whose `from` is a boolean; a `module-root` of `../../x`, above the tree's top, and of `/x`.
///
/// Expected behavior:
/// - the first is not UTF-8 from its byte at offset 3;
/// - the second is no TOML, in the words of the reader of TOML;
/// - the backend, the two `module-root`s and the `from` each hold a value of another kind than is read, named by its keys;
/// - `../../x` is above the tree's top, and `/x` is named from the system's root.
#[test]
fn an_invalid_file_says_why() {
    let uv = |root: &str| {
        format!(
            "[build-system]\nbuild-backend = \"uv_build\"\n[tool.uv.build-backend]\nmodule-root = {root}\n"
        )
    };

    let not_utf_8 = why(b"[a]\xff");
    let not_toml = why(b"[project\n");
    let backend = why(b"[build-system]\nbuild-backend = 3\n");
    let date = why(uv("2024-01-01").as_bytes());
    let listed = why(uv("[\"src\"]").as_bytes());
    let from = why(b"[build-system]\nbuild-backend = \"poetry.core.masonry.api\"\n[tool.poetry]\npackages = [{include = \"x\", from = true}]\n");
    let above = why(uv("\"../../x\"").as_bytes());
    let rooted = why(uv("\"/x\"").as_bytes());

    assert_eq!(
        not_utf_8,
        Ok("the file is not UTF-8 from its byte at offset 3".to_owned())
    );
    assert!(
        not_toml
            .as_ref()
            .is_ok_and(|why| why.starts_with("the file is no TOML: ")),
        "{not_toml:?}"
    );
    let kind = |keys: &str| {
        Ok(format!(
            "`{keys}` holds a value of another kind than is read"
        ))
    };
    assert_eq!(backend, kind("build-system.build-backend"));
    assert_eq!(date, kind("tool.uv.build-backend.module-root"));
    assert_eq!(listed, kind("tool.uv.build-backend.module-root"));
    assert_eq!(from, kind("tool.poetry.packages.from"));
    assert_eq!(
        above,
        Ok("the folder `../../x` is above the tree's top".to_owned())
    );
    assert_eq!(
        rooted,
        Ok("the folder `/x` is named from the system's root".to_owned())
    );
}

/// An invalid file for a table on the way, or for an empty text among hatchling's folders, says why in the reader's words.
///
/// Scenario: the files of a project at the tree's top are read, beside a module `x.py`: a `build-system` that is a text; a file of hatchling whose `tool.hatch` is a number; one whose wheel's `packages` names the empty text; and one whose wheel's `packages` names `..`, above the top.
///
/// Expected behavior:
/// - `build-system` and `tool.hatch` each hold a value of another kind than is read, named by its keys;
/// - the wheel's `packages` holds an empty text;
/// - the folder `..` is above the tree's top.
#[test]
fn an_invalid_file_for_a_table_on_the_way_or_for_hatchling_says_why() {
    let paths = vec!["x.py".to_owned()];
    let why = |text: &str| match ProjectFiles.reading(".", text.as_bytes(), &paths, &[]) {
        Reading::Invalid(why) => Ok(why),
        reading @ (Reading::Roots(..) | Reading::Nothing | Reading::NotRead(_)) => Err(reading),
    };
    let hatch = |tail: &str| format!("[build-system]\nbuild-backend = \"hatchling.build\"\n{tail}");

    let system = why("build-system = \"setuptools\"\n");
    let tool = why(&hatch("[tool]\nhatch = 1\n"));
    let empty = why(&hatch(
        "[tool.hatch.build.targets.wheel]\npackages = [\"\"]\n",
    ));
    let top = why(&hatch(
        "[tool.hatch.build.targets.wheel]\npackages = [\"..\"]\n",
    ));

    let kind = |keys: &str| {
        Ok(format!(
            "`{keys}` holds a value of another kind than is read"
        ))
    };
    assert_eq!(system, kind("build-system"));
    assert_eq!(tool, kind("tool.hatch"));
    assert_eq!(
        empty,
        Ok("`tool.hatch.build.targets.wheel.packages` holds an empty text".to_owned())
    );
    assert_eq!(
        top,
        Ok("the folder `..` is above the tree's top".to_owned())
    );
}

/// A package of hatchling states the folder above it, with the package as the path judged for it, whatever stands at its path: the reader asks nothing of the tree for it.
///
/// Scenario: a project at the tree's top of hatchling whose wheel's `packages` names `pkg` and `data/assets` is read four times: in a tree of no file; beside `pkg/.py`, a file named `.py` alone; beside `pkg/a.py` and `data/assets/x.json`; and beside `data/tool.py`.
///
/// Expected behavior:
/// - each of the four states the top, judged by `pkg`, and then `data`, judged by `data/assets`: a package that holds no file of the codebase, and one that is not there, state the folder above them as a package that holds a module does, and the reader judges none.
#[test]
fn a_package_of_hatchling_states_the_folder_above_it_whatever_it_holds() {
    let file = b"[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"pkg\", \"data/assets\"]\n";
    let trees: [&[&str]; 4] = [
        &[],
        &["pkg/.py"],
        &["pkg/a.py", "data/assets/x.json"],
        &["data/tool.py"],
    ];

    let readings = trees.map(|files| {
        let paths: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
        ProjectFiles.reading(".", file, &paths, &[])
    });

    let by = |root: &str, judged: &str| StatedRoot::judged_by(root, judged).unwrap();
    let stated = Reading::Roots(vec![by(".", "pkg"), by("data", "data/assets")]);
    assert_eq!(
        readings,
        [stated.clone(), stated.clone(), stated.clone(), stated]
    );
}

/// One of setuptools' own two files beside a project's file, as a file or as a link, makes a file of setuptools that names no folder itself of a form that is not read, and changes no other reading: a link is no file to them.
///
/// Scenario: four files at the tree's top are each read five times, with, beside the file: nothing; the file `setup.py`, which is then a path of the tree too; the link `setup.py`; the file `setup.cfg`, a path of the tree too; and the link `setup.cfg`. The files are one of setuptools whose `where` is `src`; one of setuptools whose `packages` lists `app`; one of hatchling whose `packages` names `tools`; and one of flit-core whose module is `setup`.
///
/// Expected behavior:
/// - the `where` states `src`, judged by itself, beside each of the five, as it names that folder itself;
/// - the `packages` states the top with nothing beside it, and is of a form that is not read beside each of the four, which names the file that stands there;
/// - hatchling's states the top, judged by `tools`, beside each of the five;
/// - flit-core's states the top beside the file `setup.py`, which is its module, and is of a form that is not read beside the four others, its module standing in neither place: the link `setup.py` is no file of the tree.
#[test]
fn setuptools_own_files_beside_a_project_s_file_change_its_reading_alone() {
    let setuptools = "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools.packages.find]\nwhere = [\"src\"]\n";
    let implied = "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools]\npackages = [\"app\"]\n";
    let hatchling = "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"tools\"]\n";
    let flit = "[build-system]\nbuild-backend = \"flit_core.buildapi\"\n[tool.flit.module]\nname = \"setup\"\n";
    let file = |name: &str| (vec![name.to_owned()], vec![Beside::File(name.to_owned())]);
    let link = |name: &str| (Vec::new(), vec![Beside::Link(name.to_owned())]);
    let around = [
        (Vec::new(), Vec::new()),
        file("setup.py"),
        link("setup.py"),
        file("setup.cfg"),
        link("setup.cfg"),
    ];
    let read = |text: &str| -> Vec<Reading> {
        around
            .iter()
            .map(|(paths, beside)| ProjectFiles.reading(".", text.as_bytes(), paths, beside))
            .collect()
    };

    let (by_setuptools, by_implied) = (read(setuptools), read(implied));
    let (by_hatchling, by_flit) = (read(hatchling), read(flit));

    let stating = |folder: &str| Reading::Roots(vec![StatedRoot::itself(folder)]);
    let through = |root: &str, judged: &str| {
        Reading::Roots(vec![StatedRoot::judged_by(root, judged).unwrap()])
    };
    let beside = |own: &str| Reading::NotRead(format!("`{own}` stands beside the file"));
    let nowhere = || {
        Reading::NotRead(
            "the module `setup` stands neither under `src` nor in the project's folder".to_owned(),
        )
    };
    assert_eq!(by_setuptools, vec![stating("src"); 5]);
    assert_eq!(
        by_implied,
        [
            stating("."),
            beside("setup.py"),
            beside("setup.py"),
            beside("setup.cfg"),
            beside("setup.cfg")
        ]
    );
    assert_eq!(by_hatchling, vec![through(".", "tools"); 5]);
    assert_eq!(
        by_flit,
        [nowhere(), stating("."), nowhere(), nowhere(), nowhere()]
    );
}

/// A package of hatchling whose path, once each part `..` is taken with the part before it, still begins with `..` leaves its project's folder and makes the file invalid, and the reader says so; a path that climbs inside the folder and comes back is read.
///
/// Scenario: the file of a project of hatchling at `apps/web` is read five times, its wheel's `packages` naming in turn `../shared`, `core/../../shared`, `./../web2`, `core/..` and `core/../views`.
///
/// Expected behavior:
/// - each of the first three is invalid, the package, named as it is written, leaving the project's folder;
/// - `core/..` states the project's folder, judged by itself, and `core/../views` states it judged by `apps/web/views`.
#[test]
fn a_package_of_hatchling_that_leaves_its_project_s_folder_makes_the_file_invalid() {
    let read = |package: &str| {
        let file = format!(
            "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"{package}\"]\n"
        );
        ProjectFiles.reading("apps/web", file.as_bytes(), &[], &[])
    };

    let above = ["../shared", "core/../../shared", "./../web2"].map(read);
    let (back, inside) = (read("core/.."), read("core/../views"));

    let invalid = |package: &str| {
        Reading::Invalid(format!(
            "the package `{package}` leaves the project's folder"
        ))
    };
    assert_eq!(
        above,
        ["../shared", "core/../../shared", "./../web2"].map(invalid)
    );
    assert_eq!(back, Reading::Roots(vec![StatedRoot::itself("apps/web")]));
    assert_eq!(
        inside,
        Reading::Roots(vec![
            StatedRoot::judged_by("apps/web", "apps/web/views").unwrap()
        ])
    );
}

/// A package of hatchling whose path has three parts or more states the folder of every part but its last.
///
/// Scenario: the file of a project of hatchling at `svc` is read, its wheel's `packages` naming `src/acme/billing` and `vendor/third/party/lib`.
///
/// Expected behavior:
/// - it states `svc/src/acme`, judged by `svc/src/acme/billing`, and then `svc/vendor/third/party`, judged by `svc/vendor/third/party/lib`.
#[test]
fn a_package_of_hatchling_of_several_parts_states_the_folder_of_all_but_its_last() {
    let file = b"[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"vendor/third/party/lib\", \"src/acme/billing\"]\n";

    let reading = ProjectFiles.reading("svc", file, &[], &[]);

    let by = |root: &str, judged: &str| StatedRoot::judged_by(root, judged).unwrap();
    assert_eq!(
        reading,
        Reading::Roots(vec![
            by("svc/src/acme", "svc/src/acme/billing"),
            by("svc/vendor/third/party", "svc/vendor/third/party/lib"),
        ])
    );
}

/// One of setuptools' own two files is found wherever it stands among what is beside a project's file, and a name that only holds one of theirs is none.
///
/// Scenario: a file of setuptools at the tree's top whose `packages` lists `app` is read four times, with beside it: the files `setup.py` and `tox.ini`; the files `README.md` and `setup.cfg` and the link `Makefile`; the file `noxfile.py`, the file `MANIFEST.in` and the link `setup.py`; and the file `setup.pyc`, the file `old_setup.py` and the link `setup.cfg.bak`.
///
/// Expected behavior:
/// - the first three are of a form that is not read, which names `setup.py`, `setup.cfg` and `setup.py`: the file stands first, in the middle and last among the entries;
/// - the fourth states the top, judged by itself.
#[test]
fn setuptools_own_file_is_found_wherever_it_stands_among_what_is_beside() {
    let file = b"[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools]\npackages = [\"app\"]\n";
    let a_file = |name: &str| Beside::File(name.to_owned());
    let a_link = |name: &str| Beside::Link(name.to_owned());
    let around = [
        vec![a_file("setup.py"), a_file("tox.ini")],
        vec![a_file("README.md"), a_file("setup.cfg"), a_link("Makefile")],
        vec![
            a_file("noxfile.py"),
            a_file("MANIFEST.in"),
            a_link("setup.py"),
        ],
        vec![
            a_file("setup.pyc"),
            a_file("old_setup.py"),
            a_link("setup.cfg.bak"),
        ],
    ];

    let readings = around.map(|beside| ProjectFiles.reading(".", file, &[], &beside));

    let beside = |own: &str| Reading::NotRead(format!("`{own}` stands beside the file"));
    assert_eq!(
        readings[0..3],
        [beside("setup.py"), beside("setup.cfg"), beside("setup.py")]
    );
    assert_eq!(readings[3], Reading::Roots(vec![StatedRoot::itself(".")]));
}

/// A tool's table is read with each value as it is written, and a file with no such table holds none.
///
/// Scenario: a `pyproject.toml` whose `[tool.importlinter]` holds a text, a boolean, a number and a list of one table, which holds a text and a list of texts, is asked for `importlinter` and for `other`; a file that is no TOML is asked for `importlinter`.
///
/// Expected behavior:
/// - `importlinter` gives its table, the text as a text, the boolean as a boolean, the number as it is written, and the list of tables as a list of tables;
/// - `other` gives none;
/// - the file that is no TOML is refused in the words of the reader of TOML.
#[test]
fn a_tool_s_table_is_read_with_each_value_as_it_is_written() {
    let text = b"[tool.importlinter]\nroot_package = \"shop\"\ninclude_external_packages = true\ndepth = 2\n[[tool.importlinter.contracts]]\nname = \"Layers\"\nlayers = [\"shop.web\", \"shop.db\"]\n";
    let texts = |texts: &[&str]| {
        Value::List(
            texts
                .iter()
                .map(|text| Value::Text((*text).to_owned()))
                .collect(),
        )
    };

    let read = ProjectFiles.tool(text, "importlinter").unwrap();
    let other = ProjectFiles.tool(text, "other").unwrap();
    let refused = ProjectFiles.tool(b"[tool\n", "importlinter");

    let contract = Value::Table(BTreeMap::from([
        ("name".to_owned(), Value::Text("Layers".to_owned())),
        ("layers".to_owned(), texts(&["shop.web", "shop.db"])),
    ]));
    let expected = BTreeMap::from([
        ("root_package".to_owned(), Value::Text("shop".to_owned())),
        ("include_external_packages".to_owned(), Value::Boolean(true)),
        ("depth".to_owned(), Value::Written("2".to_owned())),
        ("contracts".to_owned(), Value::List(vec![contract])),
    ]);
    assert_eq!(read, Some(expected));
    assert_eq!(other, None);
    assert!(refused.unwrap_err().starts_with("the file is no TOML: "));
}

/// A table at some keys of a TOML file is read with each value as it is written, at the file's top or under a tool's table, and a key that holds no table gives none.
///
/// Scenario: an `ordy.toml` whose `[impact]` holds a number and an array of one table; a `pyproject.toml` whose `[tool.ordy.impact]` holds a text; each asked for its table, and the first for `impact.ceiling`, which is no table, and for `nope`.
///
/// Expected behavior:
/// - the first gives its number as written and its array as a list of one table, and the second its text;
/// - `impact.ceiling` and `nope` give none.
#[test]
fn a_table_at_some_keys_is_read_with_each_value_as_it_is_written() {
    let own = b"[impact]\nceiling = 0.5\n[[impact.inert]]\nwhy = \"Prose.\"\n";
    let project = b"[tool.ordy.impact]\nfresh_for = \"72h\"\n";

    let read = ProjectFiles.table(own, &["impact"]).unwrap();
    let tabled = ProjectFiles
        .table(project, &["tool", "ordy", "impact"])
        .unwrap();
    let number = ProjectFiles.table(own, &["impact", "ceiling"]).unwrap();
    let nope = ProjectFiles.table(own, &["nope"]).unwrap();

    let inert = Value::Table(BTreeMap::from([(
        "why".to_owned(),
        Value::Text("Prose.".to_owned()),
    )]));
    let expected = BTreeMap::from([
        ("ceiling".to_owned(), Value::Written("0.5".to_owned())),
        ("inert".to_owned(), Value::List(vec![inert])),
    ]);
    assert_eq!(read, Some(expected));
    let fresh = BTreeMap::from([("fresh_for".to_owned(), Value::Text("72h".to_owned()))]);
    assert_eq!(tabled, Some(fresh));
    assert_eq!((number, nope), (None, None));
}

/// A whole number of a table is given in base ten, whatever base the file writes it in, and any other number as the file writes it.
///
/// Scenario: an `ordy.toml` whose `[impact]` holds 31 in base sixteen, 15 in base eight, 5 in base two, a thousand with a `_`, -7, the greatest whole number of 64 bits and one of 136, each in base sixteen, and a float with an exponent is asked for its table.
///
/// Expected behavior:
/// - the first six are `31`, `15`, `5`, `1000`, `-7` and `18446744073709551615`;
/// - the one of 136 bits and the float are as written.
#[test]
fn a_whole_number_of_a_table_is_given_in_base_ten_whatever_base_it_is_written_in() {
    let past = format!("0x{}", "f".repeat(34));
    let text = format!(
        "[impact]\na = 0x1f\nb = 0o17\nc = 0b101\nd = 1_000\ne = -7\nf = 0xffffffffffffffff\ng = {past}\nh = 1e1\n"
    );

    let read = ProjectFiles.table(text.as_bytes(), &["impact"]).unwrap();

    let given: Vec<Value> = read.unwrap().into_values().collect();
    let greatest = "18446744073709551615";
    let written = ["31", "15", "5", "1000", "-7", greatest, &past, "1e1"];
    assert_eq!(given, written.map(|each| Value::Written(each.to_owned())));
}

/// The keys beneath a table come in the order in which the file writes them, an entry of a list of tables by its place, and a name that is no bare key of TOML quoted, so that no name reads as two parts of a path.
///
/// Scenario: an `ordy.toml` whose `[[impact.owes]]` entry, holding `tests`, `tset` and `why`, comes before its `[[impact.inert]]` entry, holding `change`, `xx` and `why`; one whose `[impact]` holds `suite` and then `"cei.ling"`, and whose `[[impact.inert]]` entry holds `change` and then `"why.not"`; a `pyproject.toml` whose `[tool.ordy.impact]` holds `"fresh.for"` and then `ceiling`; each asked for the keys beneath its table.
///
/// Expected behavior:
/// - the first gives `owes` and its entry's keys before `inert` and its entry's, in the order of the file and not of the names;
/// - the second gives `suite`, `"cei.ling"`, `inert`, `inert[1].change` and `inert[1]."why.not"`;
/// - the third gives `"fresh.for"` and then `ceiling`.
#[test]
fn the_keys_beneath_a_table_come_in_the_file_s_order_each_name_apart_from_its_path() {
    let two = b"[[impact.owes]]\ntests = \"//tests\"\ntset = \"x\"\nwhy = \"All.\"\n\n[[impact.inert]]\nchange = \"//docs\"\nxx = \"x\"\nwhy = \"Prose.\"\n";
    let dotted = b"[impact]\nsuite = \"//tests\"\n\"cei.ling\" = 0.1\n[[impact.inert]]\nchange = \"//data\"\n\"why.not\" = \"x\"\n";
    let project = b"[tool.ordy.impact]\n\"fresh.for\" = \"1h\"\nceiling = 0.5\n";
    let paths = |file: &[u8], at: &[&str]| ProjectFiles.paths(file, at).unwrap().unwrap();

    let ordered = paths(two, &["impact"]);
    let quoted = paths(dotted, &["impact"]);
    let tabled = paths(project, &["tool", "ordy", "impact"]);

    let owes = ["owes", "owes[1].tests", "owes[1].tset", "owes[1].why"];
    let inert = ["inert", "inert[1].change", "inert[1].xx", "inert[1].why"];
    assert_eq!(ordered, [owes, inert].concat());
    assert_eq!(
        quoted,
        [
            "suite",
            "\"cei.ling\"",
            "inert",
            "inert[1].change",
            "inert[1].\"why.not\""
        ]
    );
    assert_eq!(tabled, ["\"fresh.for\"", "ceiling"]);
}
