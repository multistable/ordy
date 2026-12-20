// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hop word of a file's declarations: that of where each stands, as an import statement on its line has it (2.73 of `docs/spec/graph.md`).

use facts::{Body, Enclosure, Guard, Import, Imported, Within};

use super::{at, edge, edges_in, edges_of, nothing, pragma};
use crate::{Certainty, Loads};

/// A declaration's edges have the hop word of where it stands, read as a statement's is: later in a function's body or in a main guard, for types only under an `if TYPE_CHECKING:`, and at import at the top level and where the facts give it no place.
///
/// Scenario: `app.py` holds `# ordy: loads(pkg.models)` on line 6 in a function's body, `# ordy: loads(pkg.plugins.a)` on line 8 under an `if TYPE_CHECKING:`, `# ordy: loads(pkg.plugins.deep.b)` on line 10 in a main guard, `# ordy: loads(other)` on line 12 at the top level, and `# ordy: loads(pkg.models)` again on line 14, which the facts' places do not reach; the edges from `app.py` are read.
///
/// Expected behavior:
/// - `pkg/models.py` and `pkg/__init__.py` have an edge later on line 6, and one at import on line 14;
/// - `pkg/plugins/a.py`, `pkg/plugins/__init__.py` and `pkg/__init__.py` have an edge for types only on line 8;
/// - `pkg/plugins/deep/b.py`, `pkg/plugins/deep/__init__.py` and `pkg/plugins/__init__.py` have an edge later on line 10, and `pkg/__init__.py` none more, since its edge later keeps line 6;
/// - `other.py` has an edge at import on line 12;
/// - each is by `declared` and certain.
#[test]
fn a_declaration_s_edges_have_the_hop_word_of_where_it_stands() {
    let mut app = nothing();
    app.enclosures = vec![
        Enclosure {
            within: Within::Body(Body::Function {
                name: "f".to_owned(),
            }),
            inside: None,
        },
        Enclosure {
            within: Within::Guard(Guard::TypeChecking),
            inside: None,
        },
        Enclosure {
            within: Within::Guard(Guard::If),
            inside: None,
        },
    ];
    app.main_guards = vec![2];
    app.pragmas = vec![
        pragma("ordy", "loads", &["pkg.models"], 6),
        pragma("ordy", "loads", &["pkg.plugins.a"], 8),
        pragma("ordy", "loads", &["pkg.plugins.deep.b"], 10),
        pragma("ordy", "loads", &["other"], 12),
        pragma("ordy", "loads", &["pkg.models"], 14),
    ];
    app.pragmas_within = vec![Some(0), Some(1), Some(2), None];

    let edges = edges_of(&app, &[], "app.py");

    let (now, later, types) = (Loads::AtImport, Loads::Later, Loads::ForTypes);
    let declared = |to, loads, line| edge(to, "declared", Certainty::Certain, loads, line);
    let expected = [
        declared("other.py", now, 12),
        declared("pkg/__init__.py", now, 14),
        declared("pkg/__init__.py", later, 6),
        declared("pkg/__init__.py", types, 8),
        declared("pkg/models.py", now, 14),
        declared("pkg/models.py", later, 6),
        declared("pkg/plugins/__init__.py", later, 10),
        declared("pkg/plugins/__init__.py", types, 8),
        declared("pkg/plugins/a.py", types, 8),
        declared("pkg/plugins/deep/__init__.py", later, 10),
        declared("pkg/plugins/deep/b.py", later, 10),
    ];
    assert_eq!(edges, expected);
}

/// An edge by a declaration has the hop word that an import statement written on the same line has, wherever the two stand.
///
/// Scenario: `app.py` holds, on lines 1 to 5, an import statement of `m1` to `m5` and, on the same line, a declaration of loads of `d1` to `d5`, each pair standing in one place: a function's body, under an `if TYPE_CHECKING:`, in a main guard, in a class's body and at the top level; the edges from `app.py` are read.
///
/// Expected behavior:
/// - on each line, the edge to `mN.py` by `import statement` and the edge to `dN.py` by `declared` have one hop word;
/// - the hop words, line by line, are later, for types only, later, at import and at import.
#[test]
fn a_declaration_s_edge_has_the_hop_word_of_an_import_on_its_line() {
    let mut app = nothing();
    let enclosure = |within| Enclosure {
        within,
        inside: None,
    };
    app.enclosures = vec![
        enclosure(Within::Body(Body::Function {
            name: "f".to_owned(),
        })),
        enclosure(Within::Guard(Guard::TypeChecking)),
        enclosure(Within::Guard(Guard::If)),
        enclosure(Within::Body(Body::Class {
            name: "C".to_owned(),
        })),
    ];
    app.main_guards = vec![2];
    let places = [Some(0), Some(1), Some(2), Some(3), None];
    for (line, within) in (1..).zip(places) {
        app.imports.push(Import {
            imported: Imported::Module {
                module: format!("m{line}"),
                alias: None,
            },
            place: at(line),
            within,
            lazy: false,
            used_while_loading: None,
        });
        let declared = format!("d{line}");
        app.pragmas
            .push(pragma("ordy", "loads", &[declared.as_str()], line));
    }
    app.pragmas_within = places.to_vec();
    let paths: Vec<String> = (1..=5)
        .flat_map(|line| [format!("m{line}.py"), format!("d{line}.py")])
        .collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();

    let edges = edges_in(&paths, &app, &[], "app.py");

    let hop = |label: &str, line| {
        let found = edges.iter().find(|edge| edge.1 == label && edge.4 == line);
        found.map(|edge| edge.3)
    };
    let imported: Vec<Option<Loads>> = (1..=5).map(|line| hop("import statement", line)).collect();
    let declared: Vec<Option<Loads>> = (1..=5).map(|line| hop("declared", line)).collect();
    let (now, later, types) = (Loads::AtImport, Loads::Later, Loads::ForTypes);
    assert_eq!(declared, imported);
    assert_eq!(
        declared,
        [Some(later), Some(types), Some(later), Some(now), Some(now)]
    );
}
