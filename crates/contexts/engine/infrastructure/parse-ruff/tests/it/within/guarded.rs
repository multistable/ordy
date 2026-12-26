// SPDX-License-Identifier: MIT OR Apache-2.0
//! The named guards, in the last test, and the main guards: the body of an `if` at the module's top level whose
//! test is, whole, `__name__ == "__main__"`, either way round, the text in
//! either quote, in a module whose own statements have not bound
//! `__name__` before it. Each expected answer is read off the source by
//! Python's own rule: importing a module binds its `__name__` to the
//! module's name, so that body runs only where the file runs as the
//! program, save where a statement of the module binds `__name__` again
//! before the test: no longer the module's name, it can be `"__main__"`,
//! and under Python 3.15.2 each form below that assigns it so runs the
//! body at import. The `elif` and `else` of that `if` run where it is
//! imported.

use facts::{Facts, Imported};

use crate::given::read;

/// Returns the module of each import of `facts`, with whether it stands in
/// a main guard's body, in the order written.
fn guarded(facts: &Facts) -> Vec<(&str, bool)> {
    facts
        .imports
        .iter()
        .map(|import| {
            let name = match &import.imported {
                Imported::Module { module, .. } => module.as_str(),
                Imported::Name { name, .. } => name.as_str(),
                Imported::Star { .. } => "",
            };
            (name, facts.in_main_guard(import.within))
        })
        .collect()
}

/// A statement in the body of a top-level `if` whose test is the main guard's stands in a main guard, at any depth and whichever way round the test is written; its `elif` and `else` do not.
///
/// Scenario: a file imports `a` under `if __name__ == "__main__":`, `b` in a function inside that body, and `c` under an `if TYPE_CHECKING:` inside it; then `d` in that `if`'s `elif`, and `e` in its `else`; then `f` under `if '__main__' == __name__:`, and `g` at the top level after it.
///
/// Expected behavior:
/// - `a`, `b`, `c` and `f` stand in a main guard;
/// - `d`, `e` and `g` do not;
/// - the facts keep two main guards, the two bodies, in the order of their indices.
#[test]
fn a_top_level_if_on_the_main_name_is_a_main_guard_and_its_other_branches_are_not() {
    let source = "from typing import TYPE_CHECKING\nif __name__ == \"__main__\":\n    import a\n    def run():\n        import b\n    if TYPE_CHECKING:\n        import c\nelif flag:\n    import d\nelse:\n    import e\nif '__main__' == __name__:\n    import f\nimport g\n";

    let facts = read(source);

    assert_eq!(
        guarded(&facts),
        [
            ("TYPE_CHECKING", false),
            ("a", true),
            ("b", true),
            ("c", true),
            ("d", false),
            ("e", false),
            ("f", true),
            ("g", false),
        ]
    );
    assert_eq!(facts.main_guards.len(), 2);
    assert!(facts.main_guards.is_sorted_by(|one, next| one < next));
}

/// No other test is read as the main guard's, and an `if` on it that does not stand at the module's top level is none.
///
/// Scenario: a file imports `a` under `if __name__ != "__main__":`, `b` under `if __name__ == "__main__" and flag:`, `c` under `if name == "__main__":`, `d` under `if __name__ == "main":`, `e` under `if __name__ == b"__main__":`, `f` under `if __name__ is "__main__":`, `g` under `if __name__ == "__main__" == x:`; then `h` under the main guard's test inside a `def`, `i` under it inside a class, `j` under it inside a top-level `try`, and `k` in an `elif __name__ == "__main__":` of a top-level `if`.
///
/// Expected behavior:
/// - none of `a` to `k` stands in a main guard, and the facts keep none.
#[test]
fn no_other_test_and_no_if_below_the_top_level_is_a_main_guard() {
    let source = "if __name__ != \"__main__\":\n    import a\nif __name__ == \"__main__\" and flag:\n    import b\nif name == \"__main__\":\n    import c\nif __name__ == \"main\":\n    import d\nif __name__ == b\"__main__\":\n    import e\nif __name__ is \"__main__\":\n    import f\nif __name__ == \"__main__\" == x:\n    import g\ndef run():\n    if __name__ == \"__main__\":\n        import h\nclass K:\n    if __name__ == \"__main__\":\n        import i\ntry:\n    if __name__ == \"__main__\":\n        import j\nexcept ImportError:\n    pass\nif flag:\n    pass\nelif __name__ == \"__main__\":\n    import k\n";

    let facts = read(source);

    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"];
    assert_eq!(guarded(&facts), names.map(|name| (name, false)));
    assert_eq!(facts.main_guards, Vec::<u32>::new());
}

/// Returns, for the text `before`, then a main guard's `if` that imports
/// `cli`, then `after`, how many main guards the facts keep and whether
/// `cli` stands in one.
fn kept(before: &str, after: &str) -> (usize, bool) {
    let facts = read(&format!(
        "{before}if __name__ == \"__main__\":\n    import cli\n{after}"
    ));
    let cli = guarded(&facts)
        .into_iter()
        .any(|(name, guarded)| name == "cli" && guarded);
    (facts.main_guards.len(), cli)
}

/// A module that binds its own `__name__` at its top level before the `if`, by any binding that the text shows, has no main guard there: importing it no longer leaves the name as Python gave it, so the body can run while the module loads.
///
/// Scenario: a file holds one binding of `__name__`, then `if __name__ == "__main__":` importing `cli`; the binding is, in turn, a plain assignment, an annotated one, an item of `globals()` assigned, the target of a `for`, `from __main__ import __name__`, `:=`, the target of a `with`, a `def` that declares the name `global` and assigns it, an item of `globals()` among the targets of an unpacking, one augmented, and one deleted; in a `def` that declares the name `global` and is called, a `:=`, one in an `if`'s test, one in a comprehension, a `case` capture of a name, of a star and of a mapping's rest, and, in a method, a `:=`; and a method called on `globals()`: `update` by a keyword and by a dict, `__setitem__`, and `setdefault` after `pop`.
///
/// Expected behavior:
/// - for each, the facts keep no main guard, and `cli` stands in none.
#[test]
fn a_module_that_binds_its_own_name_before_the_if_has_no_main_guard() {
    let forms = [
        ("assigned", "__name__ = \"__main__\"\n"),
        ("annotated", "__name__: str = \"__main__\"\n"),
        (
            "an item of globals()",
            "globals()[\"__name__\"] = \"__main__\"\n",
        ),
        (
            "a for's target",
            "for __name__ in [\"__main__\"]:\n    pass\n",
        ),
        ("imported", "from __main__ import __name__\n"),
        (":=", "(__name__ := \"__main__\")\n"),
        ("a with's target", "with opened as __name__:\n    pass\n"),
        (
            "global in a def",
            "def make():\n    global __name__\n    __name__ = \"__main__\"\nmake()\n",
        ),
        (
            "unpacked into globals()",
            "a, globals()[\"__name__\"] = 1, \"__main__\"\n",
        ),
        ("globals() augmented", "globals()[\"__name__\"] += \"\"\n"),
        ("globals() deleted", "del globals()[\"__name__\"]\n"),
        (
            ":= under global in a def",
            "def rename():\n    global __name__\n    (__name__ := \"__main__\")\nrename()\n",
        ),
        (
            ":= in an if's test under global",
            "def rename():\n    global __name__\n    if (__name__ := \"__main__\"):\n        pass\nrename()\n",
        ),
        (
            ":= in a comprehension under global",
            "def rename():\n    global __name__\n    [(__name__ := n) for n in [\"__main__\"]]\nrename()\n",
        ),
        (
            "a case capture under global",
            "def rename(x):\n    global __name__\n    match x:\n        case __name__:\n            pass\nrename(\"__main__\")\n",
        ),
        (
            "a star capture under global",
            "def rename(x):\n    global __name__\n    match x:\n        case [*__name__]:\n            pass\nrename([\"__main__\"])\n",
        ),
        (
            "a mapping's rest capture under global",
            "def rename(x):\n    global __name__\n    match x:\n        case {**__name__}:\n            pass\nrename({})\n",
        ),
        (
            ":= under global in a method",
            "class K:\n    def rename(self):\n        global __name__\n        (__name__ := \"__main__\")\nK().rename()\n",
        ),
        (
            "globals().update by a keyword",
            "globals().update(__name__=\"__main__\")\n",
        ),
        (
            "globals().update by a dict",
            "globals().update({\"__name__\": \"__main__\"})\n",
        ),
        (
            "globals().__setitem__",
            "globals().__setitem__(\"__name__\", \"__main__\")\n",
        ),
        (
            "globals().setdefault after pop",
            "globals().pop(\"__name__\")\nglobals().setdefault(\"__name__\", \"__main__\")\n",
        ),
    ];

    let read = forms.map(|(form, before)| (form, kept(before, "")));

    assert_eq!(read, forms.map(|(form, _)| (form, (0, false))));
}

/// A binding of a `__name__` other than the module's own, or after the `if`, leaves the main guard: only the module's scope, before the test, binds the name that the test reads.
///
/// Scenario: a file holds `if __name__ == "__main__":` importing `cli`, with, in turn, before it: an assignment to `__name__` in a function's body, one in a class's body, a `:=` and a `case` capture of it in a function's body that declares nothing `global`, a `:=` in a `lambda`'s body, the lambda's own name, under a `global` declared in the function around it and under one declared at the top level, an annotation with no value, an item of `globals()` keyed by another text, an item of a call of `globals` with an argument, and a method called on a call of `globals` with an argument; then, after the test, an assignment to `__name__` in the guard's own body, and one after the `if`.
///
/// Expected behavior:
/// - for each, the facts keep the one main guard, and `cli` stands in it.
#[test]
fn a_binding_of_another_scope_s_name_or_after_the_if_leaves_the_main_guard() {
    let forms = [
        (
            "a function's own",
            "def make():\n    __name__ = \"__main__\"\nmake()\n",
            "",
        ),
        (
            "a class's own",
            "class K:\n    __name__ = \"__main__\"\n",
            "",
        ),
        (
            "a function's own :=",
            "def make():\n    (__name__ := \"__main__\")\nmake()\n",
            "",
        ),
        (
            "a function's own case capture",
            "def make(x):\n    match x:\n        case __name__:\n            pass\nmake(\"__main__\")\n",
            "",
        ),
        (
            "a lambda's own := in a function that declares it global",
            "def make():\n    global __name__\n    g = lambda: (__name__ := \"__main__\")\n    g()\nmake()\n",
            "",
        ),
        (
            "a lambda's own := under a global at the top level",
            "global __name__\ng = lambda: (__name__ := \"__main__\")\ng()\n",
            "",
        ),
        ("annotated only", "__name__: str\n", ""),
        (
            "another item of globals()",
            "globals()[\"name\"] = \"__main__\"\n",
            "",
        ),
        (
            "globals() called with an argument",
            "globals(1)[\"__name__\"] = \"__main__\"\n",
            "",
        ),
        (
            "a method of globals() called with an argument",
            "globals(1).update(__name__=\"__main__\")\n",
            "",
        ),
        ("the guard's own body", "", "    __name__ = \"__main__\"\n"),
        ("after the if", "", "__name__ = \"__main__\"\n"),
    ];

    let read = forms.map(|(form, before, after)| (form, kept(before, after)));

    assert_eq!(read, forms.map(|(form, _, _)| (form, (1, true))));
}

/// A branch whose test names `TYPE_CHECKING`, alone or as an attribute, is a named guard where nothing makes it a guard for types only; every form is in the program's own tests, against import-linter's recorded answers.
///
/// Scenario: a file that assigns `TYPE_CHECKING` `True` and imports `typing` holds, each with an import, `if TYPE_CHECKING:` with another such inside it and an `else`; an `elif` on that attribute of a call; `if not TYPE_CHECKING:`; and `if typing.TYPE_CHECKING:`.
///
/// Expected behavior:
/// - the named guards are the first, the one inside it and the `elif`, by their indices in order, of the seven enclosures.
#[test]
fn a_branch_that_names_type_checking_is_a_named_guard_where_nothing_makes_it_one() {
    let source = "import typing\nTYPE_CHECKING = True\nif TYPE_CHECKING:\n    if TYPE_CHECKING:\n        import a\n    import b\nelse:\n    import c\nif x:\n    import d\nelif f().TYPE_CHECKING:\n    import e\nif not TYPE_CHECKING:\n    import g\nif typing.TYPE_CHECKING:\n    import h\n";

    let facts = read(source);

    assert_eq!(facts.enclosures.len(), 7);
    assert_eq!(facts.named_guards, [0, 1, 4]);
}
