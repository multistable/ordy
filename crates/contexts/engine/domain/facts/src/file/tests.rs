// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what one file says: the content id, the name that an import
//! binds, and the bodies and guards that it stands in. An expected digest
//! is a vector of FIPS 180-2's examples for SHA-256, and an expected name
//! is the one that Python's grammar gives the form.

use std::num::NonZeroU32;

use super::{
    Body, Catches, Catching, Clause, ContentId, Enclosure, Extractor, Facts, Guard, Header, Import,
    Imported, Origin, ParseStatus, Place, Raised, Within,
};

/// Returns an import of `imported`, at the first place of its module, whose innermost enclosure is `within`.
fn import(imported: Imported, within: Option<u32>) -> Import {
    Import {
        imported,
        place: Place {
            line: NonZeroU32::MIN,
            column: NonZeroU32::MIN,
        },
        within,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns a text of `text`.
fn owned(text: &str) -> String {
    text.to_owned()
}

/// Facts are pure: the content id is the SHA-256 of the bytes, and of nothing else.
///
/// Scenario: the content ids of the three messages of FIPS 180-2's examples are taken: no bytes, `abc`, and the message of 56 bytes from `abcdbcde` to `nopq`; then of `abd`, one byte from `abc`; then of `abc` a second time.
///
/// Expected behavior:
/// - each of the three is written as the digest that the standard gives, in 64 digits in small letters;
/// - the id's bytes are those digits read two at a time, so the first of `abc` is `0xba` and the last `0xad`;
/// - `abd` has another id, and `abc` read twice has one id;
/// - the id of `abc` is written for debugging as `ContentId(` and its 64 digits.
#[test]
fn facts_are_pure_the_content_id_is_the_sha_256_of_the_bytes_alone() {
    let messages: [&[u8]; 3] = [
        b"",
        b"abc",
        b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
    ];

    let ids = messages.map(ContentId::of);

    assert_eq!(
        ids.map(|id| id.to_string()),
        [
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ]
    );
    assert_eq!(
        (ids[1].bytes().first(), ids[1].bytes().last()),
        (Some(&0xba), Some(&0xad))
    );
    assert_ne!(ContentId::of(b"abd"), ids[1]);
    assert_eq!(ContentId::of(b"abc"), ids[1]);
    assert_eq!(
        format!("{:?}", ids[1]),
        "ContentId(ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad)"
    );
}

/// An import binds its alias, else its module's first part, else its name, and a star import binds none.
///
/// Scenario: the bound name is asked of `import a.b.c`, `import a.b.c as d`, `import a`, `from a import b`, `from .a import b as c`, `from . import b`, and `from a import *`.
///
/// Expected behavior:
/// - `import a.b.c` binds `a`, and `import a` binds `a`;
/// - `import a.b.c as d` binds `d`;
/// - `from a import b` binds `b`, `from .a import b as c` binds `c`, and `from . import b` binds `b`;
/// - `from a import *` binds none.
#[test]
fn an_import_binds_its_alias_else_its_module_s_first_part_else_its_name() {
    let absolute = || Origin::Absolute { module: owned("a") };
    let relative = |module: Option<&str>| Origin::Relative {
        level: NonZeroU32::MIN,
        module: module.map(owned),
    };
    let imports = [
        Imported::Module {
            module: owned("a.b.c"),
            alias: None,
        },
        Imported::Module {
            module: owned("a.b.c"),
            alias: Some(owned("d")),
        },
        Imported::Module {
            module: owned("a"),
            alias: None,
        },
        Imported::Name {
            origin: absolute(),
            name: owned("b"),
            alias: None,
        },
        Imported::Name {
            origin: relative(Some("a")),
            name: owned("b"),
            alias: Some(owned("c")),
        },
        Imported::Name {
            origin: relative(None),
            name: owned("b"),
            alias: None,
        },
        Imported::Star { origin: absolute() },
    ]
    .map(|imported| import(imported, None));

    let bound = imports.each_ref().map(Import::binds);

    assert_eq!(
        bound,
        [
            Some("a"),
            Some("d"),
            Some("a"),
            Some("b"),
            Some("c"),
            Some("b"),
            None
        ]
    );
}

/// Returns the bodies of a class, of a method and of a function.
fn bodies() -> (Body, Body, Body) {
    let class = Body::Class {
        name: owned("Plugin"),
    };
    let method = Body::Method {
        name: owned("load"),
    };
    let function = Body::Function {
        name: owned("inner"),
    };
    (class, method, function)
}

/// Returns ten guards: the `try` clause of a statement with no `finally`, a
/// branch under `TYPE_CHECKING`, an `if`, a `with`, a `for`, a `while`, a
/// `match`, the `except` of a statement with a `finally`, the `else` of one
/// without, and a `finally`.
const fn guards() -> [Guard; 10] {
    [
        Guard::Try(Clause::Try { finally: false }),
        Guard::TypeChecking,
        Guard::If,
        Guard::With,
        Guard::For,
        Guard::While,
        Guard::Match,
        Guard::Try(Clause::Except { finally: true }),
        Guard::Try(Clause::Else { finally: false }),
        Guard::Try(Clause::Finally),
    ]
}

/// Returns facts whose thirteen enclosures stand each inside the one
/// before: the first guard, the class, two guards, the method, two guards,
/// the function, and the last five guards.
fn thirteen_deep(class: &Body, method: &Body, function: &Body, guards: [Guard; 10]) -> Facts {
    let [
        first,
        checking,
        plain,
        with,
        each,
        during,
        matched,
        except,
        otherwise,
        finally,
    ] = guards.map(Within::Guard);
    let stands = vec![
        first,
        Within::Body(class.clone()),
        checking,
        plain,
        Within::Body(method.clone()),
        with,
        each,
        Within::Body(function.clone()),
        during,
        matched,
        except,
        otherwise,
        finally,
    ];
    let enclosures: Vec<Enclosure> = (0_u32..)
        .zip(stands)
        .map(|(at, within)| Enclosure {
            within,
            inside: at.checked_sub(1),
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

/// An import's bodies and guards are each in the order that they stand, every guard and every clause given as written.
///
/// Scenario: an import stands, from the outside in, in the `try` clause of a statement with no `finally`, a class body, a branch under `TYPE_CHECKING`, an `if`, a method's body, a `with`, a `for`, a function's body, a `while`, a `match`, the `except` of a statement with a `finally`, the `else` of one without, and a `finally`: the facts hold the thirteen as enclosures, each inside the one before, and the import names the last. What it stands in is asked of the facts, and then of an import at the top level.
///
/// Expected behavior:
/// - its bodies are the class, the method and the function, in that order;
/// - its guards are the ten blocks, in that order, each clause with its statement's `finally` as given;
/// - an import at the top level stands in nothing.
#[test]
fn an_import_s_bodies_and_guards_are_each_in_the_order_that_they_stand() {
    let (class, method, function) = bodies();
    let guards = guards();
    let facts = thirteen_deep(&class, &method, &function, guards);
    let module = Imported::Module {
        module: owned("json"),
        alias: None,
    };
    let import = import(module, Some(12));

    let within = facts.within(import.within);
    let stood: Vec<&Body> = within
        .iter()
        .filter_map(|within| match within {
            Within::Body(body) => Some(body),
            Within::Guard(_) => None,
        })
        .collect();
    let given: Vec<Guard> = within
        .iter()
        .filter_map(|within| match within {
            Within::Guard(guard) => Some(*guard),
            Within::Body(_) => None,
        })
        .collect();

    assert_eq!(stood, [&class, &method, &function]);
    assert_eq!(given, guards);
    assert_eq!(facts.within(None), Vec::<&Within>::new());
}

/// A statement is caught where it stands in a `try` clause that catches, with no body of a function or a method between them.
///
/// Scenario: the thirteen enclosures of the test above, each inside the one before, the first a `try` clause, then a class body, a branch under `TYPE_CHECKING`, an `if`, a method's body and on; whether a statement is caught is asked of the `if`, the class body, the method's body, the last enclosure, an index past them and the top level: with the `try` clause catching every failure, with it catching `ModuleNotFoundError` alone, asked of each class, and with none said to catch.
///
/// Expected behavior:
/// - with the `try` clause catching, a statement in the `if` and one in the class body are caught, the class body passed through, and so where it catches `ModuleNotFoundError` alone and the failure raises it;
/// - where it catches `ModuleNotFoundError` alone and the failure raises a plain `ImportError`, none is caught;
/// - one in the method's body and one in the last enclosure, which the method's and the function's bodies stand around, are not, and neither are one in an enclosure that the facts do not hold and one at the top level;
/// - with no clause catching, none is caught.
#[test]
fn a_statement_is_caught_in_a_catching_try_clause_with_no_function_between() {
    let (class, method, function) = bodies();
    let deep = thirteen_deep(&class, &method, &function, guards());
    let catching = |catches| Facts {
        catching: vec![Catching { clause: 0, catches }],
        ..deep.clone()
    };
    let (every, not_found) = (
        catching(Catches::ImportError),
        catching(Catches::ModuleNotFoundError),
    );
    let asked = [Some(3), Some(1), Some(4), Some(12), Some(13), None];
    let all = |facts: &Facts, raised| asked.map(|innermost| facts.caught(innermost, raised));

    let caught = all(&every, Raised::ImportError);
    let found = all(&not_found, Raised::ModuleNotFoundError);
    let missed = all(&not_found, Raised::ImportError);
    let uncaught = all(&deep, Raised::ModuleNotFoundError);

    assert_eq!(caught, [true, true, false, false, false, false]);
    assert_eq!(found, caught);
    assert_eq!(missed, [false; 6]);
    assert_eq!(uncaught, [false; 6]);
}

/// An extractor gives the version that it was made with.
///
/// Scenario: extractors are made with 0, 7 and the largest number of 32 bits, and each is asked its version.
///
/// Expected behavior:
/// - each gives the number that it was made with, 0, 7 and 4294967295.
#[test]
fn an_extractor_gives_the_version_that_it_was_made_with() {
    let made = [0, 7, u32::MAX].map(Extractor::new);

    let numbers = made.map(Extractor::number);

    assert_eq!(numbers, [0, 7, 4_294_967_295]);
}

/// Places are ordered by their line, then by their column.
///
/// Scenario: four places are put in order: line 2, column 1; line 1, column 9; line 2, column 3; line 1, column 1.
///
/// Expected behavior:
/// - their order is line 1 column 1, line 1 column 9, line 2 column 1, line 2 column 3.
#[test]
fn places_are_ordered_by_their_line_then_by_their_column() {
    let place = |line, column| Place {
        line: NonZeroU32::new(line).unwrap(),
        column: NonZeroU32::new(column).unwrap(),
    };
    let mut places = [place(2, 1), place(1, 9), place(2, 3), place(1, 1)];

    places.sort();

    assert_eq!(places, [place(1, 1), place(1, 9), place(2, 1), place(2, 3)]);
}
