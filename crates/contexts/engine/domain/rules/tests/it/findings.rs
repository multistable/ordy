// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each breach as one diagnostic on a graph written by hand: its code, mode, verdict, fingerprint, span and chain, for each form, each certainty, a breach of an external package, the first of a unit's files that name one, and a breach of no hop (section 4 of `docs/spec/record.md`); and the selectors that name a universe.

use std::num::NonZeroU32;

use graph::{
    Builder, Certainty, Followed, Graph, Head, Hop, Kind, Loads, Point, Selector, Snapshot, Unbound,
};
use ordy_rules::{
    Finding, Forbids, Form, Grain, Named, Rule, Subject, Universe, Verdict, findings, judge,
};

/// Why a case could not be written: a selector, a freeze or an open
/// refused.
type Fault = Box<dyn std::error::Error>;

/// Returns the graph: `app/a.py` imports `app/b.py` certainly at line 3,
/// `app/b.py` may import `lib/c.py` at line 5 and imports the external
/// package `httpx` at line 6, and `lib/c.py` and `lib/d.py` import each
/// other certainly at lines 7 and 9.
fn written() -> Result<Snapshot, Fault> {
    let mut builder = Builder::default();
    for path in ["app/a.py", "app/b.py", "lib/c.py", "lib/d.py"] {
        builder.file(path, Kind::Source);
    }
    for (from, to, certainty, line) in [
        ("app/a.py", "app/b.py", Certainty::Certain, 3),
        ("app/b.py", "lib/c.py", Certainty::Possible, 5),
        ("lib/c.py", "lib/d.py", Certainty::Certain, 7),
        ("lib/d.py", "lib/c.py", Certainty::Certain, 9),
    ] {
        let line = NonZeroU32::new(line);
        builder.edge(
            from,
            to,
            certainty,
            Loads::AtImport,
            "import statement",
            line,
        );
    }
    builder.external("app/b.py", "httpx", Loads::AtImport, NonZeroU32::new(6));
    Ok(Snapshot::open(builder.freeze()?.into_bytes())?)
}

/// Returns the rule `id` of `form` on the source files, following every
/// edge up to a mention.
fn rule(id: &str, form: Form) -> Rule {
    Rule {
        id: id.to_owned(),
        form,
        followed: Followed::up_to(Point::Mentioned),
        universe: Universe::Sources,
    }
}

/// Returns a forbid of the files of `subject` on `to`.
fn forbid(id: &str, subject: &str, to: &str, forbids: Forbids) -> Result<Rule, Fault> {
    let set = Selector::read(subject, "")?;
    let to = Selector::read(to, "")?;
    let subject = Subject {
        set,
        grain: Grain::Files,
    };
    Ok(rule(
        id,
        Form::Forbid {
            subject,
            to,
            forbids,
            avoiding: None,
            granted: Vec::new(),
        },
    ))
}

/// What a finding says, written by paths: its code, verdict, fingerprint,
/// its span's path and line, and each hop's two ends, a
/// package by its dotted name.
type Said = (
    String,
    Verdict,
    [String; 2],
    (String, Option<u32>),
    Vec<(String, String)>,
);

/// Returns what each finding of `rule`'s judgment on `graph` says.
fn said(graph: &Graph<'_, Head>, rule: &Rule) -> Result<(Verdict, Vec<Said>), Unbound> {
    let judgment = judge(graph, rule)?;
    let path = |file| graph.path(file).unwrap_or_default().to_owned();
    let name = |package| graph.external_name(package).unwrap_or_default().to_owned();
    let found: Vec<Finding<'_, Head>> = findings(graph, &judgment);
    let said = found
        .iter()
        .map(|finding| {
            let hops = finding.chain.iter().map(|hop| match hop {
                Hop::File(edge) => (path(edge.from), path(edge.to)),
                Hop::External(edge) => (path(edge.from), name(edge.package)),
                Hop::Missing(missing) => (
                    path(missing.from),
                    graph.written(*missing).unwrap_or_default().to_owned(),
                ),
            });
            (
                finding.code.to_owned(),
                finding.verdict,
                finding.fingerprint.map(str::to_owned),
                (
                    path(finding.span.file),
                    finding.span.line.map(NonZeroU32::get),
                ),
                hops.collect(),
            )
        })
        .collect();
    Ok((judgment.verdict, said))
}

/// Returns the pair of `from` and `to`, owned.
fn hop(from: &str, to: &str) -> (String, String) {
    (from.to_owned(), to.to_owned())
}

/// Returns what a rule `id` of `verdict` says with one finding
/// of `verdict`, fingerprinted by `print`, at the line `line` of `file`,
/// with `hops`.
fn one(
    id: &str,
    verdict: Verdict,
    print: [&str; 2],
    (file, line): (&str, Option<u32>),
    hops: Vec<(String, String)>,
) -> (Verdict, Vec<Said>) {
    let span = (file.to_owned(), line);
    let said = (id.to_owned(), verdict, print.map(str::to_owned), span, hops);
    (verdict, vec![said])
}

/// Each breach of a forbid is one finding, of its rule's code, its breach's certainty and its fingerprint, at the first edge of its chain, with its chain's hops.
///
/// Scenario: on the graph written by hand, four forbids are judged: of `app/a.py` on what reaches `lib/c.py` by a possible edge, of `lib/c.py` on what reaches `lib/d.py` by certain ones, of `app` on what names `lib`, and of `app` on `app/a.py`, its own member. Each judgment's breaches are written as findings.
///
/// Expected behavior:
/// - the forbid by a possible edge is possibly broken, its finding `PossiblyBroken` at `app/a.py` line 3 with the chain's two hops;
/// - the forbid by certain edges is broken, its finding `Broken` at `lib/c.py` line 7 with its one hop;
/// - the forbid on what `app` names is possibly broken by the one edge from `app/b.py`, its finding at line 5;
/// - a member of the second set breaks the forbid with no hop, its finding at its own file with no line;
/// - every finding is of its rule's id.
#[test]
fn each_breach_of_a_forbid_is_one_finding_at_the_first_edge_of_its_chain() -> Result<(), Fault> {
    let snapshot = written()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let possible = said(
        &graph,
        &forbid("p", "//app/a.py", "//lib/c.py", Forbids::Reaching)?,
    )?;
    let certain = said(
        &graph,
        &forbid("c", "//lib/c.py", "//lib/d.py", Forbids::Reaching)?,
    )?;
    let naming = said(&graph, &forbid("n", "//app", "//lib", Forbids::Naming)?)?;
    let own = said(
        &graph,
        &forbid("o", "//app", "//app/a.py", Forbids::Reaching)?,
    )?;

    let (maybe, broken) = (Verdict::PossiblyBroken, Verdict::Broken);
    let chain = vec![hop("app/a.py", "app/b.py"), hop("app/b.py", "lib/c.py")];
    let print = ["app/a.py", "lib/c.py"];
    assert_eq!(
        possible,
        one("p", maybe, print, ("app/a.py", Some(3)), chain)
    );
    let hops = vec![hop("lib/c.py", "lib/d.py")];
    let print = ["lib/c.py", "lib/d.py"];
    assert_eq!(
        certain,
        one("c", broken, print, ("lib/c.py", Some(7)), hops)
    );
    let hops = vec![hop("app/b.py", "lib/c.py")];
    let print = ["app/b.py", "lib/c.py"];
    assert_eq!(naming, one("n", maybe, print, ("app/b.py", Some(5)), hops));
    let print = ["app/a.py", "app/a.py"];
    assert_eq!(own, one("o", broken, print, ("app/a.py", None), Vec::new()));
    Ok(())
}

/// A breach of an external package is one finding, fingerprinted by the member and the package's dotted name, at the first edge of its chain, whose last hop is the edge into the package.
///
/// Scenario: on the graph written by hand, `app/b.py` imports `httpx` at line 6. A forbid of `app/a.py` on what reaches `ext:httpx`, and one of `app` on what names it, are judged, and their breaches written as findings.
///
/// Expected behavior:
/// - the forbid on what reaches the package is broken, its finding `Broken` and fingerprinted `app/a.py` and `httpx`, at `app/a.py` line 3, with the hop to `app/b.py` and the hop into `httpx`;
/// - the forbid on what names it is broken by its member `app/b.py` with `httpx`, at `app/b.py` line 6, with the one hop into the package.
#[test]
fn a_breach_of_an_external_package_is_one_finding_whose_chain_ends_in_it() -> Result<(), Fault> {
    let snapshot = written()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let reaching = said(
        &graph,
        &forbid("r", "//app/a.py", "ext:httpx", Forbids::Reaching)?,
    )?;
    let naming = said(&graph, &forbid("n", "//app", "ext:httpx", Forbids::Naming)?)?;

    let chain = vec![hop("app/a.py", "app/b.py"), hop("app/b.py", "httpx")];
    let print = ["app/a.py", "httpx"];
    assert_eq!(
        reaching,
        one("r", Verdict::Broken, print, ("app/a.py", Some(3)), chain)
    );
    let hops = vec![hop("app/b.py", "httpx")];
    let print = ["app/b.py", "httpx"];
    assert_eq!(
        naming,
        one("n", Verdict::Broken, print, ("app/b.py", Some(6)), hops)
    );
    Ok(())
}

/// Of a unit's files that name one package, the breach of a forbid with `direct = true` is proved by the edge of the first by its path, and found once.
///
/// Scenario: on a graph of `app/a.py`, which imports `httpx` at line 2, and `app/b.py`, which imports it at line 4, both of the unit `app`, the unit is forbidden to name `ext:httpx`, at the grain of units, and its breach written as a finding.
///
/// Expected behavior:
/// - the forbid is broken, with one finding fingerprinted `app` and `httpx`, at `app/a.py` line 2, with the one hop from `app/a.py` into `httpx`.
#[test]
fn of_a_unit_s_files_that_name_a_package_the_first_by_its_path_proves_the_breach()
-> Result<(), Fault> {
    let mut builder = Builder::default();
    for (path, line) in [("app/a.py", 2), ("app/b.py", 4)] {
        builder.file(path, Kind::Source);
        builder.external(path, "httpx", Loads::AtImport, NonZeroU32::new(line));
    }
    builder.unit("app", &["app/a.py", "app/b.py"]);
    let snapshot = Snapshot::open(builder.freeze()?.into_bytes())?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let rule = rule(
        "n",
        Form::Forbid {
            subject: Subject {
                set: Selector::read("unit:app", "")?,
                grain: Grain::Units,
            },
            to: Selector::read("ext:httpx", "")?,
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
    );

    let named = said(&graph, &rule)?;

    let hops = vec![hop("app/a.py", "httpx")];
    let print = ["app", "httpx"];
    assert_eq!(
        named,
        one("n", Verdict::Broken, print, ("app/a.py", Some(2)), hops)
    );
    Ok(())
}

/// The breach of an acyclic rule is one finding, fingerprinted by its two members in order, at the first edge of the chain there, its chain there and then back.
///
/// Scenario: on the graph written by hand, an acyclic rule on `lib`, whose two files import each other certainly, is judged, and its breaches written as findings.
///
/// Expected behavior:
/// - the rule is broken, with one finding, of its id, `Broken`;
/// - the finding is fingerprinted by `lib/c.py` then `lib/d.py`, at `lib/c.py` line 7;
/// - its chain is the hop from `lib/c.py` to `lib/d.py`, then the hop back.
#[test]
fn the_breach_of_an_acyclic_rule_is_one_finding_with_its_chain_there_and_back() -> Result<(), Fault>
{
    let snapshot = written()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let set = Selector::read("//lib", "")?;
    let subject = Subject {
        set,
        grain: Grain::Files,
    };

    let cycle = said(
        &graph,
        &rule(
            "y",
            Form::Acyclic {
                subject,
                avoiding: None,
            },
        ),
    )?;

    let hops = vec![hop("lib/c.py", "lib/d.py"), hop("lib/d.py", "lib/c.py")];
    let print = ["lib/c.py", "lib/d.py"];
    assert_eq!(
        cycle,
        one("y", Verdict::Broken, print, ("lib/c.py", Some(7)), hops)
    );
    Ok(())
}

/// A selector names a universe where it follows no edge, names no external package and no member.
///
/// Scenario: selectors of paths, units and kinds joined by each operator, and selectors holding a reach, an importers, an external package, `self` and `siblings(self)`, are each offered as a universe.
///
/// Expected behavior:
/// - those of paths, units and kinds alone name a universe, holding the selector offered;
/// - each of the others names none.
#[test]
fn a_universe_is_named_by_a_selector_of_paths_units_and_kinds_alone() {
    let named = |text: &str| Named::of(Selector::read(text, "").unwrap());
    let plain = "(//app union unit:lib) except kind:test";

    let kept = named(plain).map(|named| named.selector().to_string());

    assert_eq!(kept, Some(Selector::read(plain, "").unwrap().to_string()));
    for text in [
        "reach(//app)",
        "//app except importers(//lib)",
        "//app union ext:requests",
        "self",
        "//app except siblings(self)",
    ] {
        assert!(named(text).is_none(), "{text}");
    }
}
