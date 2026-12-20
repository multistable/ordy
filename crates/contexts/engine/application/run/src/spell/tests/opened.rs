// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions asked of a graph opened again: each answered from the top of its files, and each refusal by the part as its command's template writes it, or by `<selector>`.

use std::num::NonZeroU32;

use graph::{Builder, Certainty, Kind, Loads};

use crate::Opened;
use crate::question::{Counted, Question, Sure};
use crate::spell::refused::Refused;

/// Returns a graph opened again: `app.py` imports `shop/cart.py`, surely at import, on its line 2.
fn opened() -> Opened {
    let mut builder = Builder::default();
    builder.file("app.py", Kind::Source);
    builder.file("shop/cart.py", Kind::Source);
    builder.edge(
        "app.py",
        "shop/cart.py",
        Certainty::Certain,
        Loads::AtImport,
        "import statement",
        NonZeroU32::new(2),
    );
    Opened::read(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the question asked of `asked`, with `to` where it is given.
fn asking(asked: &str, to: Option<&str>) -> Question {
    Question {
        asked: asked.to_owned(),
        to: to.map(str::to_owned),
        ..Question::default()
    }
}

/// Returns the refusal's reason, the part that it names, and the first set offered in place of the one refused.
fn part(refused: &Refused) -> (&str, Option<String>, Option<&str>) {
    let refusal = &refused.refusal;
    let option = refusal.details().get("option");
    (
        refusal.reason(),
        option.and_then(|option| option.as_str().map(str::to_owned)),
        refused.nearest.first().map(String::as_str),
    )
}

/// A graph opened again answers each question of its files from their top.
///
/// Scenario: of the graph opened: what `app.py` selects; the witness from `app.py` to the folder `shop`; what `app.py` reaches; and what reaches `shop/cart.py`.
///
/// Expected behavior:
/// - the set selected is `//app.py`, one file;
/// - the witness has one hop, from `app.py` on line 2 to `shop/cart.py`;
/// - `app.py` reaches both files, and both reach `shop/cart.py`, each answer under the selector that asks it.
#[test]
fn a_graph_opened_again_answers_each_question_from_the_top() {
    let graph = opened();

    let selected = graph.select("app.py").unwrap();
    let chain = graph.why(&asking("app.py", Some("shop"))).unwrap();
    let reach = graph.reach(&asking("app.py", None)).unwrap();
    let dependents = graph.dependents(&asking("shop/cart.py", None)).unwrap();

    assert_eq!(
        (selected.selector.as_str(), selected.files.total),
        ("//app.py", 1)
    );
    let hops = chain.witness.unwrap().hops;
    let [hop] = hops.as_slice() else {
        panic!("one hop: {hops:?}");
    };
    assert_eq!(
        (hop.file.as_str(), hop.line, hop.imports.as_str()),
        ("app.py", Some(2), "shop/cart.py")
    );
    assert_eq!(
        (reach.selector.as_str(), reach.files.total),
        ("reach(//app.py)", 2)
    );
    assert_eq!(
        (dependents.selector.as_str(), dependents.files.total),
        ("dependents(//shop/cart.py)", 2)
    );
}

/// A graph opened again lists every member of an answer, files and packages, however many.
///
/// Scenario: `app.py` imports 150 files, `m000.py` to `m149.py`, each of which imports `base.py` and a package of its own, `p000` to `p149`; what `app.py` reaches, what reaches `base.py`, and the set `reach(app.py)` are asked of the graph opened.
///
/// Expected behavior:
/// - each answer lists all 152 files, the first `app.py` and the last `m149.py`, and counts as many;
/// - the reach and the set list all 150 packages, the last `p149`, and count as many; nothing that reaches `base.py` is a package.
#[test]
fn a_graph_opened_again_lists_every_member_of_a_long_answer() {
    let mut builder = Builder::default();
    builder.file("app.py", Kind::Source);
    builder.file("base.py", Kind::Source);
    let import = |from: &str, to: &str, builder: &mut Builder| {
        let (surely, load) = (Certainty::Certain, Loads::AtImport);
        let line = NonZeroU32::new(1);
        builder.edge(from, to, surely, load, "import statement", line);
    };
    for at in 0..150 {
        let file = format!("m{at:03}.py");
        builder.file(&file, Kind::Source);
        import("app.py", &file, &mut builder);
        import(&file, "base.py", &mut builder);
        let package = format!("p{at:03}");
        builder.external(&file, &package, Loads::AtImport, NonZeroU32::new(2));
    }
    let graph = Opened::read(builder.freeze().unwrap().into_bytes()).unwrap();

    let reach = graph.reach(&asking("app.py", None)).unwrap();
    let dependents = graph.dependents(&asking("base.py", None)).unwrap();
    let set = graph.select("reach(app.py)").unwrap();

    let ends = |counted: &Counted| {
        let name = |member: Option<&(String, Sure)>| member.map(|(name, _)| name.clone());
        assert_eq!(counted.listed.len(), counted.total);
        (
            counted.total,
            name(counted.listed.first()),
            name(counted.listed.last()),
        )
    };
    let files = (152, Some("app.py".into()), Some("m149.py".into()));
    let packages = (150, Some("p000".into()), Some("p149".into()));
    for answer in [&reach, &set] {
        assert_eq!(ends(&answer.files), files);
        assert_eq!(ends(&answer.packages), packages);
    }
    assert_eq!(ends(&dependents.files), files);
    assert_eq!(ends(&dependents.packages), (0, None, None));
}

/// A question refused of a graph opened again is its command's refusal, naming its part as the command does, and a selector asked by itself `<selector>`.
///
/// Scenario: of the graph opened, whose one file of `shop` is `shop/cart.py`: `shop/crat.py` is given to `select`, as the second set of `why`, to `reach` and to `dependents`; `reach(` to `select`; and the point `soon` to `why`.
///
/// Expected behavior:
/// - `shop/crat.py` is `names_nothing` of `<selector>`, `--to`, `<from>` and `<to>` in turn, with `//shop/cart.py` offered first;
/// - `reach(` is `invalid_selector` of `<selector>` and `soon` `invalid_point` of `--when`, neither with an offer.
#[test]
fn a_question_refused_of_a_graph_opened_again_names_its_part() {
    let graph = opened();
    let typo = "shop/crat.py";
    let soon = Question {
        when: Some("soon".to_owned()),
        ..asking("app.py", Some("shop"))
    };

    let nothing = [
        graph.select(typo).unwrap_err(),
        graph.why(&asking("app.py", Some(typo))).unwrap_err(),
        graph.reach(&asking(typo, None)).unwrap_err(),
        graph.dependents(&asking(typo, None)).unwrap_err(),
    ];
    let unread = graph.select("reach(").unwrap_err();
    let no_point = graph.why(&soon).unwrap_err();

    for (refused, option) in nothing.iter().zip(["<selector>", "--to", "<from>", "<to>"]) {
        let named = Some(option.to_owned());
        assert_eq!(
            part(refused),
            ("names_nothing", named, Some("//shop/cart.py"))
        );
    }
    assert_eq!(
        part(&unread),
        ("invalid_selector", Some("<selector>".to_owned()), None)
    );
    assert_eq!(
        part(&no_point),
        ("invalid_point", Some("--when".to_owned()), None)
    );
}
