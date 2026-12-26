// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `query` through the public surface: what the stand-in answers to every line that it states, and its goldens in both forms.
//!
//! [`planted`] gives the stand-in that [`crate::profile::program`] holds
//! the answers of the query in. Its goldens stand beside those of the
//! other questions, in `goldens/questions/`, written again only on
//! purpose, with `GOLDENS=overwrite`.

use formats::SET_SCHEMA;
use ordy_cli::{Form, Stream, answer};
use run::{Counted, Found, Given, InMemory, Members, Part, Sure, Unasked};
use serde_json::Value;

use super::{AT, HERE, asking, golden, kept, nothing, words};

/// The selector of the leaf's second example: what `app.py` can load at import, but `app.py`.
const LOADED: &str = "reach(app.py, when=at-import) except app.py";

/// Returns `members`, each named and with how surely.
fn listed(members: &[(&str, Sure)]) -> Counted {
    Counted::of(
        members
            .iter()
            .map(|(name, sure)| ((*name).to_owned(), *sure))
            .collect(),
    )
}

/// Returns the set named `selector`, which holds `files` and `packages`, found of `asked`.
fn set(
    selector: &str,
    files: &[(&str, Sure)],
    packages: &[(&str, Sure)],
    asked: Option<&str>,
) -> Members {
    Members {
        selector: selector.to_owned(),
        when: "mentioned".to_owned(),
        files: listed(files),
        packages: listed(packages),
        unresolved: None,
        found: Found {
            asked: asked.map(str::to_owned),
            to: None,
            given: Given::default(),
        },
    }
}

/// Returns `engine` with what it answers to each line that `query` states, and to each next action of those lines, from the current folder: `app.py` names itself, what it loads at import is `shop/cart.py` for sure, `shop/tax.py` perhaps and `httpx`; `units(app.py)` names units, `missing:` missing names, and `nope.py` nothing, its nearest file `app.py`.
pub(crate) fn planted(engine: InMemory) -> InMemory {
    let app = || {
        Ok(set(
            "//app.py",
            &[("app.py", Sure::Certain)],
            &[],
            Some("//app.py"),
        ))
    };
    engine
        .with_query(HERE, asking("app.py", &[]), app())
        .with_query(HERE, asking("//app.py", &[]), app())
        .with_query(
            HERE,
            asking(LOADED, &[]),
            Ok(set(
                "reach(//app.py, when=at-import) except //app.py",
                &[
                    ("shop/cart.py", Sure::Certain),
                    ("shop/tax.py", Sure::Possible),
                ],
                &[("httpx", Sure::Certain)],
                None,
            )),
        )
        .with_query(
            HERE,
            asking("units(app.py)", &[]),
            Err(Unasked::HoldsUnits {
                selector: "units(//app.py)".to_owned(),
            }),
        )
        .with_query(
            HERE,
            asking("missing:", &[]),
            Err(Unasked::HoldsMissing {
                selector: "missing:".to_owned(),
            }),
        )
        .with_query(
            HERE,
            asking("nope.py", &[]),
            Err(nothing(Part::Asked, &["//nope.py"])),
        )
        .with_query(HERE, asking("tag:core", &[]), Err(kept(Part::Asked)))
}

/// The cases of the goldens: each name, its words, its exit, and whether it is a refusal.
const CASES: [(&str, &[&str], u8, bool); 2] = [
    ("query", &["query", LOADED], 0, false),
    ("query-holds-units", &["query", "units(app.py)"], 6, true),
];

/// Every answer of `query` is its golden, in the form of the line and in the rendering, with the exit and the stream that the page gives.
///
/// Scenario: on the program's tree over the stand-in, two cases are answered twice, as they are and with `--human`: the set that a selector of a reach less its argument names, and a selector of units, which is refused; each text is compared with its golden.
///
/// Expected behavior:
/// - the line is the golden under `goldens/questions/json/`, and the rendering the golden under `goldens/questions/human/`, to the byte;
/// - the result exits `0` and the refusal `6`, in both forms; the line goes to standard output, and the rendering to standard output for the result and to standard error for the refusal;
/// - the result is valid against `set.v2.json`.
#[test]
fn every_answer_of_the_leaf_query_is_its_golden_in_both_forms() {
    let tree = crate::profile::program();
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let mut differ = Vec::new();

    for (case, line, exit, refusal) in CASES {
        for form in [Form::Json, Form::Human] {
            let mut line: Vec<String> = line.iter().map(|word| (*word).to_owned()).collect();
            if form == Form::Human {
                line.extend(words("--human"));
            }
            let answered = answer(&tree, &line, None, AT);
            let stream = if form == Form::Human && refusal {
                Stream::Error
            } else {
                Stream::Output
            };
            assert_eq!(
                (answered.exit(), answered.stream()),
                (exit, stream),
                "{case}"
            );
            let path = golden(case, form);
            if overwrite {
                std::fs::write(&path, answered.text()).unwrap();
            } else if std::fs::read_to_string(&path).ok().as_deref()
                != Some(answered.text().as_str())
            {
                differ.push(path.display().to_string());
            }
        }
    }

    assert!(
        differ.is_empty(),
        "These goldens differ from what the leaf answers: {differ:#?}. Read the change, then run with `GOLDENS=overwrite` to write them again."
    );
    let line = std::fs::read_to_string(golden("query", Form::Json)).unwrap();
    let result = serde_json::from_str::<Value>(&line).unwrap()["result"].clone();
    let schema = serde_json::from_str::<Value>(SET_SCHEMA).unwrap();
    assert!(
        jsonschema::validator_for(&schema)
            .unwrap()
            .is_valid(&result)
    );
}
