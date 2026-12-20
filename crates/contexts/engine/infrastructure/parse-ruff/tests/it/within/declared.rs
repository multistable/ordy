// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a directive of a comment stands: where the innermost statement
//! whose lines hold its line stands, and at the top level where no statement
//! holds it. A statement's lines run from its first to the line of its last
//! token, a `def` or a `class` from its first decorator, and a compound
//! statement with its bodies. Each expected place is read off the source by
//! Python's own block structure, as an import's is.

use facts::{Clause, Facts, Guard, Within};

use crate::given::{around, class, function, guard, method, read, tried};

/// Each place of an import that the hop word of `docs/spec/graph.md` 2.6
/// tells apart, as a file whose last statement is `import a` there with a
/// directive on its line: the source, what the import stands in, from the
/// outside in, and whether that is a main guard's body.
const PLACES: [(&str, &[&str], bool); 22] = [
    ("import a  # ordy: loads(x)\n", &[], false),
    (
        "class C:\n    import a  # ordy: loads(x)\n",
        &["class C"],
        false,
    ),
    (
        "def f():\n    import a  # ordy: loads(x)\n",
        &["function f"],
        false,
    ),
    (
        "async def f():\n    import a  # ordy: loads(x)\n",
        &["function f"],
        false,
    ),
    (
        "class C:\n    def m(self):\n        import a  # ordy: loads(x)\n",
        &["class C", "method m"],
        false,
    ),
    (
        "def f():\n    def g():\n        import a  # ordy: loads(x)\n",
        &["function f", "function g"],
        false,
    ),
    (
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import a  # ordy: loads(x)\n",
        &["types"],
        false,
    ),
    (
        "import typing\nif typing.TYPE_CHECKING:\n    def f():\n        import a  # ordy: loads(x)\n",
        &["types", "function f"],
        false,
    ),
    (
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    pass\nelse:\n    import a  # ordy: loads(x)\n",
        &["if"],
        false,
    ),
    (
        "if __name__ == \"__main__\":\n    import a  # ordy: loads(x)\n",
        &["if"],
        true,
    ),
    (
        "if __name__ == \"__main__\":\n    pass\nelse:\n    import a  # ordy: loads(x)\n",
        &["if"],
        false,
    ),
    ("if flag:\n    import a  # ordy: loads(x)\n", &["if"], false),
    (
        "try:\n    import a  # ordy: loads(x)\nexcept ImportError:\n    pass\n",
        &["try"],
        false,
    ),
    (
        "try:\n    pass\nexcept ImportError:\n    import a  # ordy: loads(x)\n",
        &["except"],
        false,
    ),
    (
        "try:\n    pass\nexcept ImportError:\n    pass\nelse:\n    import a  # ordy: loads(x)\n",
        &["else"],
        false,
    ),
    (
        "try:\n    pass\nfinally:\n    import a  # ordy: loads(x)\n",
        &["finally"],
        false,
    ),
    (
        "with ctx:\n    import a  # ordy: loads(x)\n",
        &["with"],
        false,
    ),
    (
        "for k in ks:\n    import a  # ordy: loads(x)\n",
        &["for"],
        false,
    ),
    (
        "while w:\n    import a  # ordy: loads(x)\n",
        &["while"],
        false,
    ),
    (
        "match m:\n    case 1:\n        import a  # ordy: loads(x)\n",
        &["match"],
        false,
    ),
    ("from a import (\n    b,  # ordy: loads(x)\n)\n", &[], false),
    (
        "def f():\n    from a import (\n        b,  # ordy: loads(x)\n    )\n",
        &["function f"],
        false,
    ),
];

/// Returns what `word`, as [`PLACES`] writes it, names.
fn named(word: &str) -> Within {
    match word.split_once(' ') {
        Some(("class", name)) => class(name),
        Some(("function", name)) => function(name),
        Some(("method", name)) => method(name),
        _ => match word {
            "types" => guard(Guard::TypeChecking),
            "if" => guard(Guard::If),
            "try" => tried(Clause::Try { finally: false }),
            "except" => tried(Clause::Except { finally: false }),
            "else" => tried(Clause::Else { finally: false }),
            "finally" => tried(Clause::Finally),
            "with" => guard(Guard::With),
            "for" => guard(Guard::For),
            "while" => guard(Guard::While),
            "match" => guard(Guard::Match),
            _ => unreachable!("{word}"),
        },
    }
}

/// Returns, for each pragma of `facts`, what it stands in, from the outside
/// in.
fn placed(facts: &Facts) -> Vec<Vec<Within>> {
    (0..facts.pragmas.len())
        .map(|index| around(facts, facts.pragma_within(index)))
        .collect()
}

/// A directive on an import statement's line stands where the import stands, at each place that the hop word tells apart.
///
/// Scenario: 22 files, each ending in `import a` or a `from a import (` whose name `b` is on a line of its own, with `# ordy: loads(x)` on the line of the import or of its name: at the top level; in a class; in a function and in an `async def`; in a method; in a function inside another; under `if TYPE_CHECKING:` and in a function under `if typing.TYPE_CHECKING:`; in the `else` of an `if TYPE_CHECKING:`; in a main guard and in its `else`; under an `if`; in a `try`'s body, its `except`, its `else` and its `finally`; under a `with`, a `for`, a `while` and a `case`; and the `from` at the top level and in a function.
///
/// Expected behavior:
/// - in each file, the directive stands in the enclosure that the import stands in, by the same index;
/// - that is, from the outside in, what each file is written for: nothing at the top level, a class's or a function's body, a method's, two functions', the guard for types alone or around a function, an `if`, a `try`'s clause, a `with`, a `for`, a `while` or a `match`;
/// - the directive in the main guard stands in a main guard, and the one in its `else` does not.
#[test]
fn a_directive_on_an_import_s_line_stands_where_the_import_stands() {
    for (source, expected, main) in PLACES {
        let facts = read(source);
        let import = facts.imports.last().unwrap();
        let within = facts.pragma_within(0);

        assert_eq!(facts.pragmas.len(), 1, "{source}");
        assert_eq!(within, import.within, "{source}");
        let expected: Vec<Within> = expected.iter().map(|word| named(word)).collect();
        assert_eq!(around(&facts, within), expected, "{source}");
        assert_eq!(facts.in_main_guard(within), main, "{source}");
    }
}

/// A directive stands where the innermost statement whose lines hold its line stands, and at the top level where no statement holds it.
///
/// Scenario: a file whose `def run` calls `subprocess.run(` over five lines, with `# ordy: loads(a)` on the `],` that closes its list, then holds `# ordy: loads(b)` on a line of its own before its `return`; a decorated `def f` whose parameters run over three lines, with `# ordy: loads(c)` on the decorator's line, `# ordy: loads(d)` beside a parameter and `# ordy: loads(e)` on the `):` line; a class `C` whose `def m` has `# ordy: loads(g)` on its own line; an `if` whose `elif` line holds `# ordy: loads(h)` and whose `elif` body imports `z` beside `# ordy: loads(i)`; and `# ordy: loads(j)` on the last line, which no statement holds.
///
/// Expected behavior:
/// - `a` stands in the function `run`: its line is one of the call's;
/// - `b`, on a line of its own in `run`'s body, stands where `run` stands, at the top level;
/// - `c`, `d` and `e` stand where `f` stands, at the top level: a `def`'s lines start at its first decorator and run through its parameters;
/// - `g` stands in the class `C`, where `m` stands;
/// - `h` stands where the `if` stands, at the top level, and `i` under the `if`;
/// - `j` stands at the top level, with no enclosure.
#[test]
fn a_directive_stands_where_the_innermost_statement_that_holds_its_line_stands() {
    let source = "import subprocess\ndef run():\n    subprocess.run(\n        [\n            \"x\",\n        ],  # ordy: loads(a)\n    )\n    # ordy: loads(b)\n    return 1\n@decorate  # ordy: loads(c)\ndef f(\n    x,  # ordy: loads(d)\n):  # ordy: loads(e)\n    pass\nclass C:\n    def m(self):  # ordy: loads(g)\n        pass\nif flag:\n    pass\nelif other:  # ordy: loads(h)\n    import z  # ordy: loads(i)\n# ordy: loads(j)\n";

    let facts = read(source);

    let top = Vec::new;
    assert_eq!(
        placed(&facts),
        [
            vec![function("run")],
            top(),
            top(),
            top(),
            top(),
            vec![class("C")],
            top(),
            vec![guard(Guard::If)],
            top(),
        ]
    );
    assert_eq!(facts.pragma_within(8), None);
}
