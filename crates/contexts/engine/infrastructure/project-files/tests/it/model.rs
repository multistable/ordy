// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader held equal to the reference model: each file is made as the model's values, written as TOML, and read by both.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use model::written::{Beside, Reading, StatedRoot, Value, stated};
use ordy_project_files::ProjectFiles;
use ports::Projects;

/// The backends that the files name: none, each of the seven, one that is not read, one of the seven with a space after it, and a value that is no text.
pub(crate) fn backends() -> Vec<Option<Value>> {
    let named = [
        "setuptools.build_meta",
        "setuptools.build_meta:__legacy__",
        "hatchling.build",
        "flit_core.buildapi",
        "uv_build",
        "poetry.core.masonry.api",
        "pdm.backend",
        "maturin",
        "mesonpy",
        "hatchling.build ",
    ];
    let mut backends: Vec<Option<Value>> = vec![None, Some(Value::Other)];
    backends.extend(named.iter().map(|name| Some(text(name))));
    backends
}

/// The keys that a backend reads or that make a form that is not read, and two tables on the way to them.
pub(crate) const KEYS: [&[&str]; 21] = [
    &["tool", "setuptools", "package-dir"],
    &["tool", "setuptools", "packages"],
    &["tool", "setuptools", "py-modules"],
    &["tool", "hatch", "build", "dev-mode-dirs"],
    &["tool", "hatch", "build", "dev-mode-exact"],
    &["tool", "hatch", "build", "only-include"],
    &["tool", "hatch", "build", "targets", "wheel", "packages"],
    &["tool", "hatch", "build", "targets", "wheel", "sources"],
    &["tool", "flit", "module", "name"],
    &["tool", "uv", "build-backend", "module-root"],
    &["tool", "poetry", "packages"],
    &["tool", "pdm", "build", "package-dir"],
    &["tool", "maturin", "python-source"],
    &["tool", "maturin", "module-name"],
    &["tool", "hatch", "build", "packages"],
    &["tool", "hatch", "build", "sources"],
    &[
        "tool",
        "hatch",
        "build",
        "targets",
        "wheel",
        "dev-mode-dirs",
    ],
    &["tool", "hatch", "build", "targets", "wheel", "only-include"],
    &["tool"],
    &["build-system"],
    &["tool", "setuptools", "packages", "find", "where"],
];

/// Returns `text` as a value.
pub(crate) fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the list of `items` as a value.
fn list(items: Vec<Value>) -> Value {
    Value::List(items)
}

/// Returns the table of `pairs` as a value.
fn table(pairs: Vec<(&str, Value)>) -> Value {
    Value::Table(
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

/// The values that a key is given: texts of each form of folder, lists of texts, of folders with parts `.`, `..` and none, of nothing and of other kinds, tables of folders and of `find`, and a value of another kind.
pub(crate) fn values() -> Vec<Value> {
    let texts = |items: &[&str]| list(items.iter().map(|item| text(item)).collect());
    vec![
        text("lib"),
        text("./src/"),
        text(""),
        text("pkg.sub"),
        text("a..b"),
        text("../x"),
        text("/x"),
        texts(&["lib/pkg", "src"]),
        texts(&["b", "a"]),
        texts(&[]),
        texts(&["../x"]),
        texts(&["."]),
        texts(&[""]),
        texts(&["lib/pkg/..", "data"]),
        texts(&["src", "./src"]),
        list(vec![Value::Other]),
        table(vec![("", text("lib"))]),
        table(vec![("pkg", text("code"))]),
        table(vec![(
            "find",
            table(vec![("where", texts(&["src", "lib"]))]),
        )]),
        table(vec![("find", table(Vec::new()))]),
        table(vec![("find", Value::Other)]),
        list(vec![
            table(vec![("include", text("pkg")), ("from", text("lib"))]),
            table(vec![("include", text("x"))]),
        ]),
        list(vec![table(vec![("from", Value::Other)])]),
        Value::Other,
    ]
}

/// The tree around a project's file, as a reading is given it: the paths of the tree's files, and each file and each link that stands beside the project's file.
pub(crate) type Around = (Vec<String>, Vec<Beside>);

/// The trees around the file of the project at `folder`: one of no file; a `setup.py`, a file; a `setup.cfg`, a link, which is no path of the tree; modules named `lib` and `pkg.sub` under `src` and in the project's folder; a package `pkg` and a module `pkg` under `lib`, beside a folder `data` that holds no module; and packages under `src` and `lib`, beside a module under `-x`. Each file that stands in the project's folder itself stands beside its file.
pub(crate) fn around(folder: &str) -> Vec<Around> {
    let files = |paths: &[&str]| -> Around {
        let at = |path: &&str| {
            if folder == "." {
                (*path).to_owned()
            } else {
                format!("{folder}/{path}")
            }
        };
        let beside = paths
            .iter()
            .filter(|path| !path.contains('/'))
            .map(|name| Beside::File((*name).to_owned()));
        (paths.iter().map(at).collect(), beside.collect())
    };
    vec![
        files(&[]),
        files(&["setup.py"]),
        (Vec::new(), vec![Beside::Link("setup.cfg".to_owned())]),
        files(&["src/lib/__init__.py", "pkg/sub.py"]),
        files(&["lib.py", "src/lib/__init__.py"]),
        files(&["lib/pkg/__init__.py", "lib/pkg.py", "data/x.json"]),
        files(&["src/lib/__init__.py", "lib/pkg/__init__.py", "-x/y.py"]),
    ]
}

/// Returns `value` written as TOML, inline.
fn written(value: &Value) -> String {
    match value {
        Value::Text(text) => quoted(text),
        Value::List(items) => format!(
            "[{}]",
            items.iter().map(written).collect::<Vec<_>>().join(", ")
        ),
        Value::Table(fields) => format!(
            "{{{}}}",
            fields
                .iter()
                .map(|(key, value)| format!("{} = {}", quoted(key), written(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Other => "1".to_owned(),
    }
}

/// Returns `text` as a basic string of TOML.
fn quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            letter if letter.is_control() => {
                let _ = write!(quoted, "\\u{:04x}", u32::from(letter));
            }
            letter => quoted.push(letter),
        }
    }
    quoted.push('"');
    quoted
}

/// Returns the file of `fields`, each written as a key of the top table and its inline value.
pub(crate) fn document(fields: &BTreeMap<String, Value>) -> String {
    fields
        .iter()
        .fold(String::new(), |mut document, (key, value)| {
            let _ = writeln!(document, "{} = {}", quoted(key), written(value));
            document
        })
}

/// Puts `value` at `keys` of `fields`, making the tables on the way.
fn put(fields: &mut BTreeMap<String, Value>, keys: &[&str], value: Value) {
    let Some((first, rest)) = keys.split_first() else {
        return;
    };
    if rest.is_empty() {
        fields.insert((*first).to_owned(), value);
        return;
    }
    let inner = fields
        .entry((*first).to_owned())
        .or_insert_with(|| Value::Table(BTreeMap::new()));
    if let Value::Table(inner) = inner {
        put(inner, rest, value);
    }
}

/// Returns the file that names `backend`, or none, with each of `keyed` given its value.
pub(crate) fn file(
    backend: Option<&Value>,
    keyed: &[(&[&str], &Value)],
) -> BTreeMap<String, Value> {
    let mut fields = BTreeMap::new();
    put(&mut fields, &["project", "name"], text("demo-pkg"));
    if let Some(backend) = backend {
        put(
            &mut fields,
            &["build-system", "build-backend"],
            backend.clone(),
        );
    }
    for (keys, value) in keyed {
        put(&mut fields, keys, (*value).clone());
    }
    fields
}

/// Returns the reading of the adapter in the model's words.
fn modelled(reading: ports::Reading) -> Reading {
    match reading {
        ports::Reading::Roots(stated) => {
            // The model makes a stated root by the port's own rule, so a root that it would not make is lost here and the reading differs from the model's.
            let modelled =
                |one: &ports::StatedRoot| StatedRoot::judged_by(one.root(), one.judged());
            Reading::Roots(stated.iter().filter_map(modelled).collect())
        }
        ports::Reading::Nothing => Reading::Nothing,
        ports::Reading::NotRead(_) => Reading::NotRead,
        ports::Reading::Invalid(_) => Reading::Invalid,
    }
}

/// Returns what stands beside a project's file in the port's words, as the model's `beside` gives it.
fn ported(beside: &[Beside]) -> Vec<ports::Beside> {
    beside
        .iter()
        .map(|entry| match entry {
            Beside::File(name) => ports::Beside::File(name.clone()),
            Beside::Link(name) => ports::Beside::Link(name.clone()),
        })
        .collect()
}

/// Returns each file, with its folder and the tree around it, on which the adapter's reading differs from the model's, written as TOML.
pub(crate) fn differing(files: &[(String, BTreeMap<String, Value>, Around)]) -> Vec<String> {
    files
        .iter()
        .filter_map(|(folder, fields, (paths, beside))| {
            let toml = document(fields);
            let theirs = stated(folder, Some(&Value::Table(fields.clone())), paths, beside);
            let ours =
                modelled(ProjectFiles.reading(folder, toml.as_bytes(), paths, &ported(beside)));
            (ours != theirs).then(|| {
                format!("{folder} {paths:?} {beside:?}\n{toml}{ours:?} against {theirs:?}")
            })
        })
        .collect()
}

/// The reader gives the model's reading of every file that two keys make, and of a file that is no TOML.
///
/// Scenario: for a project at `p`, every file that names one of the eleven backends, or none, and gives two of the twenty-one keys each one of three values, a folder `lib`, a list of two folders and a value of another kind, is written as TOML and read by the reader and by the model, in a tree of no file, with nothing beside it; then the bytes `[project` are read by the reader, and no file by the model.
///
/// Expected behavior:
/// - 22,680 files are read, and the reader's reading of each is the model's;
/// - the bytes that are no TOML are invalid, by the reader as by the model, the reader saying that the file is no TOML.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_two_keys() {
    let few = [text("lib"), list(vec![text("b"), text("a")]), Value::Other];
    let mut files = Vec::new();
    for backend in backends() {
        for (at, first) in KEYS.iter().enumerate() {
            for second in KEYS.iter().skip(at + 1) {
                for one in &few {
                    for other in &few[..3] {
                        let fields = file(backend.as_ref(), &[(first, one), (second, other)]);
                        files.push(("p".to_owned(), fields, (Vec::new(), Vec::new())));
                    }
                }
            }
        }
    }

    let broken = ProjectFiles.reading("p", b"[project", &[], &[]);

    assert_eq!(files.len(), 22_680);
    assert_eq!(differing(&files), Vec::<String>::new());
    assert_eq!(stated("p", None, &[], &[]), Reading::Invalid);
    assert!(
        matches!(&broken, ports::Reading::Invalid(why) if why.starts_with("the file is no TOML: ")),
        "{broken:?}"
    );
}

/// A key's path from a file's top, and the value that it is given.
pub(crate) type Statement = (&'static [&'static str], Value);

/// Returns the statements that two keys make together in the readings of setuptools, hatchling and maturin: each key that one reads beside another, of a form that states a folder, that is not read or that is invalid.
pub(crate) fn statements() -> Vec<Statement> {
    let texts = |items: &[&str]| list(items.iter().map(|item| text(item)).collect());
    let package_dir: &'static [&'static str] = &["tool", "setuptools", "package-dir"];
    let packages: &'static [&'static str] = &["tool", "setuptools", "packages"];
    let modules: &'static [&'static str] = &["tool", "setuptools", "py-modules"];
    let wheel: &'static [&'static str] =
        &["tool", "hatch", "build", "targets", "wheel", "packages"];
    let dev_dirs: &'static [&'static str] = &["tool", "hatch", "build", "dev-mode-dirs"];
    vec![
        (package_dir, table(vec![("", text("lib"))])),
        (package_dir, table(vec![("pkg", text("code"))])),
        (package_dir, table(vec![("", text("../x"))])),
        (packages, texts(&["pkg"])),
        (packages, texts(&[])),
        (
            packages,
            table(vec![(
                "find",
                table(vec![("where", texts(&["src", "lib"]))]),
            )]),
        ),
        (packages, table(vec![("find", table(Vec::new()))])),
        (packages, table(Vec::new())),
        (packages, text("x")),
        (
            &["tool", "setuptools", "packages", "find", "where"],
            texts(&["../x"]),
        ),
        (modules, texts(&[])),
        (modules, texts(&["lib"])),
        (dev_dirs, texts(&["-x", "."])),
        (dev_dirs, texts(&[])),
        (wheel, texts(&["src", "lib/pkg"])),
        (wheel, texts(&["data"])),
        (wheel, texts(&["."])),
        (
            &["tool", "hatch", "build", "packages"],
            texts(&["lib/pkg.py"]),
        ),
        (
            &["tool", "hatch", "build", "targets", "wheel", "sources"],
            table(Vec::new()),
        ),
        (&["tool", "hatch"], Value::Other),
        (dev_dirs, texts(&["lib"])),
        (wheel, texts(&[""])),
        (wheel, texts(&[".."])),
        (wheel, texts(&["src/.."])),
        (&["tool", "hatch", "build", "packages"], text("x")),
        (&["tool", "hatch", "build", "dev-mode-exact"], Value::Other),
        (
            &[
                "tool",
                "hatch",
                "build",
                "targets",
                "wheel",
                "dev-mode-dirs",
            ],
            texts(&["src"]),
        ),
        (&["tool", "maturin", "python-source"], text("python")),
        (&["tool", "maturin", "module-name"], text("pkg.sub")),
        (&["tool", "maturin", "module-name"], text("a..b")),
    ]
}

/// The reader gives the model's reading of every file that two statements make, where one key's reading turns on another's.
///
/// Scenario: for a project at the top, every file that names one of the eleven backends, or none, and gives two of the thirty statements of setuptools', hatchling's and maturin's keys, the second put after the first, is written as TOML, with each of seven trees around it, a file and a link of setuptools' own among them, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 36,540 files are read, and the reader's reading of each is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_two_statements() {
    let statements = statements();
    let mut files = Vec::new();
    for backend in backends() {
        for (at, (first, one)) in statements.iter().enumerate() {
            for (second, other) in statements.iter().skip(at + 1) {
                for around in around(".") {
                    let fields = file(backend.as_ref(), &[(first, one), (second, other)]);
                    files.push((".".to_owned(), fields, around));
                }
            }
        }
    }

    assert_eq!(files.len(), 36_540);
    assert_eq!(differing(&files), Vec::<String>::new());
}
