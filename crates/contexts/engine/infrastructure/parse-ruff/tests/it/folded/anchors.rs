// SPDX-License-Identifier: MIT OR Apache-2.0
//! The anchors: `__name__`, `__package__`, `__spec__.parent` and an imported
//! module's `__name__`, kept only at a value's start.

use facts::Anchor;

use super::{known, open, stated, values};
use crate::given::{at, function, read};

/// A value that starts with a name that the file's place gives starts with its anchor, and the rest is folded after it.
///
/// Scenario: a module imports `a.b as c` and `q` from `p`, and writes `f"{__name__}.sub"`, `__name__ + ".x"`, `"%s.y" % __package__`, `f"{__spec__.parent}.z"`, `f"{c.__name__}.d"`, `f"{q.__name__}.e"` and `f"{__name__}"`, each on a line of its own, and then a function `g` that returns `f"{__name__}.k"`.
///
/// Expected behavior:
/// - the anchors are the module's name for `__name__`, its package for `__package__` and `__spec__.parent`, and the first and the second import for the imported names;
/// - after each, the rest is `.sub`, `.x`, `.y`, `.z`, `.d`, `.e`, the empty text and `.k`;
/// - each is at its line's first column, and the last at line 11 column 12, in `g`'s body.
#[test]
fn a_value_starts_with_the_anchor_of_the_name_that_the_file_s_place_gives() {
    let source = "import a.b as c\nfrom p import q\nf\"{__name__}.sub\"\n__name__ + \".x\"\n\"%s.y\" % __package__\nf\"{__spec__.parent}.z\"\nf\"{c.__name__}.d\"\nf\"{q.__name__}.e\"\nf\"{__name__}\"\ndef g():\n    return f\"{__name__}.k\"\n";

    let found = stated(&read(source));

    let top = |anchor, rest: &str, line| (Some(anchor), known(&[rest]), at(line, 1), vec![]);
    assert_eq!(
        found,
        [
            top(Anchor::Module, ".sub", 3),
            top(Anchor::Module, ".x", 4),
            top(Anchor::Package, ".y", 5),
            top(Anchor::Package, ".z", 6),
            top(Anchor::Imported(0), ".d", 7),
            top(Anchor::Imported(1), ".e", 8),
            top(Anchor::Module, "", 9),
            (
                Some(Anchor::Module),
                known(&[".k"]),
                at(11, 12),
                vec![function("g")]
            ),
        ]
    );
}

/// An anchor anywhere but at a value's start is forgotten, as any string, and so is one joined with a value of another start.
///
/// Scenario: a module writes `f"x.{__name__}"`, `(__name__ if c else __package__) + ".f"`, `f"{__name__}:{x}"` and `f"{__name__}{x}"`.
///
/// Expected behavior:
/// - `f"x.{__name__}"` is the open value of the prefix `x.`, with no anchor;
/// - the join of two anchors is any string followed by `.f`, which is not kept;
/// - `f"{__name__}:{x}"` goes on with `:`, which continues no dotted name, and is not kept;
/// - `f"{__name__}{x}"` is the module's name followed by any string, which may name a module under it, and is kept.
#[test]
fn an_anchor_anywhere_but_at_the_start_is_forgotten() {
    let source = "f\"x.{__name__}\"\n(__name__ if c else __package__) + \".f\"\nf\"{__name__}:{x}\"\nf\"{__name__}{x}\"\n";

    let found = values(source);

    assert_eq!(
        found,
        [(None, open("x.", "")), (Some(Anchor::Module), open("", "")),]
    );
}

/// A name that the file binds is no anchor: an import whose name is bound again, `__package__` assigned, and a parameter.
///
/// Scenario: a module imports `c` and then assigns `c = 1`, and writes `f"{c.__name__}.h"`; assigns `__package__ = "pkg"` and writes `f"{__package__}.i"`; and defines `f(m)`, which returns `f"{m.__name__}.j"`.
///
/// Expected behavior:
/// - each is any string followed by its suffix, and none is kept.
#[test]
fn a_name_that_the_file_binds_otherwise_is_no_anchor() {
    let source = "import c\nc = 1\nf\"{c.__name__}.h\"\n__package__ = \"pkg\"\nf\"{__package__}.i\"\ndef f(m):\n    return f\"{m.__name__}.j\"\n";

    let found = values(source);

    assert_eq!(found, []);
}
