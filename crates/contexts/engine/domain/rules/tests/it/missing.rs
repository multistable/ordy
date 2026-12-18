// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid with `direct = true` into missing names, judged as findings on a graph written by hand, up to each point, and compared with a base; and a rule that holds them anywhere else, refused with its reason (1.37, 1.38, 6.7 and 7.8 of `docs/spec/rules.md`, 1.18 and 1.19 of `docs/spec/selector.md`).

use std::num::NonZeroU32;

use graph::{
    Alignment, Atoms, Base, Builder, Fails, Followed, Graph, Head, Hop, Kind, Loads, Point,
    Selector, Snapshot,
};
use ordy_rules::{
    Forbids, Form, Grain, Misplaced, Named, OnUnits, Proof, Rule, State, Subject, Universe,
    Verdict, compare, declared, findings, judge, judge_all, on_units,
};

type Fault = Box<dyn std::error::Error>;

/// A rule's verdict, and each finding's member, name and line.
type Said = (Verdict, Vec<(String, String, u32)>);

/// Returns a graph of the source files `a.py`, `b.py` and `c.py`, each with
/// a module name and in the unit `u`: `a.py` writes `pkg.gone` at import at
/// its line 3, and `b.py` writes `pkg.types` for types only at its line 5,
/// a missing import that only `mentioned` reaches; `c.py` writes none.
fn written() -> Result<Snapshot, Fault> {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py"] {
        builder.file(path, Kind::Source);
    }
    for (path, name) in [("a.py", "a"), ("b.py", "b"), ("c.py", "c")] {
        builder.module(path, name);
    }
    builder.unit("u", &["a.py", "b.py", "c.py"]);
    builder.package("pkg");
    let fails = Fails {
        caught: false,
        in_a_module: false,
        ..Fails::default()
    };
    for (path, name, loads, line) in [
        ("a.py", "pkg.gone", Loads::AtImport, 3),
        ("b.py", "pkg.types", Loads::ForTypes, 5),
    ] {
        builder.missing(path, name, loads, NonZeroU32::new(line), fails);
    }
    Ok(builder.freeze()?)
}

/// Returns the rule `written` that forbids the files of `subject`, with
/// `direct = true`, from writing what `to` names up to `point`.
fn forbid(subject: &str, to: &str, point: Point) -> Result<Rule, Fault> {
    Ok(Rule {
        id: "written".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: Selector::read(subject, "")?,
                grain: Grain::Files,
            },
            to: Selector::read(to, "")?,
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::up_to(point),
        universe: Universe::Sources,
    })
}

/// Returns the fingerprint and the span's file and line of each finding of
/// `rule` on `graph`, and the rule's verdict.
fn found(graph: &Graph<'_, Head>, rule: &Rule) -> Result<Said, Fault> {
    let judgment = judge(graph, rule)?;
    let said = findings(graph, &judgment)
        .iter()
        .map(|finding| {
            let [member, name] = finding.fingerprint;
            let line = finding.span.line.map_or(0, NonZeroU32::get);
            (member.to_owned(), name.to_owned(), line)
        })
        .collect();
    Ok((judgment.verdict, said))
}

/// A forbid with `direct = true` into `missing:` breaches where a source file writes a missing name up to the rule's point, at the line of its missing import, and one written for types only is caught at `mentioned` alone.
///
/// Scenario: on the graph written by hand, the source files are forbidden to write `missing:` up to `mentioned`, then up to `loaded`; then to write `missing:pkg.types` up to `mentioned`.
///
/// Expected behavior:
/// - up to `mentioned`, it is broken by `a.py` with `pkg.gone` at line 3 and by `b.py` with `pkg.types` at line 5;
/// - up to `loaded`, by `a.py` alone;
/// - `missing:pkg.types` is broken by `b.py` alone.
#[test]
fn a_direct_forbid_finds_each_missing_name_written_up_to_its_point() -> Result<(), Fault> {
    let snapshot = written()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let gone = ("a.py".to_owned(), "pkg.gone".to_owned(), 3);
    let types = ("b.py".to_owned(), "pkg.types".to_owned(), 5);

    let mentioned = found(
        &graph,
        &forbid("kind:source", "missing:", Point::Mentioned)?,
    )?;
    let loaded = found(&graph, &forbid("kind:source", "missing:", Point::Loaded)?)?;
    let named = found(
        &graph,
        &forbid("kind:source", "missing:pkg.types", Point::Mentioned)?,
    )?;

    assert_eq!(
        mentioned,
        (Verdict::Broken, vec![gone.clone(), types.clone()])
    );
    assert_eq!(loaded, (Verdict::Broken, vec![gone]));
    assert_eq!(named, (Verdict::Broken, vec![types]));
    Ok(())
}

/// The proof of a breach of a missing name is the missing import of the member's first file by its path that writes it, and of that file's the first by its hop word.
///
/// Scenario: the unit `u` holds `a.py` and `b.py`, each with a module name: `b.py` writes `pkg.gone` at import, on its line 4, and `a.py` writes it later, on its line 7, and for types only, on its line 9. The source files are forbidden, at the grain of units, to write `missing:` up to `mentioned`.
///
/// Expected behavior:
/// - the one breach, `u` with `pkg.gone`, is proved by the missing import of `a.py` written later, at its line 7: `a.py` comes first by its path, though `b.py` writes the name at import, and its missing import written later comes before the one for types only.
#[test]
fn the_proof_of_a_missing_name_is_the_first_file_s_by_path_and_then_by_hop_word()
-> Result<(), Fault> {
    let mut builder = Builder::default();
    for (path, name) in [("a.py", "a"), ("b.py", "b")] {
        builder.file(path, Kind::Source);
        builder.module(path, name);
    }
    builder.unit("u", &["a.py", "b.py"]);
    builder.package("pkg");
    for (path, loads, line) in [
        ("b.py", Loads::AtImport, 4),
        ("a.py", Loads::ForTypes, 9),
        ("a.py", Loads::Later, 7),
    ] {
        builder.missing(
            path,
            "pkg.gone",
            loads,
            NonZeroU32::new(line),
            Fails::default(),
        );
    }
    let snapshot = builder.freeze()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let mut rule = forbid("kind:source", "missing:", Point::Mentioned)?;
    if let Form::Forbid { subject, .. } = &mut rule.form {
        subject.grain = Grain::Units;
    }

    let judgment = judge(&graph, &rule)?;

    let proved: Vec<(String, Option<&str>, Option<Loads>, u32)> = findings(&graph, &judgment)
        .iter()
        .map(|finding| {
            let hop = judgment
                .breaches
                .first()
                .and_then(|breach| match &breach.proof {
                    Proof::Hop(Hop::Missing(at)) => Some(*at),
                    Proof::Hop(Hop::File(_) | Hop::External(_))
                    | Proof::Chain(_)
                    | Proof::Cycle { .. } => None,
                });
            (
                finding.fingerprint.join(" "),
                graph.path(finding.span.file),
                hop.map(|at| at.loads),
                finding.span.line.map_or(0, NonZeroU32::get),
            )
        })
        .collect();
    assert_eq!(
        proved,
        [("u pkg.gone".to_owned(), Some("a.py"), Some(Loads::Later), 7)]
    );
    Ok(())
}

/// A rule that holds missing names anywhere but in the second set of a forbid with `direct = true`, outside a walk, is refused, and its refusal says where they stand and why.
///
/// Scenario: `missing:` stands alone in a direct forbid's second set; inside its reach; in its subject; in the second set of a forbid that judges reaching; in a set to avoid; and in a universe.
///
/// Expected behavior:
/// - alone it is read;
/// - each other place refuses it as that place, the refusal naming the place and that no route reaches a missing name;
/// - a universe of `missing:` is no named universe.
#[test]
fn missing_names_are_refused_anywhere_but_a_direct_forbid_s_second_set() -> Result<(), Fault> {
    let every = Selector::read("missing:", "")?;
    let rule = forbid("kind:source", "missing:", Point::Mentioned)?;
    let walked = forbid("kind:source", "reach(missing:)", Point::Mentioned)?;
    let subject = forbid("missing:", "kind:source", Point::Mentioned)?;
    let mut reaching = rule.clone();
    let mut avoiding = rule.clone();
    if let (
        Form::Forbid { forbids, .. },
        Form::Forbid {
            avoiding: avoided, ..
        },
    ) = (&mut reaching.form, &mut avoiding.form)
    {
        *forbids = Forbids::Reaching;
        *avoided = Some(every.clone());
    }
    let refusal = Misplaced::Walk.to_string();

    assert_eq!(
        [&rule, &walked, &subject, &reaching, &avoiding].map(Rule::misplaced),
        [
            None,
            Some(Misplaced::Walk),
            Some(Misplaced::Subject),
            Some(Misplaced::Reaching),
            Some(Misplaced::Avoiding)
        ]
    );
    assert!(
        refusal.contains("inside a reach") && refusal.contains("reached by no route"),
        "{refusal}"
    );
    assert_eq!(Named::of(every), None);
    Ok(())
}

/// Missing names are no pattern, and a rule that holds them is judged on the graph alone, never on the unit graph.
///
/// Scenario: the forbid into `missing:` is declared on a graph whose files write no missing name; then it is asked of the unit graph of the graph written by hand, at the grain of files and of units.
///
/// Expected behavior:
/// - its declaration has no finding;
/// - at either grain it is judged on the graph alone.
#[test]
fn missing_names_are_no_pattern_and_are_judged_on_the_graph_alone() -> Result<(), Fault> {
    let snapshot = written()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let mut none = Builder::default();
    none.file("a.py", Kind::Source);
    let none = none.freeze()?;
    let rule = forbid("kind:source", "missing:", Point::Mentioned)?;
    let mut of_units = rule.clone();
    if let Form::Forbid { subject, .. } = &mut of_units.form {
        subject.grain = Grain::Units;
    }

    assert!(declared(&rule, &Atoms::of(&Graph::<'_, Head>::of(&none)))?.is_empty());
    assert_eq!(
        [on_units(&graph, &rule)?, on_units(&graph, &of_units)?],
        [OnUnits::FilesAlone, OnUnits::FilesAlone]
    );
    Ok(())
}

/// Returns a graph of the source files `a.py` and `b.py`, each with a module
/// name, where each writes the missing name beside it at import.
fn writing(names: [&str; 2]) -> Result<Snapshot, Fault> {
    let mut builder = Builder::default();
    for (path, module) in [("a.py", "a"), ("b.py", "b")] {
        builder.file(path, Kind::Source);
        builder.module(path, module);
    }
    builder.package("pkg");
    let fails = Fails {
        caught: false,
        in_a_module: false,
        ..Fails::default()
    };
    for (path, name) in ["a.py", "b.py"].into_iter().zip(names) {
        builder.missing(path, name, Loads::AtImport, NonZeroU32::new(2), fails);
    }
    Ok(builder.freeze()?)
}

/// A head's breach of a missing name is new, caused by the missing import that writes it, unless its base's same file writes the same name, and one that the head no longer writes is paid.
///
/// Scenario: on a base, `a.py` writes `pkg.gone` and `b.py` writes `pkg.kept`; on the head, `a.py` writes `pkg.other` in its place and `b.py` still writes `pkg.kept`; the forbid into `missing:` is judged on both and the head compared with the base.
///
/// Expected behavior:
/// - `a.py` with `pkg.other` is new, its cause the one missing import of `a.py` that writes it, though the base's `a.py` writes another missing name;
/// - `b.py` with `pkg.kept` is owed, with no cause;
/// - `a.py` with `pkg.gone` is paid.
#[test]
fn a_missing_name_is_new_unless_the_base_s_same_file_writes_the_same_name() -> Result<(), Fault> {
    let (old, new) = (
        writing(["pkg.gone", "pkg.kept"])?,
        writing(["pkg.other", "pkg.kept"])?,
    );
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
    let rules = [forbid("kind:source", "missing:", Point::Mentioned)?];
    let (on_base, on_head) = (judge_all(&base, &rules), judge_all(&head, &rules));
    let compared = compare(&Alignment::of(base, head), &rules, &on_base, &on_head);
    let one = compared.into_iter().next().ok_or("no rule")??;
    let stated: Vec<(String, State, Vec<String>)> = one
        .head
        .iter()
        .map(|stated| {
            let [member, name] = stated.breach.identity.fingerprint();
            let cause = stated.cause.iter().map(|hop| match hop {
                Hop::Missing(missing) => head.written(*missing).unwrap_or_default().to_owned(),
                Hop::File(_) | Hop::External(_) => String::new(),
            });
            (format!("{member} {name}"), stated.state, cause.collect())
        })
        .collect();
    let paid: Vec<[&str; 2]> = one
        .paid
        .iter()
        .map(|breach| breach.identity.fingerprint())
        .collect();

    assert_eq!(
        stated,
        [
            (
                "a.py pkg.other".to_owned(),
                State::New,
                vec!["pkg.other".to_owned()]
            ),
            ("b.py pkg.kept".to_owned(), State::Owed, Vec::new()),
        ]
    );
    assert_eq!(paid, [["a.py", "pkg.gone"]]);
    Ok(())
}

/// Returns the graph of `writing` with `a.py` in the unit `unit`.
fn in_unit(unit: &str) -> Result<Snapshot, Fault> {
    let mut builder = Builder::default();
    builder.file("a.py", Kind::Source);
    builder.module("a.py", "a");
    builder.unit(unit, &["a.py"]);
    builder.package("pkg");
    let fails = Fails {
        caught: false,
        in_a_module: false,
        ..Fails::default()
    };
    builder.missing(
        "a.py",
        "pkg.kept",
        Loads::AtImport,
        NonZeroU32::new(2),
        fails,
    );
    Ok(builder.freeze()?)
}

/// A breach of a missing name that is new by its member alone has no cause where the base's same file writes the same name.
///
/// Scenario: `a.py` writes `pkg.kept` on a base where it stands in the unit `old`, and on a head where it stands in the unit `new`; the forbid into `missing:` at the grain of units is judged on both and the head compared with the base.
///
/// Expected behavior:
/// - `new` with `pkg.kept` is new, and has no cause: the base's `a.py` writes `pkg.kept` too.
#[test]
fn a_missing_name_that_the_base_writes_too_causes_nothing() -> Result<(), Fault> {
    let (old, new) = (in_unit("old")?, in_unit("new")?);
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
    let mut rule = forbid("kind:source", "missing:", Point::Mentioned)?;
    if let Form::Forbid { subject, .. } = &mut rule.form {
        subject.grain = Grain::Units;
    }
    let rules = [rule];
    let (on_base, on_head) = (judge_all(&base, &rules), judge_all(&head, &rules));
    let compared = compare(&Alignment::of(base, head), &rules, &on_base, &on_head);
    let one = compared.into_iter().next().ok_or("no rule")??;
    let stated: Vec<([&str; 2], State, usize)> = one
        .head
        .iter()
        .map(|stated| {
            (
                stated.breach.identity.fingerprint(),
                stated.state,
                stated.cause.len(),
            )
        })
        .collect();

    assert_eq!(stated, [(["new", "pkg.kept"], State::New, 0)]);
    Ok(())
}

/// Returns a graph of the files `files`, each of its kind and with a
/// module name, the package `pkg` the codebase's, where each of `missing`
/// is written, not caught.
fn graph_of(files: &[(&str, Kind)], missing: &[(&str, &str, Loads)]) -> Result<Snapshot, Fault> {
    let mut builder = Builder::default();
    for (at, (path, kind)) in files.iter().enumerate() {
        builder.file(path, *kind);
        builder.module(path, &format!("m{at}"));
    }
    builder.package("pkg");
    for (path, name, loads) in missing {
        let line = NonZeroU32::new(2);
        builder.missing(path, name, *loads, line, Fails::default());
    }
    Ok(builder.freeze()?)
}

/// Returns each breach of `rule` on the head `new` compared with the base
/// `old`: its fingerprint, its state, and the names that its cause's hops
/// write.
fn compared(
    old: &Snapshot,
    new: &Snapshot,
    rule: Rule,
) -> Result<Vec<(String, State, Vec<String>)>, Fault> {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(old), Graph::of(new));
    let rules = [rule];
    let (on_base, on_head) = (judge_all(&base, &rules), judge_all(&head, &rules));
    let compared = compare(&Alignment::of(base, head), &rules, &on_base, &on_head);
    let one = compared.into_iter().next().ok_or("no rule")??;
    Ok(one
        .head
        .iter()
        .map(|stated| {
            let [member, name] = stated.breach.identity.fingerprint();
            let cause = stated.cause.iter().filter_map(|hop| match hop {
                Hop::Missing(missing) => head.written(*missing).map(str::to_owned),
                Hop::File(_) | Hop::External(_) => None,
            });
            (format!("{member} {name}"), stated.state, cause.collect())
        })
        .collect())
}

/// A hop into a missing name is held only by a file of the base's universe that writes it.
///
/// Scenario: on a base, `a.py` is a test file that writes `pkg.x`; on the head, it is a source file that writes it; the forbid of the source files into `missing:` is judged on both and the head compared with the base.
///
/// Expected behavior:
/// - `a.py` with `pkg.x` is new, and its cause is the missing import that writes it: the base's `a.py` writes it too, but stands outside the rule's universe there.
#[test]
fn a_hop_into_a_missing_name_is_held_only_by_a_file_of_the_base_s_universe() -> Result<(), Fault> {
    let written = [("a.py", "pkg.x", Loads::AtImport)];
    let old = graph_of(&[("a.py", Kind::Test)], &written)?;
    let new = graph_of(&[("a.py", Kind::Source)], &written)?;

    let stated = compared(
        &old,
        &new,
        forbid("kind:source", "missing:", Point::Mentioned)?,
    )?;

    assert_eq!(
        stated,
        [(
            "a.py pkg.x".to_owned(),
            State::New,
            vec!["pkg.x".to_owned()]
        )]
    );
    Ok(())
}

/// A hop into a missing name is held only by a missing import of the base at a hop word that the rule's point includes.
///
/// Scenario: on a base, `a.py` writes `pkg.x` for types only; on the head, at import; the forbid of the source files into `missing:` up to `loaded` is judged on both and the head compared with the base.
///
/// Expected behavior:
/// - `a.py` with `pkg.x` is new, and its cause is the missing import that writes it: the base writes the name only past the point.
#[test]
fn a_hop_into_a_missing_name_is_held_only_within_the_rule_s_point() -> Result<(), Fault> {
    let files = [("a.py", Kind::Source)];
    let old = graph_of(&files, &[("a.py", "pkg.x", Loads::ForTypes)])?;
    let new = graph_of(&files, &[("a.py", "pkg.x", Loads::AtImport)])?;

    let stated = compared(
        &old,
        &new,
        forbid("kind:source", "missing:", Point::Loaded)?,
    )?;

    assert_eq!(
        stated,
        [(
            "a.py pkg.x".to_owned(),
            State::New,
            vec!["pkg.x".to_owned()]
        )]
    );
    Ok(())
}
