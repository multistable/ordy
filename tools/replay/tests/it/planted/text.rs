// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector given as its text in a first layer: read as the selector page's written form says, from the case's top, and refused where it is no selector or an atom of it names nothing.

use model::Model;

use super::given::{pages, planted};
use crate::case::checked;

/// The planted case, its reach's selector made `text`, checked on the model,
/// as its failures.
fn failures(text: &str) -> Vec<String> {
    let case = planted(
        r#"selector = { reach = ["a.py"] }"#,
        &format!("selector = {text:?}"),
    );
    checked("planted.md", &case, &Model, &pages())
        .err()
        .unwrap_or_default()
}

/// A selector given as its text names the set that the written form says.
///
/// Scenario: the planted set, the three files of its graph, is named by the reach of `a.py`, by its path from the top, by the folder of the top, by a glob, and by an operation of two calls with options; then by the reach of `b.py`, which names two of the three.
///
/// Expected behavior:
/// - each of the first five holds;
/// - the last is a failure.
#[test]
fn a_selector_given_as_text_names_the_set_that_the_written_form_says() {
    for text in [
        "reach(a.py)",
        "reach(//a.py)",
        "//",
        "*.py",
        "reach(a.py, avoiding=c.py) union importers(c.py, when=loaded)",
    ] {
        assert_eq!(failures(text), Vec::<String>::new(), "{text}");
    }
    assert_eq!(failures("reach(b.py)").len(), 1);
}

/// A text that is no selector is a failure at its line, with the byte and the reason.
///
/// Scenario: the planted set is named by `reach(a.py`, by `a.py unoin b.py`, and by two different operators with no parentheses.
///
/// Expected behavior:
/// - each fails once, at the set's line, 24, with the byte at which the text is refused and why.
#[test]
fn a_text_that_is_no_selector_is_a_failure_with_its_byte_and_reason() {
    for (text, at, why) in [
        ("reach(a.py", 10, "NotClosed"),
        ("a.py unoin b.py", 5, r#"Unknown(Operator, "unoin")"#),
        (
            "a.py union b.py except c.py",
            16,
            r#"Mixed("(//a.py union //b.py) except //c.py", "//a.py union (//b.py except //c.py)")"#,
        ),
    ] {
        assert_eq!(
            failures(text),
            [format!(
                "planted.md:24: `{text}` is refused at its byte {at}: {why}."
            )]
        );
    }
}

/// An atom of a text that names nothing of the layer is a failure at its line, wherever it stands.
///
/// Scenario: the planted set is named by a path, a glob, a unit and an external package that no graph of the layer holds, alone, and by selectors that hold one as the second operand of each operation, as the argument of each call, and as a set to avoid.
///
/// Expected behavior:
/// - each fails once, at the set's line, 24, with the atom and what it names none of.
#[test]
fn an_atom_of_a_text_that_names_nothing_is_a_failure_wherever_it_stands() {
    for (text, atom, what) in [
        ("d.py", "d.py", "file"),
        ("x/*.py", "x/*.py", "file"),
        ("unit:app", "app", "unit"),
        ("ext:httpx", "httpx", "external package"),
        ("a.py union d.py", "d.py", "file"),
        ("a.py intersect d.py", "d.py", "file"),
        ("a.py except d.py", "d.py", "file"),
        ("reach(d.py)", "d.py", "file"),
        ("dependents(d.py)", "d.py", "file"),
        ("imports(d.py)", "d.py", "file"),
        ("importers(d.py)", "d.py", "file"),
        ("units(d.py)", "d.py", "file"),
        ("files(d.py)", "d.py", "file"),
        ("reach(a.py, avoiding=d.py)", "d.py", "file"),
        ("dependents(a.py, avoiding=d.py)", "d.py", "file"),
    ] {
        assert_eq!(
            failures(text),
            [format!(
                "planted.md:24: `{atom}` is no {what} of any graph of the layer, so it names nothing."
            )],
            "{text}"
        );
    }
}

/// A unit of a text names a unit of the layer by its name or by a glob, and a unit that the layer lacks names nothing beside one that it has.
///
/// Scenario: the planted graph is given the unit `src/app` of its three files, and the planted set is named by the unit's name, by a glob of it, and by the glob `lib/*`.
///
/// Expected behavior:
/// - the first two hold;
/// - the last fails as no unit.
#[test]
fn a_unit_of_a_text_is_one_of_the_layer_by_its_name_or_a_glob() {
    let failed = |text: &str| {
        let case = planted(
            r#"selector = { reach = ["a.py"] }"#,
            &format!("selector = {text:?}"),
        );
        let files = r#"files = ["a.py", "b.py", "c.py"]"#;
        let case = case.replacen(
            files,
            &format!("{files}\nunits = {{ \"src/app\" = [\"a.py\", \"b.py\", \"c.py\"] }}"),
            1,
        );
        checked("planted.md", &case, &Model, &pages())
            .err()
            .unwrap_or_default()
    };

    assert_eq!(failed("unit:src/app"), Vec::<String>::new());
    assert_eq!(failed("unit:src/*"), Vec::<String>::new());
    assert_eq!(
        failed("unit:lib/*"),
        ["planted.md:25: `lib/*` is no unit of any graph of the layer, so it names nothing."]
    );
}
