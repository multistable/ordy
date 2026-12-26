// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file that writes each list that minor 1 of the codec appends, with its
//! facts built by hand as an extractor would read them, and its SHA-256 as
//! `shasum -a 256` gives it for the same bytes.

use super::plugin::at;
use crate::{
    Autouse, Body, Chain, Change, ContentId, Defined, Definition, Enclosure, Extent, Extractor,
    Facts, Fixture, FixtureName, FixtureValue, Header, Import, Imported, Literal, Names, Origin,
    ParseStatus, Pragma, Request, Requested, Within,
};

/// A module that writes a dotted string, a chain, a fixture, each way of
/// requesting one, a plugin list and a pragma.
pub(super) const CONFTEST: &str = r#"import pytest
from app import models

pytest_plugins = "app.plugin"


@pytest.fixture(name="db", autouse=True)
def database(tmp_path):
    return models.store.open("app.config")  # tool: loads(app.config, app.store)


@pytest.mark.usefixtures("db", "log")
def test_load(db, retries=3):
    request = db
    request.getfixturevalue(db)
"#;

/// The SHA-256 of [`CONFTEST`]'s 335 bytes.
pub(super) const CONFTEST_ID: &str =
    "43e969f7c8c0732433be85b3ea3d6c344605b11884cdc2a2b66f7dc4f75bc9c6";

/// Returns a text of `text`.
fn owned(text: &str) -> String {
    text.to_owned()
}

/// Returns a function's body, standing in nothing.
fn body(name: &str) -> Enclosure {
    Enclosure {
        within: Within::Body(Body::Function { name: owned(name) }),
        inside: None,
    }
}

/// Returns a request of the parameter `name`, at `column` of `line`, in the
/// body of enclosure `within`, with no default.
fn parameter(name: &str, line: u32, column: u32, within: u32) -> Request {
    Request {
        requested: Requested::Parameter {
            name: owned(name),
            defaulted: false,
        },
        place: at(line, column),
        within: Some(within),
    }
}

/// Returns what minor 0 holds of [`CONFTEST`]: two bodies, three
/// definitions and two imports.
pub(super) fn written() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(7),
            content: ContentId::of(CONFTEST.as_bytes()),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: vec![body("database"), body("test_load")],
        definitions: [
            (Defined::Assignment, "pytest_plugins", 4, 1),
            (Defined::Function, "database", 8, 5),
            (Defined::Function, "test_load", 13, 5),
        ]
        .map(|(defined, name, line, column)| Definition {
            defined,
            name: owned(name),
            place: at(line, column),
            within: None,
        })
        .into(),
        imports: vec![
            Import {
                imported: Imported::Module {
                    module: owned("pytest"),
                    alias: None,
                },
                place: at(1, 1),
                within: None,
                lazy: false,
                used_while_loading: Some(at(7, 2)),
            },
            Import {
                imported: Imported::Name {
                    origin: Origin::Absolute {
                        module: owned("app"),
                    },
                    name: owned("models"),
                    alias: None,
                },
                place: at(2, 1),
                within: None,
                lazy: false,
                used_while_loading: None,
            },
        ],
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

/// Returns [`CONFTEST`]'s facts: what minor 0 holds, each list of minor 1,
/// and the place of its pragma, at the top level.
pub(super) fn conftest() -> Facts {
    Facts {
        strings: vec![
            Literal {
                text: owned("app.plugin"),
                place: at(4, 18),
                within: None,
            },
            Literal {
                text: owned("app.config"),
                place: at(9, 30),
                within: Some(0),
            },
        ],
        chains: [
            ("pytest.fixture", 7, 2, None),
            ("models.store.open", 9, 12, Some(0)),
            ("pytest.mark.usefixtures", 12, 2, None),
        ]
        .map(|(text, line, column, within)| Chain {
            text: owned(text),
            place: at(line, column),
            within,
        })
        .into(),
        fixtures: vec![Fixture {
            function: owned("database"),
            decorator: Some(owned("pytest.fixture")),
            name: FixtureName::Given(owned("db")),
            autouse: Autouse::True,
            options: Extent::Whole,
            body: 0,
            place: at(8, 5),
            within: None,
        }],
        requests: vec![
            parameter("tmp_path", 8, 14, 0),
            Request {
                requested: Requested::UseFixtures {
                    called: Some(owned("pytest.mark.usefixtures")),
                    names: vec![owned("db"), owned("log")],
                    extent: Extent::Whole,
                },
                place: at(12, 2),
                within: None,
            },
            parameter("db", 13, 15, 1),
            Request {
                requested: Requested::Parameter {
                    name: owned("retries"),
                    defaulted: true,
                },
                ..parameter("retries", 13, 19, 1)
            },
            Request {
                requested: Requested::Value {
                    called: Some(owned("request.getfixturevalue")),
                    value: FixtureValue::Computed,
                },
                place: at(15, 5),
                within: Some(1),
            },
        ],
        pytest_plugins: vec![Names {
            place: at(4, 1),
            guards: Vec::new(),
            change: Change::Sets,
            names: vec![owned("app.plugin")],
            extent: Extent::Whole,
        }],
        pragmas: vec![Pragma {
            tool: owned("tool"),
            verb: owned("loads"),
            arguments: vec![owned("app.config"), owned("app.store")],
            place: at(9, 45),
        }],
        pragmas_within: vec![None],
        ..written()
    }
}
