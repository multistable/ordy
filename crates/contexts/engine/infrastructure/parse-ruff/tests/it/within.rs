// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bodies and the guards that a statement stands in, from the outside
//! in. Each expected list is read off the source by Python's own block
//! structure: a body for each `class` and `def` around the statement, and a
//! guard for each branch, clause and loop. `within/guarded.rs` holds the
//! main guards, `within/declared.rs` where a directive of a comment
//! stands, and `within/aliased.rs` the guard for types only where a module
//! that gives `TYPE_CHECKING` is bound under another name, and the test
//! that is none where a scope binds its name to anything else as well.

use facts::{Clause, Guard, Within};

use crate::given::{class, function, guard, method, read, stands, tried};

mod aliased;
mod declared;
mod guarded;

/// Returns `name` with what an import of it stands in.
fn within(name: &str, within: Vec<Within>) -> (String, Vec<Within>) {
    (name.to_owned(), within)
}

/// An import stands in each body around it, from the outside in, and a `def` in a class is a method.
///
/// Scenario: a file imports `a` at its top; `b` in a class `C`; `c` in `C`'s `def m`; `d` in a `def inner` inside `m`; `e` in a class `Local` inside `m`; `f` in `Local`'s `def n`; `g` in a `def f` at the top; `h` in a class `K` inside `f`; and `i` in an `async def g`.
///
/// Expected behavior:
/// - `a` stands in nothing;
/// - `b` in the class `C`; `c` in `C` and the method `m`; `d` in `C`, `m` and the function `inner`, whose nearest body is no class; `e` in `C`, `m` and the class `Local`; `f` in `C`, `m`, `Local` and the method `n`;
/// - `g` in the function `f`; `h` in `f` and the class `K`; `i` in the function `g`.
#[test]
fn an_import_stands_in_each_body_around_it_from_the_outside_in() {
    let source = "import a\nclass C:\n    import b\n    def m(self):\n        import c\n        def inner():\n            import d\n        class Local:\n            import e\n            def n(self):\n                import f\ndef f():\n    import g\n    class K:\n        import h\nasync def g():\n    import i\n";

    let facts = read(source);

    assert_eq!(
        stands(&facts),
        [
            within("a", vec![]),
            within("b", vec![class("C")]),
            within("c", vec![class("C"), method("m")]),
            within("d", vec![class("C"), method("m"), function("inner")]),
            within("e", vec![class("C"), method("m"), class("Local")]),
            within(
                "f",
                vec![class("C"), method("m"), class("Local"), method("n")]
            ),
            within("g", vec![function("f")]),
            within("h", vec![function("f"), class("K")]),
            within("i", vec![function("g")]),
        ]
    );
}

/// A `def` whose nearest body is a class's is a method, with guards between them or without.
///
/// Scenario: a class `C` holds an `if`, whose branch holds a `def m`, whose body imports `a`; and a `def f` at the top holds an `if` whose branch holds a `def g` that imports `b`.
///
/// Expected behavior:
/// - `a` stands in the class `C`, an `if` and the method `m`;
/// - `b` stands in the function `f`, an `if` and the function `g`.
#[test]
fn a_def_whose_nearest_body_is_a_class_s_is_a_method_through_guards() {
    let source = "class C:\n    if x:\n        def m(self):\n            import a\ndef f():\n    if x:\n        def g():\n            import b\n";

    let facts = read(source);

    assert_eq!(
        stands(&facts),
        [
            within("a", vec![class("C"), guard(Guard::If), method("m")]),
            within("b", vec![function("f"), guard(Guard::If), function("g")]),
        ]
    );
}

/// Each block that guards a statement is named: `if`, `with`, `for`, `while` and `match`, a loop's `else` as its loop.
///
/// Scenario: a file imports `a`, `b` and `c` under an `if`, its `elif` and its `else`; `d` under a `with`; `e` and `f` in the body and the `else` of a `for`; `g` and `h` in the body and the `else` of a `while`; `i` and `j` in two `case` blocks of a `match`; and, in an `async def w`, `k` under an `async with` and `l` under an `async for`.
///
/// Expected behavior:
/// - `a`, `b` and `c` each stand in an `if`; `d` in a `with`; `e` and `f` in a `for`; `g` and `h` in a `while`; `i` and `j` in a `match`;
/// - `k` stands in the function `w` and a `with`, and `l` in `w` and a `for`.
#[test]
fn each_block_that_guards_a_statement_is_named() {
    let source = "if x:\n    import a\nelif y:\n    import b\nelse:\n    import c\nwith x:\n    import d\nfor x in y:\n    import e\nelse:\n    import f\nwhile x:\n    import g\nelse:\n    import h\nmatch x:\n    case 1:\n        import i\n    case _:\n        import j\nasync def w():\n    async with x:\n        import k\n    async for x in y:\n        import l\n";

    let facts = read(source);

    assert_eq!(
        stands(&facts),
        [
            within("a", vec![guard(Guard::If)]),
            within("b", vec![guard(Guard::If)]),
            within("c", vec![guard(Guard::If)]),
            within("d", vec![guard(Guard::With)]),
            within("e", vec![guard(Guard::For)]),
            within("f", vec![guard(Guard::For)]),
            within("g", vec![guard(Guard::While)]),
            within("h", vec![guard(Guard::While)]),
            within("i", vec![guard(Guard::Match)]),
            within("j", vec![guard(Guard::Match)]),
            within("k", vec![function("w"), guard(Guard::With)]),
            within("l", vec![function("w"), guard(Guard::For)]),
        ]
    );
}

/// Each clause of a `try` statement is named, with whether its statement has a `finally`.
///
/// Scenario: the members are four files. The first imports `a`, `b` and `c` in the `try`, the `except` and the `else` of a statement with no `finally`. The second imports `a`, `b`, `c` and `d` in the `try`, the `except`, the `else` and the `finally` of one statement. The third imports `a` and `b` in the `try` and the `except*` of a statement with no `finally`. The fourth imports `a` and `b` in the `try` and the `finally` of a statement with no handler.
///
/// Expected behavior:
/// - in the first, the clauses are `Try`, `Except` and `Else`, each of a statement with no `finally`;
/// - in the second, `Try`, `Except` and `Else`, each of a statement with a `finally`, and `Finally`;
/// - in the third, `Try` and `Except`, with no `finally`: `except*` is read as `except`;
/// - in the fourth, `Try` of a statement with a `finally`, and `Finally`.
#[test]
fn each_clause_of_a_try_is_named_with_whether_its_statement_has_a_finally() {
    let sources = [
        "try:\n    import a\nexcept E:\n    import b\nelse:\n    import c\n",
        "try:\n    import a\nexcept E:\n    import b\nelse:\n    import c\nfinally:\n    import d\n",
        "try:\n    import a\nexcept* E:\n    import b\n",
        "try:\n    import a\nfinally:\n    import b\n",
    ];

    let [plain, whole, starred, bare] = sources.map(|source| stands(&read(source)));

    assert_eq!(
        plain,
        [
            within("a", vec![tried(Clause::Try { finally: false })]),
            within("b", vec![tried(Clause::Except { finally: false })]),
            within("c", vec![tried(Clause::Else { finally: false })]),
        ]
    );
    assert_eq!(
        whole,
        [
            within("a", vec![tried(Clause::Try { finally: true })]),
            within("b", vec![tried(Clause::Except { finally: true })]),
            within("c", vec![tried(Clause::Else { finally: true })]),
            within("d", vec![tried(Clause::Finally)]),
        ]
    );
    assert_eq!(
        starred,
        [
            within("a", vec![tried(Clause::Try { finally: false })]),
            within("b", vec![tried(Clause::Except { finally: false })]),
        ]
    );
    assert_eq!(
        bare,
        [
            within("a", vec![tried(Clause::Try { finally: true })]),
            within("b", vec![tried(Clause::Finally)]),
        ]
    );
}

/// Guards are listed from the outside in, a clause inside another clause after it.
///
/// Scenario: a `try` with no `finally` holds, in its `try` clause, a second `try` with no `finally` that imports `a` in its own `try` clause and `b` in its `else`; then an `if` holds a `try` that imports `c`; then a `with` holds a `for` that holds a `while` that imports `d`.
///
/// Expected behavior:
/// - `a` stands in the outer `Try` and then the inner `Try`;
/// - `b` stands in the outer `Try` and then the inner `Else`, so a reader can tell that an outer clause holds that `else`;
/// - `c` stands in an `if` and then a `Try`;
/// - `d` stands in a `with`, a `for` and a `while`, in that order.
#[test]
fn guards_are_listed_from_the_outside_in() {
    let source = "try:\n    try:\n        import a\n    except E:\n        pass\n    else:\n        import b\nexcept E:\n    pass\nif x:\n    try:\n        import c\n    except E:\n        pass\nwith x:\n    for y in z:\n        while y:\n            import d\n";

    let facts = read(source);

    let outer = tried(Clause::Try { finally: false });
    assert_eq!(
        stands(&facts),
        [
            within("a", vec![outer.clone(), outer.clone()]),
            within(
                "b",
                vec![outer.clone(), tried(Clause::Else { finally: false })]
            ),
            within("c", vec![guard(Guard::If), outer]),
            within(
                "d",
                vec![guard(Guard::With), guard(Guard::For), guard(Guard::While)]
            ),
        ]
    );
}

/// The body of an `if` whose test is one of two spellings of `TYPE_CHECKING` is read for types only.
///
/// Scenario: a file imports `TYPE_CHECKING` from `typing`, then `typing` and `typing_extensions` themselves, each under its own name, and then imports a name under each of these tests, in this order: `if TYPE_CHECKING:`; `if typing.TYPE_CHECKING:`; `if typing_extensions.TYPE_CHECKING:`; `if (TYPE_CHECKING):`; then the `elif TYPE_CHECKING:` of an `if x:`; and last `if TYPE_CHECKING:` inside a function `f`. Three more files each import `TYPE_CHECKING` and then a name under `if TYPE_CHECKING:`: from `typing_extensions`, written `lazy`; and from each module, written `as TYPE_CHECKING`.
///
/// Expected behavior:
/// - the three imports that the first file opens with stand in nothing;
/// - each of its five imports at the top after them stands in one guard, `TypeChecking`: the name, and that attribute of either module;
/// - the import in the function stands in `f` and then `TypeChecking`;
/// - in each of the other files, the import under the test stands in `TypeChecking` too.
#[test]
fn the_body_of_an_if_on_a_spelling_of_type_checking_is_for_types_only() {
    let source = "from typing import TYPE_CHECKING\nimport typing\nimport typing_extensions\nif TYPE_CHECKING:\n    import a\nif typing.TYPE_CHECKING:\n    import b\nif typing_extensions.TYPE_CHECKING:\n    import c\nif (TYPE_CHECKING):\n    import e\nif x:\n    pass\nelif TYPE_CHECKING:\n    import h\ndef f():\n    if TYPE_CHECKING:\n        import i\n";
    let others = [
        "lazy from typing_extensions import TYPE_CHECKING\nif TYPE_CHECKING:\n    import a\n",
        "from typing import TYPE_CHECKING as TYPE_CHECKING\nif TYPE_CHECKING:\n    import a\n",
        "from typing_extensions import TYPE_CHECKING as TYPE_CHECKING\nif TYPE_CHECKING:\n    import a\n",
    ];

    let facts = read(source);

    let checking = || vec![guard(Guard::TypeChecking)];
    assert_eq!(
        stands(&facts),
        [
            within("TYPE_CHECKING", vec![]),
            within("typing", vec![]),
            within("typing_extensions", vec![]),
            within("a", checking()),
            within("b", checking()),
            within("c", checking()),
            within("e", checking()),
            within("h", checking()),
            within("i", vec![function("f"), guard(Guard::TypeChecking)]),
        ]
    );
    for other in others {
        assert_eq!(
            stands(&read(other)),
            [within("TYPE_CHECKING", vec![]), within("a", checking())],
            "{other:?}"
        );
    }
}

/// No other test is read as `TYPE_CHECKING`, and neither is the `else` of one that is.
///
/// Scenario: a file imports `TYPE_CHECKING` from `typing` and `typing` itself, and then imports a name under each of these, in this order: `if not TYPE_CHECKING:` and its `else`; the `else` of `if TYPE_CHECKING:`; `if TYPE_CHECKING is True:`; `if TYPE_CHECKING and x:`; `if TYPE_CHECKING or x:`; `if type_checking:`; `while TYPE_CHECKING:`; `if False:`; `if TC:` after `TC = TYPE_CHECKING`; `if typing.TYPE_CHECKING():`; and `if typing.other.TYPE_CHECKING:`.
///
/// Expected behavior:
/// - the two imports that the file opens with stand in nothing;
/// - each import after them but the one under `while` stands in one guard, an `if`: a name that an assignment gives the value is not read, nor a call, nor an attribute of anything but the module's own name;
/// - the import under `while TYPE_CHECKING:` stands in a `while`.
#[test]
fn no_other_test_is_read_as_type_checking_nor_is_its_else() {
    let source = "from typing import TYPE_CHECKING\nimport typing\nif not TYPE_CHECKING:\n    import a\nelse:\n    import b\nif TYPE_CHECKING:\n    pass\nelse:\n    import c\nif TYPE_CHECKING is True:\n    import d\nif TYPE_CHECKING and x:\n    import e\nif TYPE_CHECKING or x:\n    import f\nif type_checking:\n    import g\nwhile TYPE_CHECKING:\n    import h\nif False:\n    import i\nTC = TYPE_CHECKING\nif TC:\n    import j\nif typing.TYPE_CHECKING():\n    import l\nif typing.other.TYPE_CHECKING:\n    import m\n";

    let facts = read(source);

    let plain = || vec![guard(Guard::If)];
    assert_eq!(
        stands(&facts),
        [
            within("TYPE_CHECKING", vec![]),
            within("typing", vec![]),
            within("a", plain()),
            within("b", plain()),
            within("c", plain()),
            within("d", plain()),
            within("e", plain()),
            within("f", plain()),
            within("g", plain()),
            within("h", vec![guard(Guard::While)]),
            within("i", plain()),
            within("j", plain()),
            within("l", plain()),
            within("m", plain()),
        ]
    );
}

/// `TYPE_CHECKING` is read only as `typing` or `typing_extensions` gives it, by a statement written before the test, and no alias of the name is followed.
///
/// Scenario: the members are fifteen files that each import `a` under a test that only looks like the name: `if TYPE_CHECKING:` with no import of the name; the same after `from typing import Any`, another name of the module, after `import TYPE_CHECKING`, a module of that name, and after `from TYPE_CHECKING import TYPE_CHECKING`; `if TYPE_CHECKING.TYPE_CHECKING:` after the name's import from `typing`; `if TYPE_CHECKING:` after `from compat import TYPE_CHECKING`; after `from .typing import TYPE_CHECKING`; `if ALIAS:` after `from typing import TYPE_CHECKING as ALIAS`; `if t.TYPE_CHECKING:` after `import config as t`, another module, and after `import typing.re as t`, a module inside `typing`; `if TYPE_CHECKING:` after `import typing as TYPE_CHECKING`, which binds the name to the module, which is true; `if typing.TYPE_CHECKING:` with no import of `typing`; `if TYPE_CHECKING:` with the import of the name from `typing` written after the branch; `if TYPE_CHECKING:` after `from typing import TYPE_CHECKING as ALIAS`, which binds the alias alone; and `if typing.TYPE_CHECKING:` after `import typing as t`, which binds `t` alone.
///
/// Expected behavior:
/// - in each file, the import of `a` stands in one guard, an `if`: its statement is read as one that runs.
#[test]
fn type_checking_is_read_only_as_typing_gives_it_by_an_import_written_before() {
    let members = [
        "if TYPE_CHECKING:\n    import a\n",
        "from typing import Any\nif TYPE_CHECKING:\n    import a\n",
        "import TYPE_CHECKING\nif TYPE_CHECKING:\n    import a\n",
        "from TYPE_CHECKING import TYPE_CHECKING\nif TYPE_CHECKING:\n    import a\n",
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING.TYPE_CHECKING:\n    import a\n",
        "from compat import TYPE_CHECKING\nif TYPE_CHECKING:\n    import a\n",
        "from .typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import a\n",
        "from typing import TYPE_CHECKING as ALIAS\nif ALIAS:\n    import a\n",
        "import config as t\nif t.TYPE_CHECKING:\n    import a\n",
        "import typing.re as t\nif t.TYPE_CHECKING:\n    import a\n",
        "import typing as TYPE_CHECKING\nif TYPE_CHECKING:\n    import a\n",
        "if typing.TYPE_CHECKING:\n    import a\n",
        "if TYPE_CHECKING:\n    import a\nfrom typing import TYPE_CHECKING\n",
        "from typing import TYPE_CHECKING as ALIAS\nif TYPE_CHECKING:\n    import a\n",
        "import typing as t\nif typing.TYPE_CHECKING:\n    import a\n",
    ];

    for source in members {
        let stood: Vec<_> = stands(&read(source))
            .into_iter()
            .filter(|(name, _)| name == "a")
            .collect();
        assert_eq!(stood, [within("a", vec![guard(Guard::If)])], "{source:?}");
    }
}

/// A spelling of `TYPE_CHECKING` ends at the next statement that binds its name in the module's own scope.
///
/// Scenario: the members are twenty-eight files. Each of the first twenty-one imports `TYPE_CHECKING` from `typing`, binds the name otherwise in the module's scope, and then imports `a` under `if TYPE_CHECKING:`: by an assignment of `True`; an unpacking; an annotated assignment of `True`; `|=`; `del`; `import os as TYPE_CHECKING`; `from os import TYPE_CHECKING`; `from os import sep as TYPE_CHECKING`; a `def` and a `class` of that name; the target of a `for` and of a `with`; `:=`, alone and in a comprehension; the name of an `except` whose `try` raises; the three captures of a `case`; a `type` statement; an assignment of `True` in a function that declares the name `global`, which the module then calls; and the same in a class's body. Each of the last seven imports `typing`, or `typing_extensions`, binds that module's name otherwise, and then imports `a` under `if typing.TYPE_CHECKING:`, or under the other module's: by an assignment; `import os as typing`; `from os import typing`; a `def` of that name; an assignment of `False`; an assignment in a function that declares the name `global`, which the module then calls; and an assignment to `typing_extensions`.
///
/// Expected behavior:
/// - in each file, the import of `a` stands in one guard, an `if`: its statement is read as one that runs.
#[test]
fn a_spelling_of_type_checking_ends_at_the_next_binding_of_its_name_in_the_module() {
    let name = [
        "TYPE_CHECKING = True\n",
        "TYPE_CHECKING, x = False, 1\n",
        "TYPE_CHECKING: bool = True\n",
        "TYPE_CHECKING |= True\n",
        "del TYPE_CHECKING\n",
        "import os as TYPE_CHECKING\n",
        "from os import TYPE_CHECKING\n",
        "from os import sep as TYPE_CHECKING\n",
        "def TYPE_CHECKING():\n    pass\n",
        "class TYPE_CHECKING:\n    pass\n",
        "for TYPE_CHECKING in z:\n    pass\n",
        "with z as TYPE_CHECKING:\n    pass\n",
        "(TYPE_CHECKING := True)\n",
        "x = [(TYPE_CHECKING := True) for y in z]\n",
        "try:\n    raise E\nexcept E as TYPE_CHECKING:\n    pass\n",
        "match v:\n    case [*TYPE_CHECKING]:\n        pass\n",
        "match v:\n    case {**TYPE_CHECKING}:\n        pass\n",
        "match v:\n    case 1 as TYPE_CHECKING:\n        pass\n",
        "type TYPE_CHECKING = int\n",
        "def f():\n    global TYPE_CHECKING\n    TYPE_CHECKING = True\nf()\n",
        "class C:\n    global TYPE_CHECKING\n    TYPE_CHECKING = True\n",
    ]
    .map(|binding| {
        format!("from typing import TYPE_CHECKING\n{binding}if TYPE_CHECKING:\n    import a\n")
    });
    let module = [
        "typing = other\n",
        "import os as typing\n",
        "from os import typing\n",
        "def typing():\n    pass\n",
        "typing = False\n",
        "def f():\n    global typing\n    typing = 1\nf()\n",
    ]
    .map(|binding| format!("import typing\n{binding}if typing.TYPE_CHECKING:\n    import a\n"));
    let extensions = "import typing_extensions\ntyping_extensions = 1\nif typing_extensions.TYPE_CHECKING:\n    import a\n";

    for source in name
        .iter()
        .chain(&module)
        .map(String::as_str)
        .chain([extensions])
    {
        let stood: Vec<_> = stands(&read(source))
            .into_iter()
            .filter(|(name, _)| name == "a")
            .collect();
        assert_eq!(stood, [within("a", vec![guard(Guard::If)])], "{source:?}");
    }
}

/// A spelling of `TYPE_CHECKING` holds through what binds no name of the module's own scope, and an assignment of `False`.
///
/// Scenario: the members are sixteen files that each import `TYPE_CHECKING` from `typing`, or `typing` itself, write one or a few statements, and then import `a` under the test. After the name's import: an assignment of `False`; an annotated assignment of `False`; an annotation with no value; a comprehension whose own variable has the name; a `lambda` whose parameter has it; a star import, which is not seen; an item and a slice of the name assigned, and the name as an item of another; a parameter of a `def`, and of a method; an assignment of `True` in a function's body, and in a class's; and a function that binds the name and holds a function that declares it `nonlocal` and assigns it. After the module's import: `import typing.re`, which binds the same name; an assignment to an attribute of the module; `import typing as t`, which binds `t` alone; and a function whose `if typing.TYPE_CHECKING:` holds `import os as typing`, which binds the function's own name.
///
/// Expected behavior:
/// - in each file, the import of `a` stands in one guard, `TypeChecking`.
#[test]
fn a_spelling_of_type_checking_holds_through_what_binds_no_name_of_the_module() {
    let name = [
        "TYPE_CHECKING = False\n",
        "TYPE_CHECKING: bool = False\n",
        "TYPE_CHECKING: bool\n",
        "x = [TYPE_CHECKING for TYPE_CHECKING in z]\n",
        "f = lambda TYPE_CHECKING: 1\n",
        "from os import *\n",
        "TYPE_CHECKING[0] = 1\nTYPE_CHECKING[1:2] = []\nx[TYPE_CHECKING] = 1\n",
        "def f(TYPE_CHECKING):\n    pass\n",
        "class C:\n    def m(self, TYPE_CHECKING):\n        pass\n",
        "def f():\n    TYPE_CHECKING = True\n",
        "class C:\n    TYPE_CHECKING = True\n",
        "def f():\n    TYPE_CHECKING = 1\n    def g():\n        nonlocal TYPE_CHECKING\n        TYPE_CHECKING = True\n",
    ]
    .map(|between| {
        format!("from typing import TYPE_CHECKING\n{between}if TYPE_CHECKING:\n    import a\n")
    });
    let module = [
        "import typing.re\n",
        "typing.x = 1\n",
        "import typing as t\n",
        "def f():\n    if typing.TYPE_CHECKING:\n        import os as typing\n",
    ]
    .map(|between| format!("import typing\n{between}if typing.TYPE_CHECKING:\n    import a\n"));

    for source in name.iter().chain(&module) {
        let stood: Vec<_> = stands(&read(source))
            .into_iter()
            .filter(|(name, _)| name == "a")
            .collect();
        assert_eq!(
            stood,
            [within("a", vec![guard(Guard::TypeChecking)])],
            "{source:?}"
        );
    }
}

/// A test reads `TYPE_CHECKING` where Python looks the name up from it: its own function's or class's scope, each function around it, then the module's.
///
/// Scenario: the members are eleven files that each import `a` under a test in a function's or a class's body. Under `from typing import TYPE_CHECKING` at the top: a function whose parameter is `TYPE_CHECKING`; a function that assigns it `True` before the test; a class that assigns it `True` before the test in its own body; the same class with the test in a method; a function `f` that assigns it `True` and holds a function `g` with the test; and the same where `g` declares the name `global`. With no import at the top: a function that imports the name from `typing` before its test; a function `f` that imports `typing` and holds a function `g` with `typing.TYPE_CHECKING` as its test; and, at the top, `if typing.TYPE_CHECKING:` after a function that imports `typing` in its own body; and a function `f` that imports the name from `typing` and holds a function `g` that declares it `global`, with the test. And a function that declares the name `global` and imports it from `typing`, which the module calls before `if TYPE_CHECKING:` at the top. Each function that holds `g` calls it.
///
/// Expected behavior:
/// - the parameter, the function's own assignment, the class's own assignment before a test in its body, and `f`'s own assignment around `g` make the test an `if`: `a` stands in the function or the class and an `if`;
/// - in the method, which reads the module's name and not the class's, `a` stands in the class, the method and `TypeChecking`;
/// - where `g` declares the name `global`, its test reads the module's name: `a` stands in `f`, `g` and `TypeChecking` under the import at the top, and in `f`, `g` and an `if` where only `f` imports it;
/// - a function's own import makes its test, and a test in a function inside it, `TypeChecking`, and leaves the module's test an `if`;
/// - an import in a function that declares the name `global` makes the module's test `TypeChecking`.
#[test]
fn a_test_reads_type_checking_where_python_looks_the_name_up() {
    let spelled = "from typing import TYPE_CHECKING\n";
    let members = [
        (format!("{spelled}def f(TYPE_CHECKING):\n    if TYPE_CHECKING:\n        import a\n"), vec![function("f"), guard(Guard::If)]),
        (format!("{spelled}def f():\n    TYPE_CHECKING = True\n    if TYPE_CHECKING:\n        import a\n"), vec![function("f"), guard(Guard::If)]),
        (format!("{spelled}class C:\n    TYPE_CHECKING = True\n    if TYPE_CHECKING:\n        import a\n"), vec![class("C"), guard(Guard::If)]),
        (format!("{spelled}class C:\n    TYPE_CHECKING = True\n    def m(self):\n        if TYPE_CHECKING:\n            import a\n"), vec![class("C"), method("m"), guard(Guard::TypeChecking)]),
        (format!("{spelled}def f():\n    TYPE_CHECKING = True\n    def g():\n        if TYPE_CHECKING:\n            import a\n    g()\n"), vec![function("f"), function("g"), guard(Guard::If)]),
        (format!("{spelled}def f():\n    TYPE_CHECKING = True\n    def g():\n        global TYPE_CHECKING\n        if TYPE_CHECKING:\n            import a\n    g()\n"), vec![function("f"), function("g"), guard(Guard::TypeChecking)]),
        ("def f():\n    from typing import TYPE_CHECKING\n    if TYPE_CHECKING:\n        import a\n".to_owned(), vec![function("f"), guard(Guard::TypeChecking)]),
        ("def f():\n    import typing\n    def g():\n        if typing.TYPE_CHECKING:\n            import a\n    g()\n".to_owned(), vec![function("f"), function("g"), guard(Guard::TypeChecking)]),
        ("def f():\n    import typing\nif typing.TYPE_CHECKING:\n    import a\n".to_owned(), vec![guard(Guard::If)]),
        ("def f():\n    from typing import TYPE_CHECKING\n    def g():\n        global TYPE_CHECKING\n        if TYPE_CHECKING:\n            import a\n    g()\n".to_owned(), vec![function("f"), function("g"), guard(Guard::If)]),
        ("def f():\n    global TYPE_CHECKING\n    from typing import TYPE_CHECKING\nf()\nif TYPE_CHECKING:\n    import a\n".to_owned(), vec![guard(Guard::TypeChecking)]),
    ];

    for (source, expected) in members {
        let stood: Vec<_> = stands(&read(&source))
            .into_iter()
            .filter(|(name, _)| name == "a")
            .collect();
        assert_eq!(stood, [within("a", expected)], "{source:?}");
    }
}

/// Inside the body of `if TYPE_CHECKING:`, each inner branch keeps the outer guard before its own.
///
/// Scenario: a file imports `TYPE_CHECKING` from `typing`; the body of its `if TYPE_CHECKING:` holds an `if` on the version that imports `a`, with an `else` that imports `b`; then a second `if TYPE_CHECKING:` that imports `c`; then an import of `d`.
///
/// Expected behavior:
/// - the import of `TYPE_CHECKING` stands in nothing;
/// - `a` and `b` each stand in `TypeChecking` and then an `if`;
/// - `c` stands in `TypeChecking` twice;
/// - `d` stands in `TypeChecking` once.
#[test]
fn inside_type_checking_each_inner_branch_keeps_the_outer_guard() {
    let source = "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    if sys.version_info >= (3, 12):\n        import a\n    else:\n        import b\n    if TYPE_CHECKING:\n        import c\n    import d\n";

    let facts = read(source);

    let checking = guard(Guard::TypeChecking);
    assert_eq!(
        stands(&facts),
        [
            within("TYPE_CHECKING", vec![]),
            within("a", vec![checking.clone(), guard(Guard::If)]),
            within("b", vec![checking.clone(), guard(Guard::If)]),
            within("c", vec![checking.clone(), checking.clone()]),
            within("d", vec![checking]),
        ]
    );
}
