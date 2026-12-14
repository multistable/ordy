// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that a configuration declares, judged by the program over a repository that `git` made: the page's example configuration, one rule in each of the two files, what each mode refuses, and what matches nothing; in `keys.rs`, what each key of a rule changes, and what a naming rule and a loading rule count; in `refused.rs`, each configuration that is refused; in `layers.rs`, the first layer of the case of a layered monorepo, written as a root file; and, in `cases.rs`, the second layers of two cases whose forbids a root file declares.

use std::io::Result;
use std::path::PathBuf;
use std::process::Output;

use formats::{Finding, Place, Record, Verdict};

use super::{asked, recorded};
use crate::lines::committed;
use crate::profile::{fresh, placed};

mod cases;
mod keys;
mod layers;
mod refused;

/// The page of the configuration, whose example is checked.
const PAGE: &str = include_str!("../../../../../../docs/spec/documents.md");

/// A repository that `git` made, and the home of the user who asks of it.
struct Room {
    /// The repository's folder.
    folder: PathBuf,
    /// The user's home.
    home: PathBuf,
}

impl Room {
    /// Makes, in a folder of its own named `name`, a repository whose one revision holds each file of `files`, by its path and with a text that imports nothing, and whose working tree gives each the text that `files` gives it.
    ///
    /// # Errors
    ///
    /// Where a file cannot be written, `git` cannot be started, or `git` records no revision.
    fn changed(name: &str, files: &[(&str, &str)]) -> Result<Self> {
        let (folder, home) = fresh(name)?;
        let empty: Vec<(&str, &str)> = files.iter().map(|(path, _)| (*path, "")).collect();
        if !committed(&folder, &home, &empty)? {
            return Err(std::io::Error::other("`git` recorded no revision"));
        }
        for (path, text) in files {
            placed(&folder, path, text)?;
        }
        Ok(Self { folder, home })
    }

    /// Returns what the program prints of the change against its one revision, with `configuration` as the text of `ordy.toml`.
    ///
    /// # Errors
    ///
    /// Where the file cannot be written or the program cannot be started.
    fn under(&self, configuration: &str) -> Result<Output> {
        placed(&self.folder, "ordy.toml", configuration)?;
        asked(&self.folder, &self.home, &["check", "--base", "HEAD"])
    }
}

/// Returns the files of the chain of `finding`, from the first to the one that its last hop imports.
fn route(finding: &Finding) -> Vec<&str> {
    let files = finding.chain.iter().map(|hop| hop.file.as_str());
    files
        .chain(finding.chain.last().map(|hop| hop.imports.as_str()))
        .collect()
}

/// The page's example configuration is checked by the program, and each of its three rules finds what it forbids.
///
/// Scenario: the configuration is read from the page, and stands at the top of a repository where `shop/domain/order.py` imports `httpx`, `shop/web/page.py` imports `shop/store/disk.py`, and that file imports `shop.web.page`, so that the two load each other at import.
///
/// Expected behavior:
/// - the check exits `4`, and names `ordy.toml` as the configuration that it read;
/// - `domain-loads-no-client` finds that the domain's file loads `httpx`, with the page's why and fix, declared at the line of its header;
/// - `web-names-no-store` finds that the web's file names the store's, with no why and no fix;
/// - `packages-stand-apart` finds the cycle, reported, and the default rule finds it too, held.
#[test]
fn the_page_s_example_configuration_is_checked_and_each_of_its_rules_finds_what_it_forbids() {
    let example: String = PAGE
        .split("A configuration:\n\n```toml\n")
        .nth(1)
        .and_then(|rest| rest.split("```").next())
        .unwrap()
        .to_owned();
    let room = Room::changed(
        "declared-example",
        &[
            ("shop/__init__.py", ""),
            ("shop/domain/order.py", "import httpx\n"),
            ("shop/clients/http.py", ""),
            ("shop/web/page.py", "import shop.store.disk\n"),
            ("shop/store/disk.py", "import shop.web.page\n"),
        ],
    )
    .unwrap();

    let printed = room.under(&example).unwrap();
    let record = recorded(&printed).unwrap();

    assert_eq!(printed.status.code(), Some(4));
    assert_eq!(
        record.configuration.as_ref().map(|held| held.file.as_str()),
        Some("ordy.toml")
    );
    let of = |id: &str| {
        let mut held = record
            .findings
            .items()
            .iter()
            .filter(|finding| finding.code == id);
        (held.next().unwrap(), held.count())
    };
    let header = |id: &str| {
        let stated = format!("id = \"{id}\"");
        let line = example.lines().position(|line| line == stated).unwrap();
        u64::try_from(line).unwrap()
    };
    let (client, more) = of("domain-loads-no-client");
    assert_eq!(
        (route(client), more),
        (vec!["shop/domain/order.py", "ext:httpx"], 0)
    );
    assert_eq!(
        client.why.as_deref(),
        Some("The domain states its rules in its own words.")
    );
    assert_eq!(
        client.fix.as_deref(),
        Some("Ask through a port, and let the application hand the client in.")
    );
    assert_eq!(
        client.declared,
        Some(Place {
            file: "ordy.toml".to_owned(),
            line: header("domain-loads-no-client"),
        })
    );
    let (store, more) = of("web-names-no-store");
    assert_eq!(
        (route(store), more),
        (vec!["shop/web/page.py", "shop/store/disk.py"], 0)
    );
    assert_eq!((&store.why, &store.fix), (&None, &None));
    let (apart, _) = of("packages-stand-apart");
    let (default, _) = of("ordy/no-cycle-at-import");
    assert_eq!(apart.mode, formats::Mode::Report);
    assert_eq!(default.mode, formats::Mode::Hold);
    assert_eq!(apart.fingerprint, default.fingerprint);
}

/// One rule is read from either of the two files, and is declared at its line there.
///
/// Scenario: a change makes `shop/a.py` import `shop.b`. The rule that forbids it stands in `ordy.toml` at line 2, and then, with that file gone, in the `pyproject.toml` at line 4, as `[[tool.ordy.forbid]]`.
///
/// Expected behavior:
/// - each check exits `4` with the one breach, of one fingerprint;
/// - the first says that the rule is declared at line 2 of `ordy.toml`, and the second at line 4 of `pyproject.toml`.
#[test]
fn a_rule_is_read_from_either_of_the_two_files_and_is_declared_at_its_line_there() {
    let room = Room::changed(
        "declared-files",
        &[
            ("shop/__init__.py", ""),
            ("shop/a.py", "import shop.b\n"),
            ("shop/b.py", ""),
        ],
    )
    .unwrap();
    let keys = "id = \"a-loads-no-b\"\nfrom = \"shop/a.py\"\nto = \"shop/b.py\"\n";
    let of = |printed: &Output| {
        let record = recorded(printed).unwrap();
        let [finding] = record.findings.items() else {
            panic!("one finding: {:?}", record.findings);
        };
        let declared = finding.declared.as_ref().unwrap();
        assert_eq!(finding.fingerprint, ["shop/a.py", "shop/b.py"]);
        (printed.status.code(), declared.file.clone(), declared.line)
    };

    let own = of(&room
        .under(&format!("# The rules.\n[[forbid]]\n{keys}"))
        .unwrap());
    std::fs::remove_file(room.folder.join("ordy.toml")).unwrap();
    let project = format!("[project]\nname = \"shop\"\n\n[[tool.ordy.forbid]]\n{keys}");
    placed(&room.folder, "pyproject.toml", &project).unwrap();
    let printed = asked(&room.folder, &room.home, &["check", "--base", "HEAD"]).unwrap();
    let shared = of(&printed);

    assert_eq!(own, (Some(4), "ordy.toml".to_owned(), 2));
    assert_eq!(shared, (Some(4), "pyproject.toml".to_owned(), 4));
}

/// What each mode refuses: a new certain breach unless the rule reports, a new possible one where the rule says so, and the default rules whatever a configuration declares.
///
/// Scenario: a change adds three things: `shop/sure.py` imports `shop.b`, a certain edge; `shop/maybe.py` writes `from shop import c`, whose name `shop/__init__.py` binds, a possible edge to `shop/c.py`; and `shop/d.py` and `shop/e.py` import each other. The check is asked under nine configurations: a rule of the certain breach, with no mode and with `mode = "report"`; one of the possible breach, with no more keys, with `possible = "hold"`, and with `mode = "report"`; each of the five with the cycle rule declined; then the first reported rule with no default declined; then no rule, with the cycle rule declined, and with none.
///
/// Expected behavior:
/// - the held rule exits `4` on its certain breach, and the reported one `0`;
/// - the possible breach exits `0` by default and where the rule reports, and `4` where the rule holds it, and stands in the record each time; the record says of the rule that holds it, alone, that it holds its possible breaches;
/// - with the cycle rule not declined the check exits `4`, beside a rule that reports as with no rule; declined, it exits `0`, and the record names it as declined and judges it no more.
#[test]
fn each_mode_refuses_what_it_says_and_the_defaults_stay_held() {
    let room = Room::changed(
        "declared-modes",
        &[
            ("shop/__init__.py", "c = 1\n"),
            ("shop/sure.py", "import shop.b\n"),
            ("shop/maybe.py", "from shop import c\n"),
            ("shop/b.py", ""),
            ("shop/c.py", ""),
            ("shop/d.py", "import shop.e\n"),
            ("shop/e.py", "import shop.d\n"),
        ],
    )
    .unwrap();
    let rule = |from: &str, to: &str, more: &str| {
        format!("[[forbid]]\nid = \"stated\"\nfrom = \"shop/{from}\"\nto = \"shop/{to}\"\n{more}\n")
    };
    let (sure, maybe) = (
        |more: &str| rule("sure.py", "b.py", more),
        |more: &str| rule("maybe.py", "c.py", more),
    );
    let (reports, holds) = ("mode = \"report\"", "possible = \"hold\"");
    let declined = "decline = [\"ordy/no-cycle-at-import\"]\n";
    let asked = |configuration: &str| {
        let printed = room.under(configuration).unwrap();
        let record = recorded(&printed).unwrap();
        (printed.status.code(), record)
    };

    let [held, reported, left, possible, unheld] = [
        sure(""),
        sure(reports),
        maybe(""),
        maybe(holds),
        maybe(reports),
    ]
    .map(|text| asked(&format!("{declined}{text}")));
    let beside = asked(&sure(reports));
    let (without, none) = (asked(declined), asked(""));

    let verdicts = |(_, record): &(Option<i32>, Record)| {
        let found = record.findings.items().iter();
        found
            .map(|finding| (finding.code.clone(), finding.verdict))
            .collect::<Vec<_>>()
    };
    let stated = |verdict| vec![("stated".to_owned(), verdict)];
    assert_eq!(
        [&held, &reported, &left, &possible, &unheld].map(|(exit, _)| *exit),
        [Some(4), Some(0), Some(0), Some(4), Some(0)]
    );
    for certain in [&held, &reported] {
        assert_eq!(verdicts(certain), stated(Verdict::Broken));
    }
    for unsure in [&left, &possible, &unheld] {
        assert_eq!(verdicts(unsure), stated(Verdict::PossiblyBroken));
    }
    let holds = |(_, record): &(Option<i32>, Record)| {
        let rules = record.rules.items().iter();
        let stated = rules.filter(|rule| rule.id == "stated");
        stated.map(|rule| rule.holds_possible).collect::<Vec<_>>()
    };
    assert_eq!(
        [&left, &possible, &unheld].map(holds),
        [vec![false], vec![true], vec![false]]
    );
    let cycle = || ("ordy/no-cycle-at-import".to_owned(), Verdict::Broken);
    assert_eq!(beside.0, Some(4));
    assert!(verdicts(&beside).contains(&cycle()));
    assert_eq!((none.0, verdicts(&none)), (Some(4), vec![cycle()]));
    assert_eq!((without.0, verdicts(&without)), (Some(0), Vec::new()));
    let read = without.1.configuration.as_ref().unwrap();
    assert_eq!(read.declined, ["ordy/no-cycle-at-import"]);
    let judged: Vec<&str> = without
        .1
        .rules
        .items()
        .iter()
        .map(|rule| rule.id.as_str())
        .collect();
    assert_eq!(judged, ["ordy/no-missing-import"]);
}

/// Returns the code and the verdict of each finding of `record`.
fn verdicts_of(record: &Record) -> Vec<(String, Verdict)> {
    let found = record.findings.items().iter();
    found
        .map(|finding| (finding.code.clone(), finding.verdict))
        .collect()
}

/// A check's record names its rules in the order of their ids, and its findings of the declarations in the order of their places (12.10 of `docs/spec/rules.md`).
///
/// Scenario: `ordy.toml` declares, at line 1, the forbid `zeta` to `shop/gone.py`, and at line 6 the forbid `alpha` to `shop/lost.py`, neither of which is there; both report.
///
/// Expected behavior:
/// - the declared rules are named `alpha` and then `zeta`;
/// - the findings of the declarations are `zeta`'s, at line 1, and then `alpha`'s, at line 6.
#[test]
fn the_record_names_its_rules_by_id_and_its_findings_of_the_declarations_by_place() {
    let room = Room::changed("declared-order", &[("shop/a.py", "")]).unwrap();
    let rule = |id: &str, to: &str| {
        format!(
            "[[forbid]]\nid = \"{id}\"\nfrom = \"shop/a.py\"\nto = \"{to}\"\nmode = \"report\"\n"
        )
    };
    let configuration = format!(
        "{}{}",
        rule("zeta", "shop/gone.py"),
        rule("alpha", "shop/lost.py")
    );

    let printed = room.under(&configuration).unwrap();
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).unwrap();

    let formats::Outcome::Result { result, .. } = output.outcome() else {
        panic!("the check is refused: {line}");
    };
    let rules = result["rules"]["rules"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let found = result["declarations"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let ids: Vec<String> = rules
        .iter()
        .filter(|rule| !rule["declared"].is_null())
        .map(|rule| rule["id"].to_string())
        .collect();
    let places: Vec<String> = found
        .iter()
        .map(|found| format!("{}:{}", found["code"], found["line"]))
        .collect();
    assert_eq!(ids, ["\"alpha\"", "\"zeta\""], "{line}");
    assert_eq!(places, ["\"zeta\":1", "\"alpha\":6"], "{line}");
}

/// A rule that names the member in hand, judged on no graph, weighs no file that the change leaves unread: the check answers, the rule not judged.
///
/// Scenario: a change makes `shop/clients/http.py` a text that the grammar refuses, which `shop/web.py` imports; `ordy.toml` declines both default rules and declares, one at a time, a forbid from `self` to `shop/web.py`, and an acyclic rule whose members are `self` and `shop`.
///
/// Expected behavior:
/// - each check answers and exits `4`, its one rule not judged.
#[test]
fn a_rule_judged_on_no_graph_weighs_no_unread_file() {
    let room = Room::changed(
        "declared-unbound",
        &[
            ("shop/__init__.py", ""),
            ("shop/web.py", "import shop.clients.http\n"),
            ("shop/clients/__init__.py", ""),
            ("shop/clients/http.py", "def (:\n"),
        ],
    )
    .unwrap();
    let declined = "decline = [\"ordy/no-cycle-at-import\", \"ordy/no-missing-import\"]\n";
    let rules = [
        "[[forbid]]\nid = \"stated\"\nfrom = \"self\"\nto = \"shop/web.py\"\n",
        "[[acyclic]]\nid = \"stated\"\nmembers = [\"self\", \"shop\"]\n",
    ];

    for rule in rules {
        let printed = room.under(&format!("{declined}{rule}")).unwrap();
        let record = recorded(&printed).unwrap();

        let verdicts: Vec<Verdict> = record
            .rules
            .items()
            .iter()
            .map(|rule| rule.verdict)
            .collect();
        assert_eq!(printed.status.code(), Some(4), "{rule}");
        assert_eq!(verdicts, [Verdict::NotJudged], "{rule}");
    }
}

/// A rule whose subject holds no path, unit or kind does not match nothing, whatever its members; and a pattern that matches nothing is named in its canonical form (1.24 of `docs/spec/rules.md`, 12.11).
///
/// Scenario: `shop/clients/http.py` imports `httpx`, and nothing imports `shop/web.py`. `ordy.toml` declines both default rules and declares, one at a time, a forbid from `importers(ext:httpx)` to `shop/web.py`, one from `dependents(ext:httpx)`, and then one from `shop/clients` to `//shop/nothing/`, which is not there, in `mode = "report"`.
///
/// Expected behavior:
/// - the first two exit `0` with no finding of the declarations, each rule judged and kept;
/// - the third exits `4` with one finding, of the path, named `shop/nothing`.
#[test]
fn a_subject_of_no_path_unit_or_kind_never_matches_nothing() {
    let room = Room::changed(
        "declared-external",
        &[
            ("shop/__init__.py", ""),
            ("shop/web.py", ""),
            ("shop/clients/__init__.py", ""),
            ("shop/clients/http.py", "import httpx\n"),
        ],
    )
    .unwrap();
    let declined = "decline = [\"ordy/no-cycle-at-import\", \"ordy/no-missing-import\"]\n";
    let rule = |from: &str, to: &str| {
        format!(
            "{declined}[[forbid]]\nid = \"stated\"\nfrom = \"{from}\"\nto = \"{to}\"\nmode = \"report\"\n"
        )
    };

    for from in ["importers(ext:httpx)", "dependents(ext:httpx)"] {
        let printed = room.under(&rule(from, "shop/web.py")).unwrap();
        let record = recorded(&printed).unwrap();

        let verdicts: Vec<Verdict> = record
            .rules
            .items()
            .iter()
            .map(|rule| rule.verdict)
            .collect();
        assert_eq!(printed.status.code(), Some(0), "{from}");
        assert_eq!(record.declarations.len(), 0, "{from}");
        assert_eq!(verdicts, [Verdict::Kept], "{from}");
    }
    let printed = room
        .under(&rule("shop/clients", "//shop/nothing/"))
        .unwrap();
    let record = recorded(&printed).unwrap();
    let names: Vec<Option<String>> = record
        .declarations
        .iter()
        .map(|found| found.name.clone())
        .collect();
    assert_eq!(printed.status.code(), Some(4));
    assert_eq!(names, [Some("shop/nothing".to_owned())]);
}

/// A held rule that the change keeps refuses nothing: the check exits `0`, the rule kept.
///
/// Scenario: a change makes `shop/sure.py` import `shop.b`; `ordy.toml` declines the cycle rule and declares a forbid, with no mode, from `shop/sure.py` to `shop/c.py`, which nothing imports.
///
/// Expected behavior:
/// - the check exits `0`, the rule `stated` kept, with no finding and refusing nothing.
#[test]
fn a_held_rule_that_the_change_keeps_exits_0() {
    let room = Room::changed(
        "declared-kept",
        &[
            ("shop/__init__.py", ""),
            ("shop/sure.py", "import shop.b\n"),
            ("shop/b.py", ""),
            ("shop/c.py", ""),
        ],
    )
    .unwrap();
    let configuration = "decline = [\"ordy/no-cycle-at-import\"]\n[[forbid]]\nid = \"stated\"\nfrom = \"shop/sure.py\"\nto = \"shop/c.py\"\n";

    let printed = room.under(configuration).unwrap();
    let record = recorded(&printed).unwrap();

    let stated: Vec<Verdict> = record
        .rules
        .items()
        .iter()
        .filter(|rule| rule.id == "stated")
        .map(|rule| rule.verdict)
        .collect();
    assert_eq!(printed.status.code(), Some(0));
    assert_eq!(stated, [Verdict::Kept]);
    assert_eq!(verdicts_of(&record), Vec::new());
    assert!(!record.refuses);
}

/// What of a declared rule matches nothing fails the check whatever the rule's mode, each such finding at the rule's line, and every rule is judged all the same (12.11 of `docs/spec/rules.md`).
///
/// Scenario: a change makes `shop/a.py` import `shop.b`. `ordy.toml` declares, all in `mode = "report"`, a rule at line 1 whose second set names `shop/gone.py`, which is not there, beside `shop/b.py`; and one at line 7 whose members are `shop/lost`, which is not there either, and which names the unit `shop`. Then the first rule alone is declared with no such path.
///
/// Expected behavior:
/// - the first check exits `4`; its findings of the declarations are one of the path `shop/gone.py` at line 1, and one each of the path `shop/lost`, of the unit `shop` and of the rule with no member at line 7, each `matches_nothing`, with a message that names it and a fix, and each refusing;
/// - each names its pattern in its canonical form, `shop/gone.py`, `shop/lost` and `unit:shop`, and the rule's own names none;
/// - both its rules are judged, the first broken by the import;
/// - the second check exits `0` with no such finding.
#[test]
fn what_of_a_declared_rule_matches_nothing_fails_the_check_and_every_rule_is_judged() {
    let room = Room::changed(
        "declared-nothing",
        &[
            ("shop/__init__.py", ""),
            ("shop/a.py", "import shop.b\n"),
            ("shop/b.py", ""),
        ],
    )
    .unwrap();
    let first = |to: &str| {
        format!(
            "[[forbid]]\nid = \"first\"\nfrom = \"shop/a.py\"\nto = {to}\nmode = \"report\"\n\n"
        )
    };
    let lost = "[[acyclic]]\nid = \"second\"\nmembers = [\"shop/lost\", \"unit:shop\"]\nmode = \"report\"\n";

    let printed = room
        .under(&format!(
            "{}{lost}",
            first("[\"shop/b.py\", \"shop/gone.py\"]")
        ))
        .unwrap();
    let clean = room.under(&first("\"shop/b.py\"")).unwrap();

    assert_eq!(printed.status.code(), Some(4));
    let record = recorded(&printed).unwrap();
    let at: Vec<(&str, u64)> = record
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.declared.line))
        .collect();
    assert_eq!(
        at,
        [("first", 1), ("second", 7), ("second", 7), ("second", 7)]
    );
    for found in &record.declarations {
        assert_eq!(found.says, formats::MATCHES_NOTHING);
        assert!(found.refuses);
        assert_ne!(found.fix, "");
    }
    let nothing = ["`shop/gone.py`", "`shop/lost`", "`unit:shop`", "no member"];
    let told = nothing.map(|words| {
        let told = record.declarations.iter();
        told.filter(|found| found.message.contains(words)).count()
    });
    assert_eq!(told, [1; 4], "{:?}", record.declarations);
    let mut named: Vec<Option<&str>> = record
        .declarations
        .iter()
        .map(|found| found.name.as_deref())
        .collect();
    named.sort_unstable();
    assert_eq!(
        named,
        [
            None,
            Some("shop/gone.py"),
            Some("shop/lost"),
            Some("unit:shop")
        ]
    );
    let verdicts: Vec<Verdict> = record
        .rules
        .items()
        .iter()
        .filter(|rule| rule.declared.is_some())
        .map(|rule| rule.verdict)
        .collect();
    assert_eq!(verdicts, [Verdict::Broken, Verdict::Kept]);
    assert_eq!(clean.status.code(), Some(0));
    assert_eq!(recorded(&clean).unwrap().declarations, []);
}
