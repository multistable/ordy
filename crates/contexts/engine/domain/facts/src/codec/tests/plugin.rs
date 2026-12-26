// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that the codec's tests read, each with its facts built by hand
//! as an extractor would read them, and its SHA-256 as `shasum -a 256`
//! gives it for the same bytes.

use std::num::NonZeroU32;

use super::super::seal::seal;
use crate::{
    Body, Cap, Change, Clause, ContentId, Defined, Definition, Enclosure, Extent, Extractor, Facts,
    Guard, Header, Import, Imported, Names, Origin, ParseStatus, Place, Unparsed, Within,
};

/// A module that writes every form of import, every body and every guard,
/// each kind of definition and both changes of a list of names.
pub(super) const PLUGIN: &str = r#""""A plugin's loader."""
import os.path as p
from .. import sibling
from .pkg import *
lazy from json import loads

SEP = p.sep

class Plugin:
    def load(self):
        import pickle

if TYPE_CHECKING:
    from typing import Any

try:
    import tomllib
except ImportError:
    import tomli as tomllib
else:
    with open(SEP) as stream:
        for line in stream:
            while line:
                match line:
                    case "x":
                        if line:
                            def check():
                                import re
finally:
    __all__ = ["Plugin", *sibling.names]
__all__ += ["SEP"]
__lazy_modules__ = ["json"]
"#;

/// The SHA-256 of [`PLUGIN`]'s 663 bytes.
pub(super) const PLUGIN_ID: &str =
    "96892bef7f7ef5d1c53071bba3785c2572c67d542639e7039f3f59cfbff23d8c";

/// A file whose eleventh byte, `é` in Latin-1, is not UTF-8.
pub(super) const LATIN: &[u8] = b"import caf\xe9\n";

/// The SHA-256 of [`LATIN`].
pub(super) const LATIN_ID: &str =
    "f5afa7dafcb408a55a732192385f8dc60fb1965290bb9b7f5db1e2f1eccb2d40";

/// A file that declares the encoding Latin-1 on its first line, and is not
/// UTF-8 on its second.
pub(super) const DECLARED: &[u8] = b"# coding: latin-1\nimport caf\xe9\n";

/// The SHA-256 of [`DECLARED`].
pub(super) const DECLARED_ID: &str =
    "cde4bbd0954fdfd26bdb03e46f84bf079baa3afb422e7e90b326d40cd44d05b1";

/// A file that the grammar refuses on its first line.
pub(super) const OPEN: &str = "import (\n";

/// The SHA-256 of [`OPEN`].
pub(super) const OPEN_ID: &str = "71e37b6cd48ad477cbb12624b757ee1dc4975711b78237a85f508bfdd723af77";

/// A file whose one import stands in two guards.
pub(super) const NESTED: &str = "if a:\n    if b:\n        import c\n";

/// The SHA-256 of [`NESTED`].
pub(super) const NESTED_ID: &str =
    "c5fa4e8ee9cec06905b0fec97f64fc81e0004b5d021983a419f03ffc95f87ce4";

/// Returns the bytes that hexadecimal digits write, two digits to a byte.
pub(super) fn hex(digits: &str) -> Vec<u8> {
    (0..digits.len() / 2)
        .map(|at| u8::from_str_radix(digits.get(2 * at..2 * at + 2).unwrap(), 16).unwrap())
        .collect()
}

/// Returns `version`, the seal that the codec gives the bytes, then
/// `after`: the bytes of facts as a writer of that version seals them.
pub(super) fn sealed(version: &[u8], after: &[u8]) -> Vec<u8> {
    [version, &seal(&[version, after]), after].concat()
}

/// Returns the place at `line` and `column`, neither of them 0.
pub(super) fn at(line: u32, column: u32) -> Place {
    Place {
        line: NonZeroU32::new(line).unwrap(),
        column: NonZeroU32::new(column).unwrap(),
    }
}

/// Returns the header of extractor 7 for `bytes`, with `parse` and `caps`.
fn header(bytes: &[u8], parse: ParseStatus, caps: Vec<Cap>) -> Header {
    Header {
        extractor: Extractor::new(7),
        content: ContentId::of(bytes),
        parse,
        caps,
    }
}

/// Returns facts of `header` alone, which define, import, list, request
/// and declare nothing.
fn bare(header: Header) -> Facts {
    Facts {
        header,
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
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

/// Returns a text of `text`.
fn owned(text: &str) -> String {
    text.to_owned()
}

/// Returns [`PLUGIN`]'s thirteen enclosures, in the order that the file
/// first needs each: the class `Plugin` and its method `load`; the branch
/// under `TYPE_CHECKING`; the `try` and the `except` of the statement, which
/// has a `finally`; its `else`, then the `with`, the `for`, the `while`, the
/// `match` and the `if`, each inside the one before, and the body of
/// `check` inside the `if`; and the `finally`.
fn enclosures() -> Vec<Enclosure> {
    let guard = |guard, inside| Enclosure {
        within: Within::Guard(guard),
        inside,
    };
    let body = |body, inside| Enclosure {
        within: Within::Body(body),
        inside,
    };
    vec![
        body(
            Body::Class {
                name: owned("Plugin"),
            },
            None,
        ),
        body(
            Body::Method {
                name: owned("load"),
            },
            Some(0),
        ),
        guard(Guard::TypeChecking, None),
        guard(Guard::Try(Clause::Try { finally: true }), None),
        guard(Guard::Try(Clause::Except { finally: true }), None),
        guard(Guard::Try(Clause::Else { finally: true }), None),
        guard(Guard::With, Some(5)),
        guard(Guard::For, Some(6)),
        guard(Guard::While, Some(7)),
        guard(Guard::Match, Some(8)),
        guard(Guard::If, Some(9)),
        body(
            Body::Function {
                name: owned("check"),
            },
            Some(10),
        ),
        guard(Guard::Try(Clause::Finally), None),
    ]
}

/// Returns an import of `imported` at `place`, whose innermost enclosure is `within`, not lazy, whose bound name is not used while its module loads.
fn import(imported: Imported, place: Place, within: Option<u32>) -> Import {
    Import {
        imported,
        place,
        within,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns what [`PLUGIN`]'s definitions say.
fn definitions() -> Vec<Definition> {
    let definition = |defined, name, place, within| Definition {
        defined,
        name: owned(name),
        place,
        within,
    };
    vec![
        definition(Defined::Assignment, "SEP", at(7, 1), None),
        definition(Defined::Class, "Plugin", at(9, 7), None),
        definition(Defined::Function, "load", at(10, 9), Some(0)),
        definition(Defined::Function, "check", at(27, 33), Some(10)),
        definition(Defined::Assignment, "__all__", at(30, 5), Some(12)),
        definition(Defined::Assignment, "__all__", at(31, 1), None),
        definition(Defined::Assignment, "__lazy_modules__", at(32, 1), None),
    ]
}

/// Returns the module `module` that `import` names, bound to `alias` if one is given.
fn module(module: &str, alias: Option<&str>) -> Imported {
    Imported::Module {
        module: owned(module),
        alias: alias.map(owned),
    }
}

/// Returns the name `name` that `from` imports from `origin`, with no alias.
fn name(origin: Origin, name: &str) -> Imported {
    Imported::Name {
        origin,
        name: owned(name),
        alias: None,
    }
}

/// Returns the module `level` dots up, then `module` if one is given.
fn relative(level: u32, module: Option<&str>) -> Origin {
    Origin::Relative {
        level: NonZeroU32::new(level).unwrap(),
        module: module.map(owned),
    }
}

/// Returns the module `module`, named from the top.
fn absolute(module: &str) -> Origin {
    Origin::Absolute {
        module: owned(module),
    }
}

/// Returns what [`PLUGIN`]'s imports at its top level say, the first four.
fn imports_at_the_top() -> Vec<Import> {
    vec![
        Import {
            used_while_loading: Some(at(7, 7)),
            ..import(module("os.path", Some("p")), at(2, 1), None)
        },
        Import {
            used_while_loading: Some(at(30, 27)),
            ..import(name(relative(2, None), "sibling"), at(3, 1), None)
        },
        import(
            Imported::Star {
                origin: relative(1, Some("pkg")),
            },
            at(4, 1),
            None,
        ),
        Import {
            lazy: true,
            ..import(name(absolute("json"), "loads"), at(5, 1), None)
        },
    ]
}

/// Returns what [`PLUGIN`]'s imports say, in the order written.
fn imports() -> Vec<Import> {
    let mut imports = imports_at_the_top();
    imports.extend([
        import(module("pickle", None), at(11, 9), Some(1)),
        import(name(absolute("typing"), "Any"), at(14, 5), Some(2)),
        import(module("tomllib", None), at(17, 5), Some(3)),
        import(module("tomli", Some("tomllib")), at(19, 5), Some(4)),
        import(module("re", None), at(28, 33), Some(11)),
    ]);
    imports
}

/// Returns what [`PLUGIN`] says, as extractor 7 reads it.
pub(super) fn plugin() -> Facts {
    Facts {
        enclosures: enclosures(),
        definitions: definitions(),
        imports: imports(),
        lazy_modules: vec![Names {
            place: at(32, 1),
            guards: Vec::new(),
            change: Change::Sets,
            names: vec![owned("json")],
            extent: Extent::Whole,
        }],
        all: vec![
            Names {
                place: at(30, 5),
                guards: vec![Guard::Try(Clause::Finally)],
                change: Change::Sets,
                names: vec![owned("Plugin")],
                extent: Extent::Partial,
            },
            Names {
                place: at(31, 1),
                guards: Vec::new(),
                change: Change::Extends,
                names: vec![owned("SEP")],
                extent: Extent::Whole,
            },
        ],
        ..bare(header(PLUGIN.as_bytes(), ParseStatus::Valid, Vec::new()))
    }
}

/// Returns what [`LATIN`] says: nothing, from its eleventh byte, offset 10, on.
pub(super) fn latin() -> Facts {
    bare(header(
        LATIN,
        ParseStatus::NotUtf8 { offset: 10 },
        Vec::new(),
    ))
}

/// Returns what [`DECLARED`] says: nothing, since it declares Latin-1.
pub(super) fn declared() -> Facts {
    bare(header(
        DECLARED,
        ParseStatus::Encoded {
            encoding: owned("latin-1"),
        },
        Vec::new(),
    ))
}

/// Returns what [`OPEN`] says: the grammar refuses its first line.
pub(super) fn open() -> Facts {
    let refused = Unparsed {
        line: NonZeroU32::MIN,
        message: owned("Expected a module name"),
    };
    bare(header(
        OPEN.as_bytes(),
        ParseStatus::Invalid(vec![refused]),
        Vec::new(),
    ))
}

/// Returns what [`NESTED`] says to an extractor whose bound is one guard:
/// its import, in two, is not read, with a cap on line 3.
pub(super) fn nested() -> Facts {
    bare(header(
        NESTED.as_bytes(),
        ParseStatus::Valid,
        vec![Cap::Depth {
            bound: 1,
            line: NonZeroU32::new(3).unwrap(),
        }],
    ))
}
