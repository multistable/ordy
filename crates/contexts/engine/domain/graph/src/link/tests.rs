// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking by hand: `hop.rs` holds the hop word of each place where a statement stands; `lazy.rs` a file's list of lazy modules and a run's lazy mode; `counted.rs` holds the lookups to asking few questions of the order and to reading little; `names.rs` the module names, and what the dotted names give under several roots and to several projects; `kinds.rs` a regular package, a namespace package and its portions under roots that are given; `projects.rs` and `shared.rs` the allowed orders and the names that several files bear where projects give the roots; `portions.rs` and `bounds.rs` a namespace package's portions and a part that a package lacks; `statements.rs` what each form of statement names, and `statements/fails.rs` how each missing import fails; `possible.rs` the one edge that is possible; `lines.rs` the line that each edge and each missing import keeps. This file holds what they share: facts written out, and a codebase linked, frozen and read.

use std::num::NonZeroU32;

use facts::{
    ContentId, Defined, Definition, Enclosure, Extractor, Facts, Header, Import, Imported, Origin,
    ParseStatus, Place, Within,
};

use super::{Codebase, LazyMode, TOP, Twice, Written, link};
use crate::Found;
use crate::{Certainty, Graph, Head, Kind, Loads, Snapshot};

mod admits;
mod any_order;
mod bounds;
mod counted;
mod each_order;
mod given;

/// Returns the roots `roots` as they are found where they are given, in
/// the order given.
fn given(roots: &[&str]) -> Found {
    Found::Given(roots.iter().map(|root| (*root).to_owned()).collect())
}
mod hop;
mod lazy;
mod lines;
mod names;
mod portions;
mod possible;
mod projects;
mod shared;
mod statements;

/// The place of every statement that a test gives no line of its own: the
/// first line, at its first column.
const PLACE: Place = Place {
    line: NonZeroU32::MIN,
    column: NonZeroU32::MIN,
};

/// An import or a definition as a test writes it out: the item, and the
/// bodies and the guards that its statement stands in, from the outside
/// in. `says` puts them among its file's enclosures.
#[derive(Clone, Debug)]
struct Placed<T> {
    /// The import or the definition.
    item: T,
    /// What its statement stands in, from the outside in.
    within: Vec<Within>,
}

/// Returns an import of `imported` that stands at the top level.
fn imports(imported: Imported) -> Placed<Import> {
    let item = Import {
        imported,
        place: PLACE,
        within: None,
        lazy: false,
        used_while_loading: None,
    };
    Placed {
        item,
        within: Vec::new(),
    }
}

/// Returns `import a.b.c`, for the module `module`.
fn module(module: &str) -> Placed<Import> {
    imports(Imported::Module {
        module: module.to_owned(),
        alias: None,
    })
}

/// Returns the origin that `module` writes: a name from the top, or, where
/// it opens with dots, that many dots and the name after them, if any.
fn origin(module: &str) -> Origin {
    let name = module.trim_start_matches('.');
    let dots = u32::try_from(module.len() - name.len()).unwrap();
    match NonZeroU32::new(dots) {
        None => Origin::Absolute {
            module: name.to_owned(),
        },
        Some(level) => Origin::Relative {
            level,
            module: (!name.is_empty()).then(|| name.to_owned()),
        },
    }
}

/// Returns `from a.b import c`, or `from ..a import c`, for `module` as
/// it is written and the name `name`.
fn from(module: &str, name: &str) -> Placed<Import> {
    imports(Imported::Name {
        origin: origin(module),
        name: name.to_owned(),
        alias: None,
    })
}

/// Returns `from a.b import *`, for `module` as it is written.
fn star(module: &str) -> Placed<Import> {
    imports(Imported::Star {
        origin: origin(module),
    })
}

/// Returns `import` standing in `within`, from the outside in.
fn standing(mut import: Placed<Import>, within: &[Within]) -> Placed<Import> {
    import.within = within.to_vec();
    import
}

/// Returns `placed`, an import or a definition, with its statement on the
/// line `line` of its file.
fn on_line<T: Lined>(mut placed: Placed<T>, line: u32) -> Placed<T> {
    placed.item.put_on(NonZeroU32::new(line).unwrap());
    placed
}

/// An item of a file's facts that a test puts on a line.
trait Lined {
    /// Puts the item's statement on `line`.
    fn put_on(&mut self, line: NonZeroU32);
}

impl Lined for Import {
    fn put_on(&mut self, line: NonZeroU32) {
        self.place.line = line;
    }
}

impl Lined for Definition {
    fn put_on(&mut self, line: NonZeroU32) {
        self.place.line = line;
    }
}

/// Returns a definition of `name` by an assignment that stands in
/// `within`, from the outside in, on the line below the first, where
/// the imports of a file stand unless a test puts them elsewhere.
fn defines(name: &str, within: &[Within]) -> Placed<Definition> {
    let item = Definition {
        defined: Defined::Assignment,
        name: name.to_owned(),
        place: Place {
            line: PLACE.line.saturating_add(1),
            ..PLACE
        },
        within: None,
    };
    Placed {
        item,
        within: within.to_vec(),
    }
}

/// Returns the innermost of `chain` as its index among `enclosures`, to
/// which each body and guard of the chain is added once, after the one
/// that it stands in; none for a chain of nothing.
fn enclosed(enclosures: &mut Vec<Enclosure>, chain: &[Within]) -> Option<u32> {
    let mut inside = None;
    for within in chain {
        let enclosure = Enclosure {
            within: within.clone(),
            inside,
        };
        let held = enclosures.iter().position(|held| *held == enclosure);
        let at = held.unwrap_or_else(|| {
            enclosures.push(enclosure);
            enclosures.len() - 1
        });
        inside = Some(u32::try_from(at).unwrap());
    }
    inside
}

/// Returns the facts of a file that holds `imports` and `definitions`,
/// with one table of what they stand in.
fn says(imports: Vec<Placed<Import>>, definitions: Vec<Placed<Definition>>) -> Facts {
    let mut enclosures = Vec::new();
    let imports = imports
        .into_iter()
        .map(|mut placed| {
            placed.item.within = enclosed(&mut enclosures, &placed.within);
            placed.item
        })
        .collect();
    let definitions = definitions
        .into_iter()
        .map(|mut placed| {
            placed.item.within = enclosed(&mut enclosures, &placed.within);
            placed.item
        })
        .collect();
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures,
        definitions,
        imports,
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

/// Returns what is found of the roots where each of `projects`, a folder,
/// states the roots beside it, one at least, in their order.
fn stated(projects: &[(&str, &[&str])]) -> Found {
    let rooted = |(folder, roots): &(&str, &[&str])| {
        let mut roots = roots.iter().map(|root| (*root).to_owned());
        let rooted = crate::Rooted::Stated {
            root: roots.next().unwrap_or_default(),
            more: roots.collect(),
            dropped: Vec::new(),
        };
        ((*folder).to_owned(), rooted)
    };
    Found::Projects(projects.iter().map(rooted).collect())
}

/// The edge that a statement at the top level gives to `to`, as certain,
/// by the label `label`.
fn sure<'given>(to: &'given str, label: &'given str) -> Loaded<'given> {
    (to, Certainty::Certain, Loads::AtImport, label)
}

/// The edge that a statement at the top level gives to `to`, as possible,
/// by the label `label`.
fn may<'given>(to: &'given str, label: &'given str) -> Loaded<'given> {
    (to, Certainty::Possible, Loads::AtImport, label)
}

/// An edge as `loaded` gives it: the path that it goes to, its certainty,
/// its hop word and its label.
type Loaded<'given> = (&'given str, Certainty, Loads, &'given str);

/// Returns the names of the missing imports of the file at `path` in
/// `graph`, in the graph's order.
fn lacks<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> Vec<&'bytes str> {
    let file = graph.file(path).unwrap();
    graph.missing_from(file).map(|import| import.name).collect()
}

/// Returns the names of the external packages of `graph`, in its order.
fn outside<'bytes>(graph: &Graph<'bytes, Head>) -> Vec<&'bytes str> {
    let named = |id| graph.external_name(id);
    graph.externals().filter_map(named).collect()
}

/// Returns the snapshot of the codebase of `files`, each a path and its
/// facts, every one a source file, under the roots `roots`, given.
fn linked(files: &[(&str, Facts)], roots: &[&str]) -> Snapshot {
    linked_under(files, roots, LazyMode::Normal)
}

/// Returns the snapshot of the codebase of `files` under `roots`, whose
/// runs are of the lazy mode `lazy`.
fn linked_under(files: &[(&str, Facts)], roots: &[&str], lazy: LazyMode) -> Snapshot {
    let found = given(roots);
    let codebase = Codebase {
        files: files
            .iter()
            .map(|(path, facts)| Written {
                path,
                kind: Kind::Source,
                facts,
            })
            .collect(),
        found: &found,
        lazy,
    };
    link(&codebase).unwrap().freeze().unwrap()
}

/// Returns what `link` gives for the codebase of `files`, each a path and
/// its facts, every one a source file, with `found` of its roots.
fn built(files: &[(&str, Facts)], found: &Found) -> crate::Builder {
    let written = |(path, facts)| Written {
        path,
        kind: Kind::Source,
        facts,
    };
    let codebase = Codebase {
        files: files
            .iter()
            .map(|(path, facts)| written((*path, facts)))
            .collect(),
        found,
        lazy: LazyMode::Normal,
    };
    link(&codebase).unwrap()
}

/// Returns the edges that go from the file at `path` in `graph`, each as
/// the path that it goes to, its certainty, its hop word and its label,
/// by the path, then the label, then the hop word: the order that these
/// tests write them in, whatever order the graph reads them in.
fn loaded<'bytes>(
    graph: &Graph<'bytes, Head>,
    path: &str,
) -> Vec<(&'bytes str, Certainty, Loads, &'bytes str)> {
    let file = graph.file(path).unwrap();
    let mut edges: Vec<_> = graph
        .edges_from(file)
        .map(|edge| {
            (
                graph.path(edge.to).unwrap(),
                edge.certainty,
                edge.loads,
                graph.label(edge.mechanism).unwrap(),
            )
        })
        .collect();
    edges.sort_unstable_by_key(|(to, _, loads, label)| (*to, *label, *loads));
    edges
}

/// Returns the edges that go from the file at `path` of the codebase of
/// `files`, of whose roots `found` is found, each as the path that it
/// goes to, how sure it is and its label.
fn said_of(files: &[(&str, Facts)], found: &Found, path: &str) -> Vec<String> {
    let snapshot = built(files, found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let edges = loaded(&graph, path);
    let said = edges
        .iter()
        .map(|edge| format!("{} {:?} {}", edge.0, edge.1, edge.3));
    said.collect()
}

/// A path given twice, of one kind and with the same facts, is one file, and one given with another kind or other facts is refused.
///
/// Scenario: a codebase under the top holds `first.py`, `second.py` and `m.py`, and gives `app.py` twice. The members are 5 codebases: both `app.py` a source file that holds `import first`, the second from facts written out again, with a package `pkg` whose module `pkg/a.py`, given twice too, holds `from . import b`; the second `app.py` holding `import second`; the second a test file with the same facts; the first pair again with `m.py` given twice too, the second time holding an import; and `z.py`, then `app.py`, each given twice with facts that differ, the pair of `z.py` first in the list.
///
/// Expected behavior:
/// - the first codebase is linked: its graph holds seven files, `app.py` loads `first.py` alone, and `pkg/a.py` loads `pkg/b.py` and, on the way, the package's file, with no missing import: the file given again is read once, as the module that it is;
/// - the second and the third are refused as `Twice`, with `app.py`, whichever of the two comes first in the list;
/// - the fourth is refused with `m.py`, and not with `app.py`, which is of one kind and says one thing;
/// - the fifth is refused with `app.py`, the first of the two in the order of the paths, and not with `z.py`, the first in the list.
#[test]
fn a_path_given_twice_is_one_file_where_both_say_the_same_and_is_refused_otherwise() {
    let (first, again, second) = (
        says(vec![module("first")], vec![]),
        says(vec![module("first")], vec![]),
        says(vec![module("second")], vec![]),
    );
    let empty = says(vec![], vec![]);
    let file = |path, facts, kind| Written { path, kind, facts };
    let top = given(&[TOP]);
    let given = |files: Vec<Written<'_>>, swapped: Option<()>| {
        let mut files = files;
        if swapped.is_some() {
            files.swap(0, 1);
        }
        let rest = ["first.py", "second.py", "m.py"];
        files.extend(rest.map(|path| file(path, &empty, Kind::Source)));
        let codebase = Codebase {
            files,
            found: &top,
            lazy: LazyMode::Normal,
        };
        link(&codebase).map(|builder| builder.freeze().unwrap())
    };
    let app = |facts, kind| file("app.py", facts, kind);
    let source = Kind::Source;

    let relative = says(vec![from(".", "b")], vec![]);
    let package = ["pkg/__init__.py", "pkg/b.py"].map(|path| file(path, &empty, source));
    let module = [0, 1].map(|_| file("pkg/a.py", &relative, source));
    let mut same = vec![app(&first, source), app(&again, source)];
    same.extend(package);
    same.extend(module);
    let one = given(same, None);
    let facts = |swapped| given(vec![app(&first, source), app(&second, source)], swapped);
    let kinds = |swapped| given(vec![app(&first, source), app(&first, Kind::Test)], swapped);
    let other = given(
        vec![
            app(&first, source),
            app(&again, source),
            file("m.py", &second, source),
        ],
        None,
    );

    let both = given(
        vec![
            file("z.py", &first, source),
            file("z.py", &second, source),
            app(&first, source),
            app(&second, source),
        ],
        None,
    );

    let snapshot = one.unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(graph.files().len(), 7);
    let loaded_by_a: Vec<&str> = loaded(&graph, "pkg/a.py")
        .into_iter()
        .map(|edge| edge.0)
        .collect();
    assert_eq!(loaded_by_a, ["pkg/__init__.py", "pkg/b.py"]);
    assert_eq!(graph.missing_count(), 0);
    let statement = (
        "first.py",
        Certainty::Certain,
        Loads::AtImport,
        super::IMPORT_STATEMENT,
    );
    assert_eq!(loaded(&graph, "app.py"), [statement]);
    let twice = |path: &str| {
        Some(Twice {
            path: path.to_owned(),
        })
    };
    for swapped in [None, Some(())] {
        assert_eq!(facts(swapped).err(), twice("app.py"));
        assert_eq!(kinds(swapped).err(), twice("app.py"));
    }
    assert_eq!(other.err(), twice("m.py"));
    assert_eq!(both.err(), twice("app.py"));
}

/// The refusal of a path given twice says what happened and what to do.
///
/// Scenario: the refusal of the path `pkg/app.py` is written as text.
///
/// Expected behavior:
/// - the text is exactly the one below, with the path in its place, and its last sentence says to give each file once.
#[test]
fn the_refusal_of_a_path_given_twice_says_what_happened_and_what_to_do() {
    let twice = Twice {
        path: "pkg/app.py".to_owned(),
    };

    assert_eq!(
        twice.to_string(),
        "The file `pkg/app.py` is given twice, of two kinds or with facts that differ. Give each file of the codebase once."
    );
}
