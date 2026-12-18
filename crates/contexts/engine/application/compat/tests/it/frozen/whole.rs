// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every frozen file is read whole at the head that it was frozen from: import-linter judges no contract of a file where it cannot find one module or one ignored import, so each name that the freezing writes is one that the file's own graph holds (7.2 and 7.3 of `docs/spec/migrate.md`).

use std::collections::BTreeSet;

use declarations::{Table, Value};
use graph::{Graph, Head};

use super::declared::{document, forbid_of, listed, text, tree};
use super::judged::{alone, aside, frozen, held, read_from_the_top, refrozen};

/// Returns the contract file whose one contract, over the root package `app`, forbids `sources` to reach `targets`, with `more` options.
fn file(sources: &[&str], targets: &[&str], more: &str) -> String {
    let list = |modules: &[&str]| modules.join("\n    ");
    format!(
        "[importlinter]\nroot_packages =\n    app\n\n[importlinter:contract:it]\nname = it\ntype = forbidden\nsource_modules =\n    {}\nforbidden_modules =\n    {}\n{more}",
        list(sources),
        list(targets)
    )
}

/// A set of many patterns of any depth comes back as the patterns that it was, with no module beside them that the head does not hold.
///
/// Scenario: on `app`, whose folder `chat/a` holds `state`, `event`, `action`, `extract`, `view`, `index` and `models`, where `state` imports `app.web`: four patterns `app.chat.**.state` and on, and seven, each as the sources of a contract to `app.web`, with a plain module beside them, and as what `app.web` may not reach.
///
/// Expected behavior:
/// - each frozen contract names its patterns and no other module, and has the verdict of the one that it came from.
#[test]
fn many_patterns_of_any_depth_in_one_set_come_back_with_no_absent_module() {
    let names = [
        "state", "event", "action", "extract", "view", "index", "models",
    ];
    let paths = names.map(|name| format!("app/chat/a/{name}.py"));
    let modules = names.map(|name| format!("app.chat.a.{name}"));
    let mut files = vec![
        ("app/__init__.py", "app"),
        ("app/chat/__init__.py", "app.chat"),
        ("app/chat/a/__init__.py", "app.chat.a"),
        ("app/jobs.py", "app.jobs"),
        ("app/web.py", "app.web"),
    ];
    let pairs = paths.iter().zip(&modules);
    files.extend(pairs.map(|(path, module)| (path.as_str(), module.as_str())));
    let snapshot = tree(&files, &[("app/chat/a/state.py", "app/web.py")]);
    let graph = Graph::<Head>::of(&snapshot);
    let patterns = names.map(|name| format!("app.chat.**.{name}"));
    for many in [4, 7] {
        let mut set: Vec<&str> = patterns.iter().take(many).map(String::as_str).collect();
        set.sort_unstable();
        let mut beside = set.clone();
        beside.push("app.jobs");
        let web = ["app.web"];
        for (given, verdict) in [
            (file(&set, &web, ""), "broken"),
            (file(&beside, &web, ""), "broken"),
            (file(&web, &set, ""), "kept"),
        ] {
            let frozen = refrozen(&graph, &given).text;

            let written = |text: &str| -> BTreeSet<String> {
                let lines = text.lines().map(str::trim);
                let modules = lines.filter(|line| line.starts_with("app."));
                modules.map(str::to_owned).collect()
            };
            assert_eq!(written(&frozen), written(&given), "{frozen}");
            let judged = read_from_the_top(&graph, &frozen);
            assert_eq!(alone(&judged), [verdict], "{frozen}");
        }
    }
}

/// The module that a glob of any depth names with no folder between is written beside the pattern, since import-linter's `**` is one part or more.
///
/// Scenario: the forbid from seven globs `//app/chat/**/state.py` and on, and from `//app/chat/**/nope.py`, which names nothing, to `//app/web.py`, on an `app` that holds each of them in `chat/a`, `state` in `chat` too, which imports `web`, and in `chat` a package `view`, which no glob names.
///
/// Expected behavior:
/// - the contract names the seven patterns and `app.chat.state`, and is broken.
#[test]
fn a_glob_of_any_depth_names_the_module_with_no_folder_between_where_the_head_holds_it() {
    let names = [
        "state", "event", "action", "extract", "view", "index", "models",
    ];
    let paths = names.map(|name| format!("app/chat/a/{name}.py"));
    let modules = names.map(|name| format!("app.chat.a.{name}"));
    let mut files = vec![
        ("app/__init__.py", "app"),
        ("app/chat/__init__.py", "app.chat"),
        ("app/chat/state.py", "app.chat.state"),
        ("app/chat/view/__init__.py", "app.chat.view"),
        ("app/chat/view/own.py", "app.chat.view.own"),
        ("app/chat/a/__init__.py", "app.chat.a"),
        ("app/web.py", "app.web"),
    ];
    let pairs = paths.iter().zip(&modules);
    files.extend(pairs.map(|(path, module)| (path.as_str(), module.as_str())));
    let snapshot = tree(&files, &[("app/chat/state.py", "app/web.py")]);
    let graph = Graph::<Head>::of(&snapshot);
    let globs = names.map(|name| format!("//app/chat/**/{name}.py"));
    let from = format!("{} union //app/chat/**/nope.py", globs.join(" union "));
    let forbid = forbid_of("it", 1, (&from, "//app/web.py"), &held_in("//app"));

    let frozen = frozen(&graph, &document(&[forbid], &[])).text;

    let written = "source_modules =\n    app.chat.**.action\n    app.chat.**.event\n    app.chat.**.extract\n    app.chat.**.index\n    app.chat.**.models\n    app.chat.**.state\n    app.chat.**.view\n    app.chat.state\nforbidden";
    assert!(frozen.contains(written), "{frozen}");
    let judged = read_from_the_top(&graph, &frozen);
    assert_eq!(alone(&judged), ["broken"], "{frozen}");
}

/// Returns the settings of [`held`] with the universe `universe`.
pub(super) fn held_in(universe: &str) -> Vec<(&'static str, Value)> {
    let mut settings = held();
    settings.retain(|(key, _)| *key != "universe");
    settings.push(("universe", text(universe)));
    settings
}

/// An accept is written with no import into a package that the file does not read, through which import-linter follows no route.
///
/// Scenario: the one root package `app`, where `t` imports `m` and `scripts.r`, both of which import `x`; the contract from `app.t` to `app.x`, which ignores `app.t -> app.m` as debt, an accept from `t` to `x` once migrated.
///
/// Expected behavior:
/// - the frozen file ignores `app.t -> app.m` alone, and its contract is kept, as the one that it came from is.
#[test]
fn an_accept_names_no_import_into_a_package_that_the_file_does_not_read() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/m.py", "app.m"),
        ("app/t.py", "app.t"),
        ("app/x.py", "app.x"),
        ("scripts/__init__.py", "scripts"),
        ("scripts/r.py", "scripts.r"),
    ];
    let imports = [
        ("app/t.py", "app/m.py"),
        ("app/t.py", "scripts/r.py"),
        ("app/m.py", "app/x.py"),
        ("scripts/r.py", "app/x.py"),
    ];
    let snapshot = tree(&files, &imports);
    let graph = Graph::<Head>::of(&snapshot);
    let ignored = "ignore_imports =\n    # debt (owner: us): It waits.\n    app.t -> app.m\n";
    let given = file(&["app.t"], &["app.x"], ignored);

    let frozen = refrozen(&graph, &given).text;

    assert_eq!(alone(&read_from_the_top(&graph, &given)), ["kept"]);
    let judged = read_from_the_top(&graph, &frozen);
    assert_eq!(alone(&judged), ["kept"], "{frozen}");
    assert_eq!(frozen.matches(" -> ").count(), 1, "{frozen}");
    assert!(frozen.contains("    app.t -> app.m\n"), "{frozen}");
}

/// An exception whose imports import-linter does not read is left out, and listed.
///
/// Scenario: on `app`, whose `t` imports `x`, `conf`, a module of one file at the top, `scripts.r`, and `old.y`, in a folder with no `__init__.py`: the forbid from `t` to `x`, with an exception from `t` to each of the other three.
///
/// Expected behavior:
/// - the file holds no ignored import, its contract is broken, and each exception is listed left out.
#[test]
fn an_exception_of_an_import_that_the_file_does_not_read_is_left_out() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/old/y.py", "app.old.y"),
        ("app/t.py", "app.t"),
        ("app/x.py", "app.x"),
        ("conf.py", "conf"),
        ("scripts/__init__.py", "scripts"),
        ("scripts/r.py", "scripts.r"),
    ];
    let others = ["app/old/y.py", "conf.py", "scripts/r.py"];
    let mut imports = vec![("app/t.py", "app/x.py")];
    imports.extend(others.map(|other| ("app/t.py", other)));
    let snapshot = tree(&files, &imports);
    let graph = Graph::<Head>::of(&snapshot);
    let sets = ("//app/t.py", "//app/x.py");
    let why = [("why", text("By design."))];
    for other in others {
        let to = format!("//{other}");
        let masked = aside(("exceptions", 2), "it", ("//app/t.py", &to), &why);
        let forbid = forbid_of("it", 1, sets, &held_in("//app"));

        let frozen = frozen(&graph, &document(&[forbid, masked], &[]));

        let judged = read_from_the_top(&graph, &frozen.text);
        assert_eq!(alone(&judged), ["broken"], "{other}: {}", frozen.text);
        assert!(!frozen.text.contains(" -> "), "{other}: {}", frozen.text);
        assert_eq!(listed(&frozen), [("it".to_owned(), "left_out")], "{other}");
    }
}

/// A module whose name holds a hyphen, which import-linter takes by its name alone in a set, and under no wildcard nor in an ignored import, is written by its name, and an ignored import of it is left out, and listed.
///
/// Scenario: on `app`, whose packages `m` and `n` each hold `run-it.py`, where that of `m` imports `x`: the forbid from `//app/*/run-it.py` to `x`; that with an exception from `app/m/run-it.py` to `x`, and one from the folder `app/m`; and the forbid from `//app/*/go-on.py`, which names nothing.
///
/// Expected behavior:
/// - the first contract names both modules, and is broken; with the first exception it is broken too, and the exception is listed left out; with the second it is kept, and nothing is listed;
/// - the last forbid is left out.
#[test]
fn a_module_whose_name_holds_a_hyphen_is_written_by_its_name_and_not_in_an_ignored_import() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/m/__init__.py", "app.m"),
        ("app/m/run-it.py", ""),
        ("app/n/__init__.py", "app.n"),
        ("app/n/run-it.py", ""),
        ("app/x.py", "app.x"),
    ];
    let snapshot = tree(&files, &[("app/m/run-it.py", "app/x.py")]);
    let graph = Graph::<Head>::of(&snapshot);
    let out = [("it".to_owned(), "left_out")];
    let why = [("why", text("By design."))];
    let rows = [
        (None, "broken", &[][..]),
        (Some("//app/m/run-it.py"), "broken", &out[..]),
        (Some("//app/m"), "kept", &[]),
    ];
    for (masked, verdict, expected) in rows {
        let sets = ("//app/*/run-it.py", "//app/x.py");
        let mut tables = vec![forbid_of("it", 1, sets, &held_in("//app"))];
        let ends = masked.map(|from| (from, "//app/x.py"));
        tables.extend(ends.map(|ends| aside(("exceptions", 2), "it", ends, &why)));

        let frozen = frozen(&graph, &document(&tables, &[]));

        let sources = "source_modules =\n    app.m.run-it\n    app.n.run-it\n";
        assert!(frozen.text.contains(sources), "{}", frozen.text);
        let judged = read_from_the_top(&graph, &frozen.text);
        assert_eq!(alone(&judged), [verdict], "{masked:?}: {}", frozen.text);
        assert_eq!(listed(&frozen), expected, "{masked:?}");
    }

    let sets = ("//app/*/go-on.py", "//app/x.py");
    let nothing = forbid_of("it", 1, sets, &held_in("//app"));
    assert_eq!(listed(&frozen(&graph, &document(&[nothing], &[]))), out);
}

/// The first import of a route of an accept, out of a module whose name import-linter takes in no ignored import, is listed left out, though the accept writes another.
///
/// Scenario: on `app`, whose `a/k` and `a/run-it` each import `m`, which imports `x`: the forbid from `//app/a` to `//app/x.py`, with an accept between the two.
///
/// Expected behavior:
/// - the file ignores `app.a.k -> app.m` alone, and its contract is broken;
/// - the accept is listed widened, and left out for `app.a.run-it -> app.m`.
#[test]
fn a_first_import_out_of_a_module_whose_name_holds_a_hyphen_is_listed() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/a/__init__.py", "app.a"),
        ("app/a/k.py", "app.a.k"),
        ("app/a/run-it.py", ""),
        ("app/m.py", "app.m"),
        ("app/x.py", "app.x"),
    ];
    let imports = [
        ("app/a/k.py", "app/m.py"),
        ("app/a/run-it.py", "app/m.py"),
        ("app/m.py", "app/x.py"),
    ];
    let snapshot = tree(&files, &imports);
    let graph = Graph::<Head>::of(&snapshot);
    let ends = ("//app/a", "//app/x.py");
    let owed = [("why", text("It waits.")), ("owner", text("us"))];
    let tables = [
        forbid_of("it", 1, ends, &held_in("//app")),
        aside(("accept", 2), "it", ends, &owed),
    ];

    let frozen = frozen(&graph, &document(&tables, &[]));

    assert_eq!(frozen.text.matches(" -> ").count(), 1, "{}", frozen.text);
    assert!(
        frozen.text.contains("    app.a.k -> app.m\n"),
        "{}",
        frozen.text
    );
    let judged = read_from_the_top(&graph, &frozen.text);
    assert_eq!(alone(&judged), ["broken"], "{}", frozen.text);
    let at = |how| ("it".to_owned(), how);
    assert_eq!(listed(&frozen), [at("left_out"), at("widened")]);
    let masks = |why: &str| why.contains("`app.a.run-it -> app.m`");
    assert!(
        frozen.listed.iter().any(|one| masks(&one.why)),
        "{:?}",
        frozen.listed
    );
}

/// The folders that a drawn tree's files stand in, each but `app/old` with an `__init__.py`.
const FOLDERS: [&str; 6] = [
    "app",
    "app/chat",
    "app/chat/a",
    "app/run",
    "app/old",
    "scripts",
];

/// The names that a drawn tree's files bear in a folder.
const NAMES: [&str; 6] = [
    "state",
    "event",
    "action",
    "extract",
    "0001_initial",
    "run-it",
];

/// The paths and globs that a drawn set is of: four of any depth, which a set of them all writes as eight expressions of modules that import-linter reads (7.9).
const SETS: [&str; 10] = [
    "//app/chat/**/state.py",
    "//app/chat/**/event.py",
    "//app/chat/**/action.py",
    "//app/**/extract.py",
    "//app/*/0001_initial.py",
    "//app/*/run-it.py",
    "//app/chat/*",
    "//app/chat/a",
    "//app/run",
    "//app/state.py",
];

/// The ends that a drawn exception or accept is of, beside those of [`SETS`]: every module of `app`, and what import-linter does not read of the file's root packages.
const ENDS: [&str; 6] = [
    "//app",
    "//app/old",
    "//app/old/state.py",
    "//conf.py",
    "//scripts",
    "//scripts/state.py",
];

/// The numbers drawn from one seed, each of the one before it.
struct Draw(u64);

impl Draw {
    /// Returns the next number below `below`.
    fn next(&mut self, below: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap_or_default() % below
    }

    /// Returns one of `items`.
    fn one<'i>(&mut self, items: &[&'i str]) -> &'i str {
        let at = self.next(items.len());
        items.get(at).copied().unwrap_or_default()
    }
}

/// Files with their modules, or imports by their two ends.
type Pairs = Vec<(String, String)>;

/// Returns the files of a drawn tree, `conf.py` at its top, each with the module that the graph gives it, and up to sixty imports among them, none into a file whose name is no identifier.
fn drawn(draw: &mut Draw) -> (Pairs, Pairs) {
    let mut files = vec![("conf.py".to_owned(), "conf".to_owned())];
    for folder in FOLDERS {
        let package = folder.replace('/', ".");
        if folder != "app/old" {
            files.push((format!("{folder}/__init__.py"), package.clone()));
        }
        for name in NAMES {
            if draw.next(2) == 0 {
                let named = !name.contains('-') && !name.starts_with('0');
                let module = if named {
                    format!("{package}.{name}")
                } else {
                    String::new()
                };
                files.push((format!("{folder}/{name}.py"), module));
            }
        }
    }
    let mut imports = Vec::new();
    for _ in 0..draw.next(60) {
        let (from, to) = (draw.next(files.len()), draw.next(files.len()));
        // No import statement names a file whose name is no identifier.
        if let (Some((from, _)), Some((to, module))) = (files.get(from), files.get(to))
            && from != to
            && !module.is_empty()
        {
            imports.push((from.clone(), to.clone()));
        }
    }
    (files, imports)
}

/// Returns the tables of a drawn rule `id`, at `line`: a forbid between two sets of up to six of [`SETS`], over `app`, with an exception and an accept of drawn ends.
fn ruled(draw: &mut Draw, id: &'static str, line: u32) -> Vec<(&'static str, Table)> {
    let mut set = |most: usize| -> String {
        let many = draw.next(most) + 1;
        let set: Vec<&str> = (0..many).map(|_| draw.one(&SETS)).collect();
        set.join(" union ")
    };
    let (from, to) = (set(6), set(2));
    let mut settings = held_in("//app");
    settings.push(("direct", Value::Boolean(draw.next(2) == 0)));
    let ends: Vec<&str> = SETS.into_iter().chain(ENDS).collect();
    let mut end = || draw.one(&ends);
    let (excepted, accepted) = ((end(), end()), (end(), end()));
    let why = ("why", text("Drawn."));
    let owed = [why.clone(), ("owner", text("drawn"))];
    vec![
        forbid_of(id, line, (&from, &to), &settings),
        aside(("exceptions", line + 1), id, excepted, &[why]),
        aside(("accept", line + 2), id, accepted, &owed),
    ]
}

/// Returns `pairs`, each as it is read.
fn borrowed(pairs: &[(String, String)]) -> Vec<(&str, &str)> {
    let each = pairs.iter();
    each.map(|(one, other)| (one.as_str(), other.as_str()))
        .collect()
}

/// Returns whether grimp takes `expression` as one of modules: each part a wildcard, or of letters, digits and `_` alone.
fn expressed(expression: &str) -> bool {
    let word = |part: &str| part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    expression
        .split('.')
        .all(|part| word(part) || part == "*" || part == "**")
}

/// Every contract of a file frozen on a drawn tree is judged at the head that it was frozen from: the file names no module and no ignored import that import-linter does not find, and no expression that it does not take.
///
/// Scenario: 150 trees of the packages `app` and `scripts`, a module of one file and a folder with no `__init__.py`, whose files and up to sixty imports are drawn, some of a name with a hyphen or a digit first; on each, three forbids over `app`, whose sets are of up to six paths and globs, four of any depth, each with an exception and an accept whose ends are drawn from those and from what the file does not read.
///
/// Expected behavior:
/// - compat judges each contract of each file;
/// - each expression with a wildcard, and each side of an ignored import, is of letters, digits and `_`;
/// - more than 300 contracts and 100 ignored imports are written.
#[test]
fn a_frozen_file_is_read_whole_at_its_own_head() {
    let (mut contracts, mut ignored) = (0, 0);
    for seed in 0..150 {
        let mut draw = Draw(seed);
        let (files, imports) = drawn(&mut draw);
        let snapshot = tree(&borrowed(&files), &borrowed(&imports));
        let graph = Graph::<Head>::of(&snapshot);
        let mut tables = Vec::new();
        for (id, line) in [("one", 1), ("two", 11), ("three", 21)] {
            tables.extend(ruled(&mut draw, id, line));
        }
        let frozen = frozen(&graph, &document(&tables, &[]));
        if frozen.contracts.is_empty() {
            continue;
        }
        for (id, verdict) in read_from_the_top(&graph, &frozen.text) {
            let judged = ["kept", "broken"].contains(&verdict.as_str());
            assert!(
                judged,
                "{seed} {id}: {verdict}\n{imports:?}\n{}",
                frozen.text
            );
            contracts += 1;
        }
        for line in frozen.text.lines().map(str::trim) {
            let sides: Vec<&str> = line.split(" -> ").collect();
            ignored += sides.len() - 1;
            if sides.len() == 2 || line.contains('*') {
                let taken = sides.iter().all(|side| expressed(side));
                assert!(taken, "{seed}: {line}\n{}", frozen.text);
            }
        }
    }
    assert!(
        contracts > 300 && ignored > 100,
        "{contracts} contracts, {ignored} ignored imports"
    );
}
