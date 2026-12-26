// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaves `why`, `reach` and `dependents` through the public surface: what the stand-in answers to every line that they state, their goldens in both forms, and the page's example lines; `questions/query.rs`, the leaf `query`.
//!
//! [`planted`] gives the stand-in that [`crate::profile::program`] holds
//! the answers of the questions in. `goldens/questions/json/<case>.json`
//! holds the one line and `goldens/questions/human/<case>.txt` the
//! rendering, written again only on purpose, with `GOLDENS=overwrite`.

use std::path::PathBuf;

use formats::{CHAIN_SCHEMA, SET_SCHEMA};
use ordy_cli::{Form, Stream, answer};
use run::{
    Because, Chain, Counted, Found, Given, Hop, HopWord, InMemory, Members, Part, Posed, Question,
    Sure, Unasked, UnresolvedCalls, Witness,
};
use serde_json::Value;

pub(crate) mod query;

/// The specification's page on the questions, whose two example lines are goldens.
const PAGE: &str = include_str!("../../../../../docs/spec/questions.md");

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// The current folder, as the stand-in keys what it answers.
const HERE: &str = ".";

/// Returns the question of `asked`, with `options`, each an option's name less its `--` and its value.
fn asking(asked: &str, options: &[(&str, &str)]) -> Question {
    let given = |name: &str| {
        options
            .iter()
            .find(|(option, _)| *option == name)
            .map(|(_, value)| (*value).to_owned())
    };
    Question {
        asked: asked.to_owned(),
        to: given("to"),
        when: given("when"),
        avoiding: given("avoiding"),
        only: given("only"),
        exclude: given("exclude"),
    }
}

/// Returns what was found of the sets `asked` and `to`, each a node as a selector writes it.
fn found(asked: Option<&str>, to: Option<&str>) -> Found {
    Found {
        asked: asked.map(str::to_owned),
        to: to.map(str::to_owned),
        given: Given::default(),
    }
}

/// Returns the parts given beside the sets: the point `when`, where it is not `mentioned`, and the set to avoid `avoiding`, each as the program writes it.
fn given(when: &str, avoiding: Option<&str>) -> Given {
    Given {
        when: (when != "mentioned").then(|| when.to_owned()),
        avoiding: avoiding.map(str::to_owned),
        ..Given::default()
    }
}

/// Returns the hop from `file`, at `line`, into `imports`, certain, at import, by an import statement.
fn hop(file: &str, line: Option<u32>, imports: &str) -> Hop {
    Hop {
        file: file.to_owned(),
        line,
        imports: imports.to_owned(),
        sure: Sure::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    }
}

/// Returns the chain of `why app.py --to app.py` up to `when`: a certain witness of no hop, since `app.py` is in both sets; the point is carried where it is not `mentioned`.
fn itself(when: &str) -> Chain {
    Chain {
        from: "//app.py".to_owned(),
        to: "//app.py".to_owned(),
        when: when.to_owned(),
        avoiding: None,
        witness: Some(Witness {
            sure: Sure::Certain,
            weakest: None,
            start: "app.py".to_owned(),
            end: "app.py".to_owned(),
            hops: Vec::new(),
        }),
        unresolved: Some(UnresolvedCalls::default()),
        found: Found {
            given: given(when, None),
            ..found(Some("//app.py"), Some("//app.py"))
        },
    }
}

/// Returns the chain of `why app.py --to ext:httpx`: `app.py` loads `shop/cart.py` at its line 3, which loads `httpx` at its line 1, each certain and at import.
fn through() -> Chain {
    Chain {
        from: "//app.py".to_owned(),
        to: "ext:httpx".to_owned(),
        when: "mentioned".to_owned(),
        avoiding: None,
        witness: Some(Witness {
            sure: Sure::Certain,
            weakest: Some(HopWord::AtImport),
            start: "app.py".to_owned(),
            end: "ext:httpx".to_owned(),
            hops: vec![
                hop("app.py", Some(3), "shop/cart.py"),
                hop("shop/cart.py", Some(1), "ext:httpx"),
            ],
        }),
        unresolved: Some(UnresolvedCalls::default()),
        found: found(Some("//app.py"), Some("ext:httpx")),
    }
}

/// Returns the members of `selector` up to `when`, found of `asked`: `app.py` and `shop/cart.py` certain, `shop/tax.py` possible, and the package `httpx` certain.
fn members(selector: &str, when: &str, asked: Option<&str>) -> Members {
    Members {
        selector: selector.to_owned(),
        when: when.to_owned(),
        files: Counted::of(vec![
            ("app.py".to_owned(), Sure::Certain),
            ("shop/cart.py".to_owned(), Sure::Certain),
            ("shop/tax.py".to_owned(), Sure::Possible),
        ]),
        packages: Counted::of(vec![("httpx".to_owned(), Sure::Certain)]),
        unresolved: Some(UnresolvedCalls::default()),
        found: Found {
            given: given(when, None),
            ..found(asked, None)
        },
    }
}

/// Returns what the program answers to `dependents app.py --only kind:source` on the page's tree: `app.py` alone, certain, and no package.
fn sources() -> Members {
    Members {
        selector: "dependents(//app.py) intersect kind:source".to_owned(),
        when: "mentioned".to_owned(),
        files: Counted::of(vec![("app.py".to_owned(), Sure::Certain)]),
        packages: Counted::of(Vec::new()),
        unresolved: Some(UnresolvedCalls::default()),
        found: Found {
            given: Given {
                only: Some("kind:source".to_owned()),
                ..Given::default()
            },
            ..found(Some("//app.py"), None)
        },
    }
}

/// Returns the refusal of a set, given as `part`, whose name `//nope.py` names nothing, offering `//app.py` in its place, its nearest file, in the question `posed`, as the program writes it.
fn nothing(part: Part, posed: &[&str]) -> Unasked {
    let mut parts = posed.iter().map(|part| (*part).to_owned());
    Unasked::NamesNothing {
        part,
        selector: "//nope.py".to_owned(),
        name: "//nope.py".to_owned(),
        nearest: vec!["//app.py".to_owned()],
        posed: Box::new(Posed {
            asked: parts.next().unwrap_or_default(),
            to: parts.next(),
            given: Given::default(),
        }),
    }
}

/// Returns the refusal of the selector `tag:core`, given as `part`.
fn kept(part: Part) -> Unasked {
    Unasked::NoSelector {
        part,
        at: 0,
        why: Because::words("the prefix `tag:` is kept for a later version"),
    }
}

/// Returns the refusal of the point `soon`.
fn soon() -> Unasked {
    Unasked::NoPoint {
        value: "soon".to_owned(),
    }
}

/// Returns `engine` with what it answers to each line that `why` states, and to each next action of those lines.
fn why(engine: InMemory) -> InMemory {
    let to = |to: &str| asking("app.py", &[("to", to)]);
    let at_import = [("to", "app.py"), ("when", "at-import")];
    engine
        .with_why(HERE, to("app.py"), Ok(itself("mentioned")))
        .with_why(HERE, asking("app.py", &at_import), Ok(itself("at-import")))
        .with_why(HERE, to("ext:httpx"), Ok(through()))
        .with_why(
            HERE,
            to("nope.py"),
            Err(nothing(Part::To, &["//app.py", "//nope.py"])),
        )
        .with_why(
            HERE,
            asking("//app.py", &[("to", "//app.py")]),
            Ok(itself("mentioned")),
        )
        .with_why(HERE, to("tag:core"), Err(kept(Part::To)))
        .with_why(
            HERE,
            asking("app.py", &[("to", "app.py"), ("when", "soon")]),
            Err(soon()),
        )
        .with_why(
            HERE,
            asking(
                "//app.py",
                &[("to", "ext:httpx"), ("avoiding", "//shop/cart.py")],
            ),
            Ok(Chain {
                avoiding: Some("//shop/cart.py".to_owned()),
                witness: None,
                found: Found {
                    given: given("mentioned", Some("//shop/cart.py")),
                    ..found(Some("//app.py"), Some("ext:httpx"))
                },
                ..through()
            }),
        )
}

/// Returns `engine` with what it answers to each line that `reach` states, and to each next action of those lines.
fn reached(engine: InMemory) -> InMemory {
    engine
        .with_reach(
            HERE,
            asking("app.py", &[]),
            Ok(members("reach(//app.py)", "mentioned", Some("//app.py"))),
        )
        .with_reach(
            HERE,
            asking("app.py", &[("when", "at-import")]),
            Ok(members(
                "reach(//app.py, when=at-import)",
                "at-import",
                Some("//app.py"),
            )),
        )
        .with_reach(
            HERE,
            asking("//app.py", &[]),
            Ok(members("reach(//app.py)", "mentioned", Some("//app.py"))),
        )
        .with_reach(
            HERE,
            asking("//app.py", &[("avoiding", "//shop/cart.py")]),
            Ok(Members {
                found: Found {
                    given: given("mentioned", Some("//shop/cart.py")),
                    ..found(Some("//app.py"), None)
                },
                ..members(
                    "reach(//app.py, avoiding=//shop/cart.py)",
                    "mentioned",
                    Some("//app.py"),
                )
            }),
        )
        .with_reach(
            HERE,
            asking("nope.py", &[]),
            Err(nothing(Part::Asked, &["//nope.py"])),
        )
        .with_reach(HERE, asking("tag:core", &[]), Err(kept(Part::Asked)))
        .with_reach(HERE, asking("app.py", &[("when", "soon")]), Err(soon()))
}

/// Returns `engine` with what it answers to each line that `dependents` states, and to each next action of those lines; the golden's line, `--only kind:source`, as [`sources`] gives it.
fn depending(engine: InMemory) -> InMemory {
    let dependents = |selector: &str| Ok(members(selector, "mentioned", Some("//app.py")));
    engine
        .with_dependents(
            HERE,
            asking("app.py", &[]),
            dependents("dependents(//app.py)"),
        )
        .with_dependents(
            HERE,
            asking("app.py", &[("only", "kind:source")]),
            Ok(sources()),
        )
        .with_dependents(
            HERE,
            asking("//app.py", &[]),
            dependents("dependents(//app.py)"),
        )
        .with_dependents(
            HERE,
            asking("ext:httpx", &[]),
            dependents("dependents(ext:httpx)"),
        )
        .with_dependents(
            HERE,
            asking("//app.py", &[("when", "at-import")]),
            Ok(members(
                "dependents(//app.py, when=at-import)",
                "at-import",
                Some("//app.py"),
            )),
        )
        .with_dependents(
            HERE,
            asking("ext:httpx", &[("avoiding", "//shop/cart.py")]),
            Ok(Members {
                found: Found {
                    given: given("mentioned", Some("//shop/cart.py")),
                    ..found(None, None)
                },
                ..members(
                    "dependents(ext:httpx, avoiding=//shop/cart.py)",
                    "mentioned",
                    None,
                )
            }),
        )
        .with_dependents(
            HERE,
            asking("nope.py", &[]),
            Err(nothing(Part::Asked, &["//nope.py"])),
        )
        .with_dependents(HERE, asking("tag:core", &[]), Err(kept(Part::Asked)))
        .with_dependents(HERE, asking("app.py", &[("when", "soon")]), Err(soon()))
}

/// Returns `engine` with the answers of the questions that the leaves `why`, `reach` and `dependents` state, and that their next actions ask, from the current folder: `app.py` and `shop/cart.py` load `httpx` at import, `shop/tax.py` perhaps, and `nope.py` names nothing, its nearest file `app.py`.
pub(crate) fn planted(engine: InMemory) -> InMemory {
    depending(reached(why(engine)))
}

/// Returns `line` as the words of a command line.
fn words(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens/questions");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// The cases of the goldens: each name, its line, its exit, and whether it is a refusal.
const CASES: [(&str, &str, u8, bool); 6] = [
    ("why-chain", "why app.py --to ext:httpx", 0, false),
    ("why-itself", "why app.py --to app.py", 0, false),
    (
        "why-no-route",
        "why //app.py --to ext:httpx --avoiding //shop/cart.py",
        0,
        false,
    ),
    ("reach", "reach app.py --when at-import", 0, false),
    (
        "dependents",
        "dependents app.py --only kind:source",
        0,
        false,
    ),
    ("reach-names-nothing", "reach nope.py", 6, true),
];

/// Every answer of the three leaves is its golden, in the form of the line and in the rendering, with the exit and the stream that the page gives.
///
/// Scenario: on the program's tree over the stand-in, six cases are answered twice, as they are and with `--human`: a chain of two hops, a chain of no hop, no route, a reach up to `at-import`, dependents kept to source files, and a set that names nothing; each text is compared with its golden.
///
/// Expected behavior:
/// - the line is the golden under `goldens/questions/json/`, and the rendering the golden under `goldens/questions/human/`, to the byte;
/// - each result exits `0`, whether a route is found or not, and the refusal `6`, in both forms;
/// - the line goes to standard output, and the rendering to standard output for a result and to standard error for the refusal.
#[test]
fn every_answer_of_the_three_leaves_is_its_golden_in_both_forms() {
    let tree = crate::profile::program();
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let mut differ = Vec::new();

    for (case, line, exit, refusal) in CASES {
        for form in [Form::Json, Form::Human] {
            let mut line = words(line);
            if form == Form::Human {
                line.push("--human".to_owned());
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
        "These goldens differ from what the leaves answer: {differ:#?}. Read the change, then run with `GOLDENS=overwrite` to write them again."
    );
}

/// The two example lines of the page are the goldens of a chain and of a reach, and each result is valid against its committed schema.
///
/// Scenario: the page's example of `why` and its example of `reach` are sought in the goldens of `ordy why app.py --to ext:httpx` and `ordy reach app.py --when at-import`, and each golden's result is held against the committed schema of its format.
///
/// Expected behavior:
/// - each golden is one line, ended by its line feed;
/// - the page holds each golden line, whole;
/// - the chain's result is valid against `chain.v1.json`, and the reach's against `set.v2.json`.
#[test]
fn the_two_example_lines_of_the_page_are_the_goldens_of_a_chain_and_a_reach() {
    for case in ["why-chain", "reach"] {
        let line = std::fs::read_to_string(golden(case, Form::Json)).unwrap();

        assert_eq!(line.find('\n'), Some(line.len() - 1), "{case}");
        assert!(
            PAGE.contains(line.as_str()),
            "the page does not hold the line of `{case}`"
        );
    }
    let result = |case: &str| -> Value {
        let line = std::fs::read_to_string(golden(case, Form::Json)).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()["result"].clone()
    };
    let valid = |schema: &str, case: &str| {
        serde_json::from_str::<Value>(schema).is_ok_and(|schema| {
            jsonschema::validator_for(&schema)
                .is_ok_and(|validator| validator.is_valid(&result(case)))
        })
    };
    assert!(valid(CHAIN_SCHEMA, "why-chain"));
    assert!(valid(SET_SCHEMA, "reach"));
}
