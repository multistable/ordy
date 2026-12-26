// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of the questions' answers: a witness, no route, and a list of members cut at 100 (6.1 of `docs/spec/questions.md`).

use std::sync::Arc;

use ::run::{
    Chain, Counted, Found, Hop, HopWord, InMemory, Members, Question, Sure, UnresolvedCalls,
    Witness,
};

use crate::{answer, tree};

/// Returns the rendering of the program's tree over `engine` for `words`, with `--human`.
fn rendered(engine: InMemory, words: &[&str]) -> String {
    let mut words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
    words.push("--human".to_owned());
    answer(&tree(Arc::new(engine)), &words, None, "1.2.3").text()
}

/// Returns the question of `a.py`, with the second set `to` where one is given.
fn asking(to: Option<&str>) -> Question {
    Question {
        asked: "a.py".to_owned(),
        to: to.map(str::to_owned),
        ..Question::default()
    }
}

/// A witness is rendered as its strength and its weakest hop word, then a line for each hop; no witness as no route up to the point.
///
/// Scenario: `why a.py --to ext:httpx` is answered with a possible witness of two hops: from `a.py` at line 3 to `b.py`, possible, later, by `parent package`; then from `b.py`, keeping no line, to `ext:httpx`, certain, at import, by `import statement`. `why a.py --to c.py` is answered with no witness, up to `mentioned`, and `why a.py --to c.py --avoiding b.py` with none, avoiding `//b.py`.
///
/// Expected behavior:
/// - the first renders as `a possible chain, its weakest hop later`, then `  a.py:3 -> b.py (possible, later, parent package)` and `  b.py -> ext:httpx (certain, at import, import statement)`;
/// - the second renders as `no route from //a.py to //c.py, up to mentioned`;
/// - the third names the set avoided: `no route from //a.py to //c.py, up to mentioned, avoiding //b.py`.
#[test]
fn a_witness_renders_as_its_strength_and_a_line_for_each_hop() {
    let hop = |file: &str, line, imports: &str, sure, when, mechanism: &str| Hop {
        file: file.to_owned(),
        line,
        imports: imports.to_owned(),
        sure,
        when,
        mechanism: mechanism.to_owned(),
    };
    let chain = |to: &str, witness| Chain {
        from: "//a.py".to_owned(),
        to: to.to_owned(),
        when: "mentioned".to_owned(),
        avoiding: None,
        witness,
        unresolved: None,
        found: Found::default(),
    };
    let witness = Witness {
        sure: Sure::Possible,
        weakest: Some(HopWord::Later),
        start: "a.py".to_owned(),
        end: "ext:httpx".to_owned(),
        hops: vec![
            hop(
                "a.py",
                Some(3),
                "b.py",
                Sure::Possible,
                HopWord::Later,
                "parent package",
            ),
            hop(
                "b.py",
                None,
                "ext:httpx",
                Sure::Certain,
                HopWord::AtImport,
                "import statement",
            ),
        ],
    };
    let engine = || {
        InMemory::new()
            .with_why(
                ".",
                asking(Some("ext:httpx")),
                Ok(chain("ext:httpx", Some(witness.clone()))),
            )
            .with_why(".", asking(Some("c.py")), Ok(chain("//c.py", None)))
            .with_why(
                ".",
                Question {
                    avoiding: Some("b.py".to_owned()),
                    ..asking(Some("c.py"))
                },
                Ok(Chain {
                    avoiding: Some("//b.py".to_owned()),
                    ..chain("//c.py", None)
                }),
            )
    };

    assert_eq!(
        rendered(engine(), &["why", "a.py", "--to", "ext:httpx"]),
        "a possible chain, its weakest hop later\n  a.py:3 -> b.py (possible, later, parent package)\n  b.py -> ext:httpx (certain, at import, import statement)\n"
    );
    assert_eq!(
        rendered(engine(), &["why", "a.py", "--to", "c.py"]),
        "no route from //a.py to //c.py, up to mentioned\n"
    );
    assert_eq!(
        rendered(
            engine(),
            &["why", "a.py", "--to", "c.py", "--avoiding", "b.py"]
        ),
        "no route from //a.py to //c.py, up to mentioned, avoiding //b.py
"
    );
}

/// A list of members is rendered as its counts and a line for each member it names, the possible ones marked, then how many more it holds.
///
/// Scenario: `reach a.py` is answered with 102 files, `f000.py` to `f101.py`, the first possible and the rest certain, and the package `httpx`, possible.
///
/// Expected behavior:
/// - the rendering opens with the selector, then `102 files, 101 of them certain`;
/// - `  f000.py (possible)` and `  f001.py` follow, and the list shows 100 files, then `  … and 2 more`;
/// - it ends with `1 package, 0 of them certain` and `  httpx (possible)`.
#[test]
fn a_list_of_members_renders_as_its_counts_and_a_line_for_each_member() {
    let files = (0..102)
        .map(|at| {
            let sure = if at == 0 {
                Sure::Possible
            } else {
                Sure::Certain
            };
            (format!("f{at:03}.py"), sure)
        })
        .collect::<Vec<_>>();
    let members = Members {
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Counted::of(files),
        packages: Counted::of(vec![("httpx".to_owned(), Sure::Possible)]),
        unresolved: None,
        found: Found::default(),
    };
    let engine = InMemory::new().with_reach(".", asking(None), Ok(members));

    let rendering = rendered(engine, &["reach", "a.py"]);

    assert!(
        rendering.starts_with(
            "reach(//a.py)\n102 files, 101 of them certain\n  f000.py (possible)\n  f001.py\n"
        ),
        "{rendering}"
    );
    assert!(
        rendering.contains("  f099.py\n  … and 2 more\n"),
        "{rendering}"
    );
    assert!(!rendering.contains("f100.py"), "{rendering}");
    assert!(
        rendering.ends_with("1 package, 0 of them certain\n  httpx (possible)\n"),
        "{rendering}"
    );
}

/// A question's answer counts the unresolved calls that it leaves unchecked on a last line.
///
/// Scenario: `why a.py --to c.py` is answered with no witness and 7 calls in 1 file left unchecked; `reach a.py` and `dependents a.py` with no member and 1 call in 1 file.
///
/// Expected behavior:
/// - `why` renders `no route …`, then `  not checked: 7 calls in 1 file load a module whose name ordy can't work out; `ordy profile` lists them`;
/// - each of `reach` and `dependents` ends with its packages' count, then `  not checked: 1 call in 1 file loads …`.
#[test]
fn a_question_counts_the_calls_that_it_leaves_unchecked_on_a_last_line() {
    let left = |calls, files| Some(UnresolvedCalls { calls, files });
    let chain = Chain {
        from: "//a.py".to_owned(),
        to: "//c.py".to_owned(),
        when: "mentioned".to_owned(),
        avoiding: None,
        witness: None,
        unresolved: left(7, 1),
        found: Found::default(),
    };
    let none = Counted::of(Vec::new());
    let members = Members {
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: none.clone(),
        packages: none,
        unresolved: left(1, 1),
        found: Found::default(),
    };
    let engine = || {
        InMemory::new()
            .with_why(".", asking(Some("c.py")), Ok(chain.clone()))
            .with_reach(".", asking(None), Ok(members.clone()))
            .with_dependents(".", asking(None), Ok(members.clone()))
    };
    let line = "a module whose name ordy can't work out; `ordy profile` lists them\n";

    let why = rendered(engine(), &["why", "a.py", "--to", "c.py"]);
    let [reach, dependents] =
        ["reach", "dependents"].map(|asked| rendered(engine(), &[asked, "a.py"]));

    assert_eq!(
        why,
        format!(
            "no route from //a.py to //c.py, up to mentioned\n  not checked: 7 calls in 1 file load {line}"
        )
    );
    for members in [reach, dependents] {
        assert!(
            members.ends_with(&format!(
                "0 packages, 0 of them certain\n  not checked: 1 call in 1 file loads {line}"
            )),
            "{members}"
        );
    }
}
