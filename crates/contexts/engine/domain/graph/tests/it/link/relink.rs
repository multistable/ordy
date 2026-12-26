// SPDX-License-Identifier: MIT OR Apache-2.0
//! Relinking held equal to linking: some files of a codebase drawn from a seed, beside conftests and test modules and with strings, declarations and calls drawn, linked alone from the facts of the files that linking asks for, give the module name, the edges, the edges into external packages and their lines that the whole codebase linked gives them; and the helpers that `changed.rs` and `pinned/relinked.rs` relink with.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use facts::{
    Call, Callee, ContentId, Extractor, Facts, Header, Import, Imported, Literal, ParseStatus,
    Place, Pragma, Values,
};
use fastrand::Rng;
use ordy_graph::{
    BASEDIR, CONFTEST, Codebase, DECLARED, DISCOVERY, Declaring, Found, Graph, Head, Kind,
    LazyMode, Relinked, Relinking, Rows, STRING, UnresolvedCall, extends_its_path, link,
};

use crate::written::{Written, in_projects, spelled, written};

/// The files that a drawn codebase gains beside its own below: a conftest
/// at the top and one in a test folder, a test module in that folder and a
/// module beside it, and a test module at the top.
const BESIDE: [&str; 5] = [
    "conftest.py",
    "tests/conftest.py",
    "tests/test_drawn.py",
    "tests/helpers.py",
    "test_top.py",
];

/// Returns the file at `path` as `graph` holds it: its module name, its
/// edges and its edges into external packages, each with its line, and
/// its missing imports, each with its line and how it fails; with its
/// calls among `unresolved`, which no graph keeps, as the builder that
/// made it gave them.
pub(super) fn rows(graph: &Graph<'_, Head>, unresolved: &[UnresolvedCall], path: &str) -> Rows {
    let Some(file) = graph.file(path) else {
        return Rows::default();
    };
    let edges = graph.edges_from(file).map(|edge| {
        (
            graph.path(edge.to).unwrap_or_default().to_owned(),
            edge.certainty,
            edge.loads,
            graph.label(edge.mechanism).unwrap_or_default().to_owned(),
            graph.line(edge),
        )
    });
    let externals = graph.externals_from(file).map(|external| {
        (
            graph
                .external_name(external.package)
                .unwrap_or_default()
                .to_owned(),
            external.loads,
            external.means,
            graph.external_line(external),
        )
    });
    let missing = graph.missing_from(file).filter_map(|missing| {
        let fails = graph.missing_fails(missing)?;
        let line = graph.missing_line(missing);
        Some((missing.name.to_owned(), missing.loads, line, fails))
    });
    Rows {
        module: graph.module(file).map(str::to_owned),
        edges: edges.collect(),
        externals: externals.collect(),
        missing: missing.collect(),
        unresolved: unresolved
            .iter()
            .filter(|call| call.file == path)
            .map(|call| (call.line, call.called.clone()))
            .collect(),
    }
}

/// What relinking some files gave: each file's edges, how many times it
/// was linked, and how many files' facts it read.
pub(super) struct Gave {
    /// The edges of each file linked, by its path.
    pub(super) rows: BTreeMap<String, Rows>,
    /// How many times the files were linked before none was wanted.
    rounds: usize,
    /// How many files' facts were read in all.
    read: usize,
}

/// Returns what relinking `linked` gives, of the codebase whose files are
/// `files`, each its path, kind and facts, under the roots that `found`
/// gives and the lazy mode `lazy`, no path ignored: linked first with
/// their own facts alone, and again with the facts of each file wanted,
/// no other file's facts given; or why it came to no end: a refusal, or a
/// round that wants no file that it had not read.
pub(super) fn relinked<'files>(
    files: &[(&'files str, Kind, &'files Facts)],
    found: &Found,
    lazy: LazyMode,
    linked: &BTreeSet<&'files str>,
) -> Result<Gave, String> {
    let none = BTreeSet::new();
    relinked_beside(files, (found, lazy), (linked, (&none, &none)))
}

/// Returns what [`relinked`] gives, each file of `beside` among `linked`
/// given only its edges into the files at `added`, as
/// [`Relinking::relink_beside`] gives them.
pub(super) fn relinked_beside<'files>(
    files: &[(&'files str, Kind, &'files Facts)],
    (found, lazy): (&Found, LazyMode),
    (linked, (beside, added)): (&BTreeSet<&'files str>, (&BTreeSet<&str>, &BTreeSet<&str>)),
) -> Result<Gave, String> {
    let by_path: BTreeMap<&str, &Facts> = files
        .iter()
        .map(|(path, _, facts)| (*path, *facts))
        .collect();
    let extending = |path: &str| {
        by_path
            .get(path)
            .is_some_and(|facts| extends_its_path(facts))
    };
    let kinds = files.iter().map(|(path, kind, _)| (*path, *kind));
    let relinking = Relinking::of(kinds.collect(), found, lazy, &extending)
        .map_err(|twice| twice.to_string())?;
    let mut read: BTreeSet<&str> = linked.clone();
    for rounds in 1..=files.len() + 1 {
        let given = |path: &str| {
            read.contains(path)
                .then(|| by_path.get(path).copied())
                .flatten()
        };
        match relinking.relink_beside(
            (linked, (beside, added)),
            &given,
            (&|_| false, &Declaring::default()),
        ) {
            Relinked::Linked(rows) => {
                return Ok(Gave {
                    rows,
                    rounds,
                    read: read.len(),
                });
            }
            Relinked::Wants(wanted) => {
                let before = read.len();
                read.extend(by_path.keys().filter(|path| wanted.contains(**path)));
                if read.len() == before {
                    return Err(format!("round {rounds} wanted only files read: {wanted:?}"));
                }
            }
        }
    }
    Err("more rounds than files".to_owned())
}

/// Returns the place at the start of line `line`.
fn at(line: u32) -> Place {
    Place {
        line: NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN),
        column: NonZeroU32::MIN,
    }
}

/// Returns the facts of a file that states nothing, but for `calls`, each
/// its callee and its value, at the top level, one to a line from line 1.
pub(super) fn calling(calls: Vec<(Callee, Values)>) -> Facts {
    let placed = (1..).zip(calls).map(|(line, (callee, value))| Call {
        callee,
        called: None,
        start: None,
        value,
        place: at(line),
        last: at(line).line,
        within: None,
    });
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
        calls: placed.collect(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

/// Returns the import of `module` whole, at the top level of line `line`.
pub(super) fn importing(module: &str, line: u32) -> Import {
    Import {
        imported: Imported::Module {
            module: module.to_owned(),
            alias: None,
        },
        place: at(line),
        within: None,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns the files of `drawn`, each its path and facts, beside those of
/// `BESIDE` that it does not hold, which state nothing, with strings,
/// declarations, calls and imports drawn from `rng` after every statement
/// of theirs: each file one time in two a literal of a dotted name that a
/// path spells, one time in four a declaration that it loads a name that a
/// path spells, and one time in three a call that imports one, or that
/// lists the modules under one, open; and each test module the module
/// beside it by its bare name, and a name that a path spells.
pub(super) fn fuller(drawn: &Written, rng: &mut Rng) -> Vec<(String, Facts)> {
    let spelled = spelled(&drawn.paths, &drawn.roots);
    let dotted: Vec<&String> = spelled.iter().filter(|name| name.contains('.')).collect();
    let mut files: Vec<(String, Facts)> = drawn.paths.iter().cloned().zip(drawn.facts()).collect();
    for path in BESIDE {
        if !drawn.paths.iter().any(|held| held == path) {
            files.push((path.to_owned(), calling(Vec::new())));
        }
    }
    for (path, facts) in &mut files {
        let name = path.rsplit('/').next().unwrap_or_default();
        if name.starts_with("test_") {
            facts.imports.push(importing("helpers", 900));
            facts
                .imports
                .extend(rng.choice(&spelled).map(|module| importing(module, 901)));
        }
        if rng.bool()
            && let Some(text) = rng.choice(&dotted)
        {
            facts.strings.push(Literal {
                text: (*text).clone(),
                place: at(902),
                within: None,
            });
        }
        if rng.usize(0..4) == 0
            && let Some(module) = rng.choice(&spelled)
        {
            facts.pragmas.push(Pragma {
                tool: "ordy".to_owned(),
                verb: "loads".to_owned(),
                arguments: vec![module.clone()],
                place: at(904),
            });
            facts.pragmas_within.push(None);
        }
        let (callee, value) = match (rng.usize(0..6), rng.choice(&spelled)) {
            (0, Some(module)) => (Callee::ImportModule, Values::Known(vec![module.clone()])),
            (1, Some(module)) => (
                Callee::IterModules,
                Values::Open {
                    prefix: format!("{module}."),
                    suffix: String::new(),
                },
            ),
            _ => continue,
        };
        facts.calls.push(Call {
            callee,
            called: None,
            start: None,
            value,
            place: at(903),
            last: at(903).line,
            within: None,
        });
    }
    files
}

/// Relinking some files of a codebase gives each what linking the whole codebase gives it, from the facts of the files that it asked for.
///
/// Scenario: 400 codebases are drawn from the seeds 0 to 399, the even seeds by `written`, under given roots, and the odd ones by `in_projects`, under the roots of several projects, with packages that extend their path and names made by `__getattr__` among them; each gains two conftests, two test modules and a module beside one, and strings, declarations, calls and imports drawn from the seed, and is linked whole. Of each, one to three files drawn from the seed are relinked, first with their own facts alone and then with the facts of each file that a round wanted, every other file given facts that say nothing and each file that binds `__path__` said to.
///
/// Expected behavior:
/// - every relinking comes to a round that wants no file, each round before it wanting a file not yet read;
/// - each file relinked has the edges, each with its target, certainty, hop word, label and line, the edges into external packages, each with its package's name, hop word and line, the missing imports, each with its line and how it fails, and the module name that the whole codebase linked gives it;
/// - the draws relink at least 350 files with an edge to another file and at least 80 files in more than one round, and read the facts of fewer than a third of the files that the codebases hold;
/// - the files relinked hold edges of a string, of a call that lists modules, of a declaration, of a conftest and through a basedir, each in at least 20 files.
#[test]
fn relinking_some_files_gives_each_what_linking_the_whole_codebase_gives_it() {
    let (mut with_edges, mut in_rounds, mut read, mut held) = (0_usize, 0_usize, 0_usize, 0_usize);
    let mut labels: BTreeMap<String, usize> = BTreeMap::new();
    for seed in 0..400 {
        let mut rng = Rng::with_seed(seed);
        let drawn = if seed % 2 == 0 {
            written(&mut rng)
        } else {
            in_projects(&mut rng)
        };
        let fuller = fuller(&drawn, &mut rng);
        let files: Vec<(&str, Kind, &Facts)> = fuller
            .iter()
            .map(|(path, facts)| (path.as_str(), Written::kind(path), facts))
            .collect();
        let found = drawn.found_to_link();
        let written = files.iter().map(|(path, kind, facts)| ordy_graph::Written {
            path,
            kind: *kind,
            facts,
        });
        let codebase = Codebase {
            files: written.collect(),
            found: &found,
            lazy: drawn.lazy,
        };
        let built = link(&codebase).unwrap();
        let calls = built.unresolved_calls();
        let snapshot = built.freeze().unwrap();
        let whole: Graph<'_, Head> = Graph::of(&snapshot);
        let count = rng.usize(1..=3);
        let mut linked = BTreeSet::new();
        while linked.len() < count {
            linked.insert(files.get(rng.usize(..files.len())).unwrap().0);
        }

        let relinking = relinked(&files, &found, drawn.lazy, &linked);

        let relinking = relinking.unwrap_or_else(|why| panic!("seed {seed}: {why}"));
        for path in &linked {
            let expected = rows(&whole, &calls, path);
            assert_eq!(
                relinking.rows.get(*path),
                Some(&expected),
                "seed {seed}: the edges of `{path}`: {drawn:?}"
            );
            with_edges += usize::from(!expected.edges.is_empty());
            let labelled: BTreeSet<&String> = expected.edges.iter().map(|edge| &edge.3).collect();
            for label in labelled {
                *labels.entry(label.clone()).or_default() += 1;
            }
        }
        in_rounds += usize::from(relinking.rounds > 1) * linked.len();
        read += relinking.read;
        held += files.len();
    }
    assert!(
        with_edges >= 350,
        "files relinked with an edge: {with_edges}"
    );
    assert!(
        in_rounds >= 80,
        "files relinked in more than one round: {in_rounds}"
    );
    assert!(read * 3 < held, "files read {read} of {held}");
    for label in [STRING, DISCOVERY, DECLARED, CONFTEST, BASEDIR] {
        let count = labels.get(label).copied().unwrap_or_default();
        assert!(
            count >= 20,
            "files relinked with a `{label}` edge: {count} of {labels:?}"
        );
    }
}

/// A file relinked whose facts are not read is wanted, and nothing is linked.
///
/// Scenario: 100 codebases are drawn from the seeds 0 to 99 by `written`; each is relinked with every one of its files linked and no file's facts read.
///
/// Expected behavior:
/// - each relinking wants every file of its codebase, and links nothing.
#[test]
fn a_file_relinked_whose_facts_are_not_read_is_wanted_and_nothing_is_linked() {
    for seed in 0..100 {
        let mut rng = Rng::with_seed(seed);
        let drawn = written(&mut rng);
        let found = drawn.found_to_link();
        let paths: Vec<&str> = drawn.paths.iter().map(String::as_str).collect();
        let relinking = Relinking::of(
            paths
                .iter()
                .map(|path| (*path, Written::kind(path)))
                .collect(),
            &found,
            drawn.lazy,
            &|_| false,
        )
        .unwrap();
        let linked: BTreeSet<&str> = paths.iter().copied().collect();

        let relinked = relinking.relink(&linked, &|_| None, (&|_| false, &Declaring::default()));

        let wanted: BTreeSet<String> = drawn.paths.iter().cloned().collect();
        assert!(
            matches!(&relinked, Relinked::Wants(paths) if *paths == wanted),
            "seed {seed}: {relinked:?}"
        );
    }
}
