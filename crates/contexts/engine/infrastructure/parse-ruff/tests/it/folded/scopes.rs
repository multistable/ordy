// SPDX-License-Identifier: MIT OR Apache-2.0
//! A name is the join of its plain assignments in the scope that Python
//! looks it up in, and any string where that scope binds it otherwise.

use super::{known, open, stated, values};
use crate::given::{at, class, function, method, read};

/// A name is the join of every plain assignment of it in the scope that Python looks it up in.
///
/// Scenario: a module assigns `A = "a.one"`, and `A = "a.two"` under an `if`, and writes `f"{A}.x"`; a function `f` assigns its own `A = "f.local"` and returns `f"{A}.y"`; a function `g` returns `f"{A}.z"`; a class `C` assigns `A = "c.attr"` and `B = f"{A}.w"`, and its method `m` returns `f"{A}.v"`.
///
/// Expected behavior:
/// - at the top, `A` is both of the module's: `a.one.x` and `a.two.x`;
/// - in `f`, `A` is its own: `f.local.y`; in `g`, which binds none, the module's;
/// - in the class's body, `A` is the body's, or the module's where it is read before the body binds it: `a.one.w`, `a.two.w` and `c.attr.w`;
/// - in the method, the class's body is passed over: the module's two;
/// - each is at its line and column, in the body that it stands in.
#[test]
fn a_name_is_the_join_of_its_plain_assignments_in_the_scope_that_python_looks_it_up_in() {
    let source = "A = \"a.one\"\nif flag:\n    A = \"a.two\"\nf\"{A}.x\"\ndef f():\n    A = \"f.local\"\n    return f\"{A}.y\"\ndef g():\n    return f\"{A}.z\"\nclass C:\n    A = \"c.attr\"\n    B = f\"{A}.w\"\n    def m(self):\n        return f\"{A}.v\"\n";

    let found = stated(&read(source));

    assert_eq!(
        found,
        [
            (None, known(&["a.one.x", "a.two.x"]), at(4, 1), vec![]),
            (None, known(&["f.local.y"]), at(7, 12), vec![function("f")]),
            (
                None,
                known(&["a.one.z", "a.two.z"]),
                at(9, 12),
                vec![function("g")]
            ),
            (
                None,
                known(&["a.one.w", "a.two.w", "c.attr.w"]),
                at(12, 9),
                vec![class("C")]
            ),
            (
                None,
                known(&["a.one.v", "a.two.v"]),
                at(14, 16),
                vec![class("C"), method("m")]
            ),
        ]
    );
}

/// A name that its scope binds in any way but a plain assignment is any string.
///
/// Scenario: a function binds `p` and `q` as parameters, `i` by `for`, `w` by `with`, `k` by an assignment and then `+=`, `n` by `:=`, `e` by `except`, and `x` and `y` by unpacking, and writes an f-string of each followed by a suffix; the module assigns `G`, which a function declares `global` and assigns; a function assigns `N`, which an inner function declares `nonlocal` and assigns; a comprehension and a `lambda` read their own names; and the module assigns `id`, a builtin's name, and reads it.
///
/// Expected behavior:
/// - no folded string is kept: each is any string followed by its suffix.
#[test]
fn a_name_bound_in_any_other_way_is_any_string() {
    let source = "def h(p, q=\"d.e\"):\n    for i in items:\n        pass\n    with ctx as w:\n        pass\n    k = \"k.k\"\n    k += \"x\"\n    (n := \"n.n\")\n    try:\n        pass\n    except E as e:\n        pass\n    x, y = \"x.x\", \"y.y\"\n    return (f\"{p}.a\", f\"{q}.b\", f\"{i}.c\", f\"{w}.d\", f\"{k}.e\", f\"{n}.f\", f\"{e}.g\", f\"{x}.h\")\nG = \"g.g\"\ndef set_g():\n    global G\n    G = \"other.o\"\nf\"{G}.i\"\ndef outer():\n    N = \"n.n\"\n    def inner():\n        nonlocal N\n        N = \"m.m\"\n    return f\"{N}.j\"\n[f\"{v}.k\" for v in vs]\nlambda L: f\"{L}.l\"\nid = \"id.x\"\nf\"{id}.m\"\n";

    let found = values(source);

    assert_eq!(found, []);
}

/// A cycle of names is cut where a name is met again while its own value is folded, and a chain of names is followed 64 steps deep and no further.
///
/// Scenario: a module assigns `A = "p." + B` and `B = A + "x"`, and writes `f"{A}"`; a second module assigns `N0 = "deep.x"` and each `N<k> = N<k-1>` up to `N70`, and writes `f"{N70}.b"`; a third does the same up to `N50`, and writes `f"{N50}.a"`.
///
/// Expected behavior:
/// - in the first, `"p." + B`, read first, folds `B`, inside which `B` is met again while `A` is folded: `A` there is `p.` followed by any string, `B` that followed by `x`, and `"p." + B` the prefix `p.p.` and the suffix `x`;
/// - `A + "x"` reads `A` as it was folded then, with the prefix `p.` and the suffix `x`, and `f"{A}"` `A` itself, of the prefix `p.`: each value admits every string that Python's could be, Python's being none, as `B` is read before it is bound;
/// - in the second, the chain is past the bound, and its value is any string followed by `.b`, which is not kept;
/// - in the third, the chain is within it: `deep.x.a`.
#[test]
fn a_cycle_of_names_is_cut_and_a_chain_is_followed_to_its_bound() {
    let chain = |deepest: usize, tail: &str| {
        let links: Vec<String> = (1..=deepest)
            .map(|index| format!("N{index} = N{}\n", index - 1))
            .collect();
        format!(
            "N0 = \"deep.x\"\n{}f\"{{N{deepest}}}.{tail}\"\n",
            links.concat()
        )
    };

    let cycle = values("A = \"p.\" + B\nB = A + \"x\"\nf\"{A}\"\n");
    let past = values(&chain(70, "b"));
    let within = values(&chain(50, "a"));

    assert_eq!(
        cycle,
        [
            (None, open("p.p.", "x")),
            (None, open("p.", "x")),
            (None, open("p.", "")),
        ]
    );
    assert_eq!(past, []);
    assert_eq!(within, [(None, known(&["deep.x.a"]))]);
}

/// A walrus in a comprehension binds its name in the scope around the comprehension, and a comprehension's own target binds it in its own.
///
/// Scenario: a module assigns `X = "a.b"` and `Y = "c.d"`, writes `[(X := v) for v in vs]` and `[Y for Y in ys]`, and then `f"{X}.e"` and `f"{Y}.k"`; a function `h` assigns `Z = "q.r"`, writes `[(Z := w) for w in ws]` and returns `f"{Z}.u"`.
///
/// Expected behavior:
/// - `X` is bound by the walrus at the module's top, and `Z` in `h`: each is any string, and neither string is kept;
/// - the comprehension's `Y` is its own, and the module's `Y` stays `c.d`: `c.d.k`.
#[test]
fn a_walrus_in_a_comprehension_binds_the_scope_around_it() {
    let source = "X = \"a.b\"\nY = \"c.d\"\n[(X := v) for v in vs]\n[Y for Y in ys]\nf\"{X}.e\"\nf\"{Y}.k\"\ndef h():\n    Z = \"q.r\"\n    [(Z := w) for w in ws]\n    return f\"{Z}.u\"\n";

    let found = values(source);

    assert_eq!(found, [(None, known(&["c.d.k"]))]);
}

/// A `del` of a name binds it in no plain way, and so does a `del` of a name that the module's place gives.
///
/// Scenario: a module assigns `D = "d.one"`, deletes it and assigns `D = "d.two"`, and writes `f"{D}.x"`; it assigns `E = "e.one"` and writes `f"{E}.y"`; it deletes `__name__`, `__package__` and `__spec__`, and writes `f"{__name__}.a"`, `f"{__package__}.b"` and `f"{__spec__.parent}.c"`.
///
/// Expected behavior:
/// - `D` is any string: after its `del`, Python finds the builtins' name, if any;
/// - `E` is `e.one`: `e.one.y` alone is kept;
/// - no anchor is kept: each deleted name is the builtins' after its `del`, `__name__` the text `builtins`.
#[test]
fn a_del_binds_a_name_in_no_plain_way() {
    let source = "D = \"d.one\"\ndel D\nD = \"d.two\"\nf\"{D}.x\"\nE = \"e.one\"\nf\"{E}.y\"\ndel __name__, __package__\ndel __spec__\nf\"{__name__}.a\"\nf\"{__package__}.b\"\nf\"{__spec__.parent}.c\"\n";

    let found = values(source);

    assert_eq!(found, [(None, known(&["e.one.y"]))]);
}

/// A private name read or bound in a class's body, or in a scope inside it, is the class's own, renamed as Python renames it.
///
/// Scenario: a module assigns `__p = "mod.raw"` and `_K__p = "mod.renamed"`, and writes `f"{__p}.w"`; its class `K` writes `f"{__p}.y"`, assigns `__p = "cls.p"`, writes `f"{__p}.z"`, and defines `m`, which returns `f"{__p}.x"`; a class `___`, all underscores, writes `f"{__p}.v"`; a class `G[__T]` writes `f"{__T}.t"` in its body.
///
/// Expected behavior:
/// - at the module's top, `__p` is the module's own: `mod.raw.w`;
/// - in `K`'s body, `__p` is `_K__p`: the body's or the module's, `cls.p` and `mod.renamed`, before and after the body binds it;
/// - in `m`, the body passed over, the module's `_K__p`: `mod.renamed.x`;
/// - in `___`, no name is renamed: `mod.raw.v`;
/// - in `G`, `__T` is its type parameter, `_G__T`: any string, not kept.
#[test]
fn a_private_name_in_a_class_is_the_class_s_own() {
    let source = "__p = \"mod.raw\"\n_K__p = \"mod.renamed\"\nf\"{__p}.w\"\nclass K:\n    f\"{__p}.y\"\n    __p = \"cls.p\"\n    f\"{__p}.z\"\n    def m(self):\n        return f\"{__p}.x\"\nclass ___:\n    f\"{__p}.v\"\nclass G[__T]:\n    f\"{__T}.t\"\n";

    let found = values(source);

    assert_eq!(
        found,
        [
            (None, known(&["mod.raw.w"])),
            (None, known(&["cls.p.y", "mod.renamed.y"])),
            (None, known(&["cls.p.z", "mod.renamed.z"])),
            (None, known(&["mod.renamed.x"])),
            (None, known(&["mod.raw.v"])),
        ]
    );
}

/// A name that a pattern of a `case` captures is bound otherwise than plainly, and so any string: by a mapping's `**rest`, by a pattern nested in a mapping's value, and by a class pattern's positional and keyword arguments.
///
/// Scenario: a function assigns `rest`, `inner`, `first`, `named` and `kept` each a dotted string; its `match` has `case {"k": [inner], **rest}:` and `case C(first, k=named):`; it returns an f-string of each name followed by a suffix.
///
/// Expected behavior:
/// - the four names that a pattern captures are any string, so no folded string of theirs is kept;
/// - `kept`, which no pattern captures, is its one assignment: `pkg.kept.e`, in the body of the function.
#[test]
fn a_name_that_a_case_pattern_captures_is_any_string() {
    let source = "def h(v):\n    rest = \"pkg.rest\"\n    inner = \"pkg.inner\"\n    first = \"pkg.first\"\n    named = \"pkg.named\"\n    kept = \"pkg.kept\"\n    match v:\n        case {\"k\": [inner], **rest}:\n            pass\n        case C(first, k=named):\n            pass\n    return (f\"{rest}.a\", f\"{inner}.b\", f\"{first}.c\", f\"{named}.d\", f\"{kept}.e\")\n";

    let found = stated(&read(source));

    assert_eq!(
        found,
        [(
            None,
            known(&["pkg.kept.e"]),
            at(12, 68),
            vec![function("h")]
        )]
    );
}
