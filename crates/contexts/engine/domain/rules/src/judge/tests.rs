// SPDX-License-Identifier: MIT OR Apache-2.0
//! The evaluator's own paths, each held against the judgment it gives without them: the unit graph asked first, against the closure on files alone (6.1 of `docs/spec/rules.md`); and a rule set judged at once, its sets, members, closures, walks back and proofs shared, with cuts and without, against each rule judged alone, and a forbid with a cut, judged by its walk back and searches, against a closure of its view without the cut; and the cost by which a check chooses how to count its forbids (7.16).

use graph::{
    Builder, Certainty, Cut, Followed, Graph, Head, Kind, Loads, Node, Point, Selector, Snapshot,
};
use model::laws::Random;

use super::asked::Asked;
use super::columns::{Costed, Way};
use super::counted::ways;
use super::whole::{UNIT_GRAPH_PAYS, judged};
use super::{Reading, alone, plan, reaching};
use crate::rule::{Forbids, Form, Grain, Named, Rule, Subject, Universe};
use crate::verdict::{Found, Verdict};

/// The units of a drawn graph, each of three source files and a test file.
const UNITS: [&str; 4] = ["u0", "u1", "u2", "u3"];

/// Returns a graph drawn from `random`: the files of [`UNITS`], each unit
/// with its files, an edge between two files once in a number of times
/// drawn from 6 to 39, possible once in three, and an edge into `requests`
/// from a file once in five.
fn drawn(random: &mut Random) -> Snapshot {
    let mut builder = Builder::default();
    let mut paths = Vec::new();
    for unit in UNITS {
        let files = [0, 1, 2].map(|file| format!("{unit}/f{file}.py"));
        let test = format!("{unit}/test_f.py");
        for path in &files {
            builder.file(path, Kind::Source);
        }
        builder.file(&test, Kind::Test);
        let mut held: Vec<&str> = files.iter().map(String::as_str).collect();
        held.push(&test);
        builder.unit(unit, &held);
        paths.extend(files);
        paths.push(test);
    }
    let sparse = 6 + random.below(34);
    for from in &paths {
        let tos: Vec<&String> = paths
            .iter()
            .filter(|to| *to != from && random.one_in(sparse))
            .collect();
        for to in tos {
            let sure = if random.one_in(3) {
                Certainty::Possible
            } else {
                Certainty::Certain
            };
            builder.edge(from, to, sure, Loads::AtImport, "import statement", None);
        }
        if random.one_in(5) {
            builder.external(from, "requests", Loads::AtImport, None);
        }
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the rules judged on each graph: forbids at both grains on what
/// their members reach and name, two of them of the same members, of files, units and an external package,
/// and acyclic rules at both grains, two of them at the grain of files
/// over sets that share a unit, so that one view judges both by its
/// components, in each universe.
fn rules() -> Vec<Rule> {
    let read = |text: &str| Selector::read(text, "").unwrap();
    let forbids = [
        ("//u0", "//u2", Grain::Files, Forbids::Reaching),
        ("//u0", "//u1", Grain::Files, Forbids::Reaching),
        ("//u0 union //u1", "//u3", Grain::Units, Forbids::Reaching),
        (
            "kind:source",
            "ext:requests",
            Grain::Files,
            Forbids::Reaching,
        ),
        (
            "//u1",
            "//u2 except //u2/f0.py",
            Grain::Files,
            Forbids::Reaching,
        ),
        ("//u1", "//u2", Grain::Units, Forbids::Naming),
    ];
    let mut forms: Vec<Form> = forbids
        .into_iter()
        .map(|(subject, to, grain, forbids)| Form::Forbid {
            subject: Subject {
                set: read(subject),
                grain,
            },
            to: read(to),
            forbids,
            avoiding: None,
            granted: Vec::new(),
        })
        .collect();
    for grain in [Grain::Files, Grain::Units] {
        let subject = Subject {
            set: read("//u0 union //u1 union //u2"),
            grain,
        };
        forms.push(Form::Acyclic {
            subject,
            avoiding: None,
        });
    }
    let subject = Subject {
        set: read("//u1 union //u3"),
        grain: Grain::Files,
    };
    forms.push(Form::Acyclic {
        subject,
        avoiding: None,
    });
    in_each_universe(&forms, "r")
}

/// Returns the rules of [`rules`] and four forbids on reaching with a set
/// to avoid, in each universe: of files and of units, one of whose second
/// sets is one for each member, and one whose set to avoid holds its
/// members' own files.
fn avoiding() -> Vec<Rule> {
    let read = |text: &str| Selector::read(text, "").unwrap();
    let forbids = [
        ("//u0", "//u2", Grain::Files, "//u1"),
        ("//u0", "//u1", Grain::Files, "//u0 union //u1"),
        ("//u0 union //u1", "//u3", Grain::Units, "//u2"),
        ("//u0 union //u1", "siblings(self)", Grain::Units, "//u3"),
    ];
    let forms: Vec<Form> = forbids
        .into_iter()
        .map(|(subject, to, grain, avoiding)| Form::Forbid {
            subject: Subject {
                set: read(subject),
                grain,
            },
            to: read(to),
            forbids: Forbids::Reaching,
            avoiding: Some(read(avoiding)),
            granted: Vec::new(),
        })
        .collect();
    let mut rules = rules();
    rules.extend(in_each_universe(&forms, "a"));
    rules
}

/// Returns a rule of each of `forms` in each universe, the sources, the
/// sources with the tests and the files of three units, each with an id of
/// `prefix`, the universe's place and the form's.
fn in_each_universe(forms: &[Form], prefix: &str) -> Vec<Rule> {
    let read = |text: &str| Selector::read(text, "").unwrap();
    let named = Named::of(read("//u0 union //u1 union //u3")).unwrap();
    let universes = [
        Universe::Sources,
        Universe::WithTests,
        Universe::Named(named),
    ];
    let mut rules = Vec::new();
    for (at, universe) in universes.iter().enumerate() {
        for (number, form) in forms.iter().enumerate() {
            rules.push(Rule {
                id: format!("{prefix}{at}-{number}"),
                form: form.clone(),
                followed: Followed::up_to(Point::Mentioned),
                universe: universe.clone(),
            });
        }
    }
    rules
}

/// The unit graph asked first gives every rule the judgment that the closure on files alone gives.
///
/// Scenario: over the seeds 0 to 299, a graph of four units is drawn, dense or sparse, with certain and possible edges and edges into an external package; the rules of [`rules`] are judged on it twice, with the unit graph asked first of every group of rules, and never.
///
/// Expected behavior:
/// - each rule's judgment is the same both ways: its verdict, and its breaches with their identities, proofs and certainties;
/// - of the judgments, 1,000 or more are kept, which the unit graph may settle, and 1,000 or more broken or possibly broken.
#[test]
fn the_unit_graph_asked_first_gives_the_judgment_of_the_closure_on_files() {
    let rules = rules();
    let (mut kept, mut broken) = (0, 0);
    for seed in 0..300 {
        let snapshot = drawn(&mut Random::new(seed));
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let first = judged(&graph, &rules, &[], 0);
        let never = judged(&graph, &rules, &[], usize::MAX);

        assert_eq!(first, never, "{seed}");
        for judgment in never.iter().flatten() {
            kept += usize::from(judgment.verdict == Verdict::Kept);
            broken += usize::from(judgment.verdict != Verdict::Kept);
        }
    }

    assert!(kept >= 1000 && broken >= 1000, "{kept} {broken}");
}

/// A rule set judged at once gives each rule the judgment that it has judged alone.
///
/// Scenario: over the seeds 0 to 299, a graph of four units is drawn as above; the rules of [`rules`], which share sets, members, universes and views, two acyclic rules at the grain of files among them in each universe, are judged at once, and each again on its own.
///
/// Expected behavior:
/// - each rule's judgment at once is its judgment alone: its verdict, and its breaches with their identities, proofs and certainties;
/// - of the judgments, 1,000 or more are broken or possibly broken, so that the proofs searched once for a member that several rules ask are compared.
#[test]
fn a_rule_set_judged_at_once_gives_each_rule_its_judgment_alone() {
    let rules = rules();
    let mut broken = 0;
    for seed in 0..300 {
        let snapshot = drawn(&mut Random::new(seed));
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let at_once = judged(&graph, &rules, &[], usize::MAX);
        let alone: Vec<_> = rules
            .iter()
            .flat_map(|rule| judged(&graph, std::slice::from_ref(rule), &[], usize::MAX))
            .collect();

        assert_eq!(at_once, alone, "{seed}");
        broken += at_once
            .iter()
            .flatten()
            .filter(|judgment| judgment.verdict != Verdict::Kept)
            .count();
    }

    assert!(broken >= 1000, "{broken}");
}

/// Returns a cut of `graph` for each of `count` rules, by its place: none for every third, and else the edges between files that leave one file, which turns with the place.
fn cuts(graph: &Graph<'_, Head>, count: usize) -> Vec<Cut<Head>> {
    (0..count)
        .map(|at| {
            if at % 3 == 0 {
                return Cut::of([]);
            }
            let unit = UNITS.get(at % UNITS.len()).copied().unwrap_or_default();
            let path = format!("{unit}/f{}.py", at % 3);
            let from = graph.file(&path).unwrap();
            Cut::of(
                graph
                    .edges_from(from)
                    .map(|edge| (from, Node::File(edge.to))),
            )
        })
        .collect()
}

/// Returns what each reading finds of `rule`, a forbid on reaching with no
/// set to avoid, with `cut`, on `graph`: by the walk back and the searches
/// of a rule with a cut, both readings asked of one graph, the lenient one
/// first, so that a walk on its view, the smaller, kept for the strict
/// reading's would be found, and by a closure of its view without the cut,
/// as a group of one; none of a rule whose sets name the member in hand.
fn two_ways(
    graph: &Graph<'_, Head>,
    (rule, cut): (&Rule, &Cut<Head>),
) -> Vec<(Found<Head>, Found<Head>)> {
    let rules = std::slice::from_ref(rule);
    let labels: Vec<&str> = rule.followed.labels().collect();
    let followed = Followed::naming(rule.followed.point(), &labels);
    let mut searching = Asked::new(graph);
    [Reading::Lenient, Reading::Strict]
        .into_iter()
        .filter_map(|reading| {
            let ask = plan::ask(&mut searching, rule, 0, reading).ok()?;
            let searched = alone::found(&mut searching, rules, reading, ask, (cut, usize::MAX));
            let mut closing = Asked::new(graph);
            let ask = plan::ask(&mut closing, rule, 0, reading).ok()?;
            let view = closing
                .view(ask.universe, reading.positive(), &followed)
                .without(cut);
            let closed = reaching::found(&closing, rules, &view, vec![ask], usize::MAX);
            let closed = closed
                .into_iter()
                .next()
                .map_or_else(Found::new, |(_, found)| found);
            Some((searched.ok()?, closed))
        })
        .collect()
}

/// A rule set judged at once with cuts gives each rule the judgment that it has judged alone with its cut.
///
/// Scenario: over the seeds 0 to 99, a graph of four units is drawn as above; each rule of [`avoiding`], those of [`rules`] and four forbids with a set to avoid in each universe, is given the cut that [`cuts`] gives at its place, the edges that leave one file or none; the rules are judged at once with their cuts, each again on its own with its cut, and all at once without cuts.
///
/// Expected behavior:
/// - each rule's judgment at once is its judgment alone: its verdict, and its breaches with their identities, proofs and certainties;
/// - of the judgments, 1,000 or more are broken or possibly broken, so that the proofs are compared;
/// - 100 or more judgments with a cut differ from the same rule's without it, so that the cuts take breaches away;
/// - each forbid on reaching with no set to avoid and a cut finds on each reading, by the walk back and the searches that judge it, the two readings' walks kept apart, what a closure of its view without the cut finds, 100 or more of them a breach, since both judgments above take that walk.
#[test]
fn a_rule_set_judged_at_once_with_cuts_gives_each_rule_its_judgment_alone() {
    let rules = avoiding();
    let (mut broken, mut moved, mut searched) = (0, 0, 0);
    for seed in 0..100 {
        let snapshot = drawn(&mut Random::new(seed));
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let cuts = cuts(&graph, rules.len());

        let at_once = judged(&graph, &rules, &cuts, usize::MAX);
        let alone: Vec<_> = rules
            .iter()
            .zip(&cuts)
            .flat_map(|(rule, cut)| {
                judged(
                    &graph,
                    std::slice::from_ref(rule),
                    std::slice::from_ref(cut),
                    usize::MAX,
                )
            })
            .collect();
        let uncut = judged(&graph, &rules, &[], usize::MAX);
        let plain = |rule: &Rule| {
            matches!(
                rule.form,
                Form::Forbid {
                    forbids: Forbids::Reaching,
                    avoiding: None,
                    ..
                }
            )
        };
        let cut_forbids = rules
            .iter()
            .zip(&cuts)
            .filter(|(rule, cut)| plain(rule) && !cut.is_empty());
        let both: Vec<(Found<Head>, Found<Head>)> = cut_forbids
            .flat_map(|each| two_ways(&graph, each))
            .collect();

        assert_eq!(at_once, alone, "{seed}");
        for (search, closure) in &both {
            assert_eq!(search, closure, "{seed}");
        }
        searched += both.iter().filter(|(search, _)| !search.is_empty()).count();
        broken += at_once
            .iter()
            .flatten()
            .filter(|judgment| judgment.verdict != Verdict::Kept)
            .count();
        moved += at_once
            .iter()
            .zip(&uncut)
            .filter(|(cut, whole)| cut != whole)
            .count();
    }

    assert!(broken >= 1000, "{broken}");
    assert!(moved >= 100, "{moved}");
    assert!(searched >= 100, "{searched}");
}

/// Returns a graph where `x.py` and `b.py` import `c.py`, `a.py` names
/// `b.py` and `y.py` names `c.py` for their types alone, by the mechanism
/// `annotation`, and `d.py` imports `c.py`.
fn followed_apart() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py", "d.py", "x.py", "y.py"] {
        builder.file(path, Kind::Source);
    }
    for (from, to) in [("a.py", "b.py"), ("y.py", "c.py")] {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::ForTypes,
            "annotation",
            None,
        );
    }
    for from in ["b.py", "d.py", "x.py"] {
        builder.edge(
            from,
            "c.py",
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the forbid `id` of the sources from the file `from` reaching
/// `c.py`, following what `followed` follows.
fn to_c((id, from): (&str, &str), followed: Followed) -> Rule {
    let read = |text: &str| Selector::read(text, "").unwrap();
    Rule {
        id: id.to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: read(from),
                grain: Grain::Files,
            },
            to: read("c.py"),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed,
        universe: Universe::Sources,
    }
}

/// Forbids with a cut that share a second set share its walk back only where their views read and follow alike.
///
/// Scenario: on the graph of [`followed_apart`], forbids to `c.py`, each with the cut of the edge from `d.py`, are judged at once and each alone, in two pairs, the first of each pair judged first since its view follows less: from `x.py` following the edges up to the import of the files, then from `a.py` following every edge; from `y.py` following the mechanism `annotation` alone, then from `a.py` following it and `import statement`.
///
/// Expected behavior:
/// - every forbid is broken: the second of each pair by the chain through `b.py`, though the first's walk back from `c.py`, on its own view, holds no `a.py`;
/// - each judgment at once is the rule's judgment alone.
#[test]
fn forbids_with_a_cut_share_a_walk_back_only_where_their_views_follow_alike() {
    let snapshot = followed_apart();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let d = graph.file("d.py").unwrap();
    let c = graph.file("c.py").unwrap();
    let judged_both = |rules: &[Rule; 2]| {
        let cuts = vec![Cut::of([(d, Node::File(c))]); rules.len()];
        let at_once = judged(&graph, rules, &cuts, usize::MAX);
        let alone: Vec<_> = rules
            .iter()
            .zip(&cuts)
            .flat_map(|(rule, cut)| {
                judged(
                    &graph,
                    std::slice::from_ref(rule),
                    std::slice::from_ref(cut),
                    usize::MAX,
                )
            })
            .collect();
        let verdicts: Vec<Verdict> = at_once
            .iter()
            .flatten()
            .map(|judgment| judgment.verdict)
            .collect();
        (verdicts, at_once == alone)
    };

    let by_point = judged_both(&[
        to_c(("imported", "x.py"), Followed::up_to(Point::AtImport)),
        to_c(("every", "a.py"), Followed::up_to(Point::Mentioned)),
    ]);
    let by_labels = judged_both(&[
        to_c(
            ("annotated", "y.py"),
            Followed::naming(Point::Mentioned, &["annotation"]),
        ),
        to_c(
            ("both", "a.py"),
            Followed::naming(Point::Mentioned, &["annotation", "import statement"]),
        ),
    ]);

    let broken = (vec![Verdict::Broken, Verdict::Broken], true);
    assert_eq!((by_point, by_labels), (broken.clone(), broken));
}

/// The cost of a check's forbids that share a set to avoid takes their one closure split at the set only where it costs no more than walking back from each, its reading of each member and the words of its second sets counted, and where it holds, with those words, no more than its bound.
///
/// Scenario: on a view of 40,000 files: one forbid, with a word of columns; 1,592 forbids with a word of columns and members of 32,000 files, and with 3,000 words; three forbids with a word of columns whose members' reading is 40,000 words, and 40,001; nine forbids with two words of columns whose reading is 120,000 words; on a view of 100 files, 100 forbids with two words of columns, of one second set and of 100; and, on a view of 16,384 files, 100,000 forbids whose columns fill the bound of 2^24 words exactly with 1,024 words, then pass it by the words of one second set, or by a word of columns.
///
/// Expected behavior:
/// - one forbid is walked back from: its closure costs three passes and its reading to its walk's two;
/// - 1,592 forbids take the closure of a word, and not one of 3,000 words;
/// - three forbids take the closure where their reading is the view's files, 40,000, and not one word past it;
/// - nine forbids with two words do not take it where their reading, read twice, costs more than the walks left to it;
/// - 100 forbids take it with one second set, and not with 100, whose words, held and each made by testing its columns, cost more than the walks;
/// - a closure that fills the bound exactly is taken, and not one past it by a second set's words or a word of columns.
#[test]
fn a_closure_split_at_a_set_is_taken_only_where_it_costs_no_more_than_the_walks() {
    let costed =
        |(files, each): (usize, usize), forbids: usize, (read, sets): (usize, usize)| Costed {
            files,
            each,
            forbids,
            read,
            sets,
        };
    let view = 40_000;
    let full = (1 << 14, 1 << 10);

    assert_eq!(full.0 * full.1, UNIT_GRAPH_PAYS);
    assert!(!costed((view, 1), 1, (2, 1)).pays());
    assert!(costed((view, 1), 1_592, (32_000, 1)).pays());
    assert!(!costed((view, 3_000), 1_592, (32_000, 1)).pays());
    assert!(costed((view, 1), 3, (40_000, 0)).pays());
    assert!(!costed((view, 1), 3, (40_001, 0)).pays());
    assert!(!costed((view, 2), 9, (120_000, 0)).pays());
    assert!(costed((100, 2), 100, (200, 1)).pays());
    assert!(!costed((100, 2), 100, (200, 100)).pays());
    assert!(costed(full, 100_000, (0, 0)).pays());
    assert!(!costed(full, 100_000, (0, 1)).pays());
    assert!(!costed((full.0, full.1 + 1), 100_000, (0, 0)).pays());
}

/// Returns a graph of the ten files `s/s0.py` to `s/s9.py`, of which `s/s0.py` to `s/s8.py` stand in the units `u0` to `u2`, three each, each loading `t/t00.py` and the file three after it, round the nine; `skip.py`; and the `targets` files of `t/`.
fn field(targets: usize) -> Snapshot {
    let mut builder = Builder::default();
    let statement = "import statement";
    builder.file("skip.py", Kind::Source);
    for at in 0..targets {
        builder.file(&format!("t/t{at:02}.py"), Kind::Source);
    }
    let names: Vec<String> = (0..10).map(|at| format!("s/s{at}.py")).collect();
    for name in &names {
        builder.file(name, Kind::Source);
    }
    for (at, name) in names.iter().enumerate() {
        builder.edge(
            name,
            "t/t00.py",
            Certainty::Certain,
            Loads::AtImport,
            statement,
            None,
        );
        if at < 9 {
            let next = &names[(at + 3) % 9];
            builder.edge(
                name,
                next,
                Certainty::Certain,
                Loads::AtImport,
                statement,
                None,
            );
        }
    }
    for unit in 0..3 {
        let held: Vec<&str> = names[unit * 3..unit * 3 + 3]
            .iter()
            .map(String::as_str)
            .collect();
        builder.unit(&format!("u{unit}"), &held);
    }
    builder.freeze().unwrap()
}

/// Returns the forbid `id` of `from`, at `grain`, to `to`, avoiding `avoiding` where it is given, following the edges at import.
fn way_rule(id: &str, (from, grain): (&str, Grain), to: &str, avoiding: Option<&str>) -> Rule {
    Rule {
        id: id.to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: Selector::read(from, "").unwrap(),
                grain,
            },
            to: Selector::read(to, "").unwrap(),
            forbids: Forbids::Reaching,
            avoiding: avoiding.map(|text| Selector::read(text, "").unwrap()),
            granted: Vec::new(),
        },
        followed: Followed::up_to(Point::AtImport),
        universe: Universe::Sources,
    }
}

/// The way that a check judges forbids on reaching is the one that their cost chooses, on each side of each of its terms: forbids that avoid no set are judged with the rest; one forbid that avoids a set is walked back from; forbids that share a set take its closure where their columns take a word and their members' reading is small, and are walked back from where the columns take two words, where their members are every file, or where each member has a second set of its own.
///
/// Scenario: on a graph of ten files of `s/`, nine of them in three units, each loading `t/t00.py` and another of them, `skip.py`, and 64 files of `t/`, 75 files in all, or 65: a forbid of `s/s0.py` to `t/` avoiding nothing; the same avoiding `skip.py`; three forbids of `s/s0.py`, `s/s1.py` and `s/s2.py` to `t/` avoiding `skip.py`, on 64 files of `t/` and on 65; the same three each to `t/t00.py` and a file of `t/` of its own, three second sets apart; three forbids of every source file to `t/` avoiding `skip.py`; four forbids of every unit to `siblings(self)` avoiding `skip.py`; and three forbids of `s/s0.py`, `s/s1.py` and `s/s2.py` together to `t/` avoiding `skip.py`, whose closure costs 308 words for each 75 files' 300 of the walks, its reading 18, a file and one more for each of its nine members, where its files alone, 9, would leave it 299.
///
/// Expected behavior:
/// - the forbid that avoids nothing is listed, and the one that avoids `skip.py` alone is walked back from;
/// - the three forbids of one file each take the closure on 64 files of `t/`, a word of columns, and are walked back from on 65, two words, and where each has a second set of its own, whose words the closure holds;
/// - the three forbids of every file, the four of units with a second set each of its own, and the three of three files together, are walked back from.
#[test]
fn the_way_that_a_check_judges_forbids_is_the_one_that_their_cost_chooses() {
    let (narrow, wide) = (field(64), field(65));
    let (narrow, wide): (Graph<'_, Head>, Graph<'_, Head>) = (Graph::of(&narrow), Graph::of(&wide));
    let skip = Some("//skip.py");
    let files = |path: &str| (path.to_owned(), Grain::Files);
    let three: Vec<Rule> = ["s/s0.py", "s/s1.py", "s/s2.py"]
        .iter()
        .map(|path| way_rule(path, (&format!("//{path}"), Grain::Files), "//t", skip))
        .collect();
    let every: Vec<Rule> = (0..3)
        .map(|at| {
            way_rule(
                &format!("every{at}"),
                ("kind:source", Grain::Files),
                "//t",
                skip,
            )
        })
        .collect();
    let apart: Vec<Rule> = (0..3)
        .map(|at| {
            let (from, to) = (
                format!("//s/s{at}.py"),
                format!("//t/t00.py union //t/t1{at}.py"),
            );
            way_rule(&format!("apart{at}"), (&from, Grain::Files), &to, skip)
        })
        .collect();
    let trio = "//s/s0.py union //s/s1.py union //s/s2.py";
    let folder: Vec<Rule> = (0..3)
        .map(|at| way_rule(&format!("trio{at}"), (trio, Grain::Files), "//t", skip))
        .collect();
    let units: Vec<Rule> = (0..4)
        .map(|at| {
            way_rule(
                &format!("units{at}"),
                ("unit:*", Grain::Units),
                "siblings(self)",
                skip,
            )
        })
        .collect();
    let (listed, alone) = (files("//s/s0.py"), files("//s/s0.py"));

    let none = ways(
        &narrow,
        &[way_rule("none", (&listed.0, listed.1), "//t", None)],
    );
    let one = ways(
        &narrow,
        &[way_rule("one", (&alone.0, alone.1), "//t", skip)],
    );
    let (closed, walked) = (ways(&narrow, &three), ways(&wide, &three));
    let (of_every, of_units) = (ways(&narrow, &every), ways(&narrow, &units));
    let (of_folder, of_apart) = (ways(&narrow, &folder), ways(&narrow, &apart));

    assert_eq!(
        (none, one),
        (vec![Some(Way::Listed)], vec![Some(Way::Walks)])
    );
    assert_eq!(closed, vec![Some(Way::Closure); 3]);
    assert_eq!(walked, vec![Some(Way::Walks); 3]);
    assert_eq!(of_every, vec![Some(Way::Walks); 3]);
    assert_eq!(of_units, vec![Some(Way::Walks); 4]);
    assert_eq!(of_folder, vec![Some(Way::Walks); 3]);
    assert_eq!(of_apart, vec![Some(Way::Walks); 3]);
}
