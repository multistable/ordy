// SPDX-License-Identifier: MIT OR Apache-2.0
//! The attribute chains written on a name that an import of the file binds,
//! anywhere in the file, once for each text in each innermost enclosure.

use facts::{Place, Within};

use crate::given::{around, at, function, read};

/// One chain as the test states it: its text, where it is first written,
/// and what it stands in, from the outside in.
type Stated = (String, Place, Vec<Within>);

/// Returns the chain `text`, first written at `line` and `column`, in
/// `within`.
fn chain(text: &str, line: u32, column: u32, within: Vec<Within>) -> Stated {
    (text.to_owned(), at(line, column), within)
}

/// Returns each chain of the file whose text is `source`, as the test states
/// one.
fn chains(source: &str) -> Vec<Stated> {
    let facts = read(source);
    facts
        .chains
        .iter()
        .map(|each| (each.text.clone(), each.place, around(&facts, each.within)))
        .collect()
}

/// A chain is the outermost run of attributes on a name that an import binds, in any context.
///
/// Scenario: a file that runs `import os.path`, which binds `os`; `import a.b as c`, which binds `c`; `from x import y`, which binds `y`; and `from z import *`, which binds no name that the text spells. Then `os.path.join(p)`; `c.d.e`; `y.k`; `self.x`, on a name that no import binds; `w.v`, on a name that the star may bring; `os.getcwd().upper`, a run broken by a call; `os.environ["A"].lower`, broken by an item; `os` alone; `os.sep = "/"`, assigned; and `del y.k2`, deleted.
///
/// Expected behavior:
/// - the chains are exactly `os.path.join`, `c.d.e`, `y.k`, `os.getcwd`, `os.environ`, `os.sep` and `y.k2`, each at its first character;
/// - a run broken by a call or an item keeps the chain that it stands on, and not what follows;
/// - neither a name alone, nor a chain on a name that no import binds by name, is kept.
#[test]
fn a_chain_is_the_outermost_run_of_attributes_on_a_name_that_an_import_binds() {
    let source = "import os.path\nimport a.b as c\nfrom x import y\nfrom z import *\nos.path.join(p)\nc.d.e\ny.k\nself.x\nw.v\nos.getcwd().upper\nos.environ[\"A\"].lower\nos\nos.sep = \"/\"\ndel y.k2\n";

    let found = chains(source);

    assert_eq!(
        found,
        [
            chain("os.path.join", 5, 1, vec![]),
            chain("c.d.e", 6, 1, vec![]),
            chain("y.k", 7, 1, vec![]),
            chain("os.getcwd", 10, 1, vec![]),
            chain("os.environ", 11, 1, vec![]),
            chain("os.sep", 13, 1, vec![]),
            chain("y.k2", 14, 5, vec![]),
        ]
    );
}

/// An import binds its name for every chain of the file, wherever the import stands and the chain is written, and a chain is kept once in each innermost enclosure.
///
/// Scenario: a function `f` returns `late.thing`; a method imports `inner as alias`; at the top, `inner.x`, `alias.y`, then `late.thing` twice; and `import late` last.
///
/// Expected behavior:
/// - `late.thing` is kept in the body of `f` and once at the top, at its first place there, though its import is written after both;
/// - `alias.y` is kept, as the import inside the method binds `alias`;
/// - `inner.x` is not kept: the import binds `alias`, and not `inner`.
#[test]
fn an_import_binds_its_name_for_every_chain_of_the_file_wherever_it_stands() {
    let source = "def f():\n    return late.thing\nclass C:\n    def g(self):\n        import inner as alias\ninner.x\nalias.y\nlate.thing\nlate.thing\nimport late\n";

    let found = chains(source);

    assert_eq!(
        found,
        [
            chain("late.thing", 2, 12, vec![function("f")]),
            chain("alias.y", 7, 1, vec![]),
            chain("late.thing", 8, 1, vec![]),
        ]
    );
}

/// A chain written in the type of an `except` clause is kept, where the clause stands.
///
/// Scenario: a file that runs `import errs`, then a `try` whose `except (errs.Bad, errs.Worse) as caught:` names two chains.
///
/// Expected behavior:
/// - the chains are exactly `errs.Bad` and `errs.Worse`, at the top, each at its first character.
#[test]
fn a_chain_in_the_type_of_an_except_clause_is_kept() {
    let source =
        "import errs\ntry:\n    pass\nexcept (errs.Bad, errs.Worse) as caught:\n    pass\n";

    let found = chains(source);

    assert_eq!(
        found,
        [
            chain("errs.Bad", 4, 9, vec![]),
            chain("errs.Worse", 4, 19, vec![])
        ]
    );
}

/// A chain written as the class of a class pattern is kept, where the `match` stands.
///
/// Scenario: a file that runs `import pkg.mod`, which binds `pkg`, then a `match` with `case pkg.mod.C():`.
///
/// Expected behavior:
/// - the one chain is `pkg.mod.C`, at the top, at its first character.
#[test]
fn a_chain_written_as_the_class_of_a_class_pattern_is_kept() {
    let source = "import pkg.mod\nmatch x:\n    case pkg.mod.C():\n        pass\n";

    let found = chains(source);

    assert_eq!(found, [chain("pkg.mod.C", 3, 10, vec![])]);
}
