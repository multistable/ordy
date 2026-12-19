// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record names a breach with the accept that takes it on, and with none where none does, and its own reader and `--human` read it back: a breach that a standing accept's ends name and that the change adds, and one that a second accept takes on; and how many owed breaches no accept takes on, counted past the rules that it names (16.6 of `docs/spec/rules.md`, 2, 4, 6.10 and 6.11 of `docs/spec/record.md`).

use std::path::PathBuf;
use std::process::Output;

use formats::{Record, State};

use super::{asked, recorded};
use crate::lines::committed;
use crate::profile::{fresh, placed};

/// The files of `pkg`: `app/a.py` imports `lib/b.py`, which imports
/// `db/c.py`.
const PKG: [(&str, &str); 8] = [
    ("pkg/__init__.py", ""),
    ("pkg/app/__init__.py", ""),
    ("pkg/app/a.py", "import pkg.lib.b\n"),
    ("pkg/lib/__init__.py", ""),
    ("pkg/lib/b.py", "import pkg.db.c\n"),
    ("pkg/db/__init__.py", ""),
    ("pkg/db/c.py", "c = 1\n"),
    ("pkg/db/d.py", "d = 1\n"),
];

/// A forbid of what `pkg/app/a.py` reaches of `pkg/db`, and at line 6 an
/// accept of it with those two ends.
const ACCEPTED: &str = "\
[[forbid]]
id = \"app-no-db\"
from = \"pkg/app/a.py\"
to = \"pkg/db\"

[[accept]]
rule = \"app-no-db\"
from = \"pkg/app/a.py\"
to = \"pkg/db\"
why = \"The app reads the store until the port lands.\"
owner = \"app\"
";

/// A second accept, at line 13 below `ACCEPTED`, of the breach to
/// `pkg/db/d.py`.
const SECOND: &str = "
[[accept]]
rule = \"app-no-db\"
from = \"pkg/app/a.py\"
to = \"pkg/db/d.py\"
why = \"It moves with the rest.\"
owner = \"app\"
";

/// Returns, in a folder of its own named `name`, a repository whose one
/// revision holds `PKG` and `ordy.toml` with `declared`, and whose working
/// tree's `lib/b.py` imports `db/d.py` too and whose `ordy.toml` holds
/// `head`; with the record that the program writes of the change, and what
/// `--human` prints of it.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn checked(name: &str, (declared, head): (&str, &str)) -> (Result<Record, String>, String) {
    let (folder, home): (PathBuf, PathBuf) = fresh(name).unwrap();
    let mut files = PKG.to_vec();
    files.push(("ordy.toml", declared));
    assert!(committed(&folder, &home, &files).unwrap());
    placed(
        &folder,
        "pkg/lib/b.py",
        "import pkg.db.c\nimport pkg.db.d\n",
    )
    .unwrap();
    placed(&folder, "ordy.toml", head).unwrap();
    let words = ["check", "--base", "HEAD"];
    let printed: Output = asked(&folder, &home, &words).unwrap();
    let human: Output = asked(&folder, &home, &[&words[..], &["--human"]].concat()).unwrap();
    (
        recorded(&printed),
        String::from_utf8_lossy(&human.stdout).into_owned(),
    )
}

/// Returns each finding of `found` of `app-no-db`, by the file that it
/// reaches, with its state and the line of its accept.
fn named(found: &[formats::Finding]) -> Vec<(String, State, Option<u64>)> {
    let each = found.iter().filter(|finding| finding.code == "app-no-db");
    let each = each.map(|finding| {
        let line = finding.accept.as_ref().map(|accept| accept.line);
        let reached = finding.fingerprint.last().cloned().unwrap_or_default();
        (reached, finding.state, line)
    });
    each.collect()
}

/// A breach that the change adds and that a standing accept's ends name is new and written with no accept, and the record is read back by the program's own reader and by `--human`.
///
/// Scenario: a repository whose revision holds `PKG` and `ACCEPTED`; the working tree's `lib/b.py` imports `db/d.py` too; the check is asked as a record and with `--human`.
///
/// Expected behavior:
/// - the record is read back; `a.py` to `db/d.py` is new, with no accept; `a.py` to `db/__init__.py` and to `db/c.py` are accepted, with the accept at line 6;
/// - `--human` shows the rule's counts, `1 new, 2 owed (2 accepted), 0 paid`.
#[test]
fn a_breach_that_no_accept_takes_on_is_written_with_none_and_read_back() {
    let (record, human) = checked("declared-accepted-new", (ACCEPTED, ACCEPTED));

    let record = record.unwrap();
    let owed: Vec<formats::Finding> = record
        .owed
        .iter()
        .flat_map(formats::Shown::items)
        .cloned()
        .collect();
    assert_eq!(
        named(record.findings.items()),
        [("pkg/db/d.py".to_owned(), State::New, None)]
    );
    assert_eq!(
        named(&owed),
        [
            ("pkg/db/__init__.py".to_owned(), State::Accepted, Some(6)),
            ("pkg/db/c.py".to_owned(), State::Accepted, Some(6))
        ]
    );
    assert!(
        human.contains("app-no-db: 1 new, 2 owed (2 accepted), 0 paid"),
        "{human}"
    );
}

/// A breach that a standing accept's ends name and the change adds is written with the first accept that takes it on, a second, new one, and the record is read back.
///
/// Scenario: as above, the working tree's `ordy.toml` holding `ACCEPTED` and `SECOND`.
///
/// Expected behavior:
/// - the record is read back; no breach is new; `a.py` to `db/d.py` is accepted with the accept at line 13, the others with the one at line 6;
/// - `--human` shows `0 new, 3 owed (3 accepted), 0 paid`.
#[test]
fn a_breach_is_written_with_the_first_accept_that_takes_it_on() {
    let head = format!("{ACCEPTED}{SECOND}");
    let (record, human) = checked("declared-accepted-second", (ACCEPTED, &head));

    let record = record.unwrap();
    let owed: Vec<formats::Finding> = record
        .owed
        .iter()
        .flat_map(formats::Shown::items)
        .cloned()
        .collect();
    assert_eq!(named(record.findings.items()), []);
    assert_eq!(
        named(&owed),
        [
            ("pkg/db/__init__.py".to_owned(), State::Accepted, Some(6)),
            ("pkg/db/c.py".to_owned(), State::Accepted, Some(6)),
            ("pkg/db/d.py".to_owned(), State::Accepted, Some(13))
        ]
    );
    assert!(
        human.contains("app-no-db: 0 new, 3 owed (3 accepted), 0 paid"),
        "{human}"
    );
}

/// Returns the files of a repository whose package `owes` holds `store.py` and 25 modules, `m00.py` to `m24.py`, each importing it; and an `ordy.toml` with a forbid from each module to `store.py`, the first `accepted` of them with an accept of that breach.
fn owing(accepted: usize) -> Vec<(String, String)> {
    let mut files = vec![
        ("owes/__init__.py".to_owned(), String::new()),
        ("owes/store.py".to_owned(), "s = 1\n".to_owned()),
    ];
    let mut tables = Vec::new();
    for at in 0..25 {
        let (module, id) = (format!("owes/m{at:02}.py"), format!("m{at:02}-no-store"));
        let ends = format!("from = \"{module}\"\nto = \"owes/store.py\"\n");
        tables.push(format!("[[forbid]]\nid = \"{id}\"\n{ends}\n"));
        if at < accepted {
            let why = "why = \"It moves.\"\nowner = \"owes\"\n";
            tables.push(format!("[[accept]]\nrule = \"{id}\"\n{ends}{why}\n"));
        }
        files.push((module, "import owes.store\n".to_owned()));
    }
    files.push(("ordy.toml".to_owned(), tables.concat()));
    files
}

/// Of more rules than the record names, it counts the owed breaches that no accept takes on, which the rules that it names cannot tell.
///
/// Scenario: a repository whose revision holds `owing(10)`: 25 forbids, each owing the one breach of its module's import of `store.py`, the first 10 with a standing accept of it; the check is asked of the unchanged working tree against `HEAD`.
///
/// Expected behavior:
/// - the record is read back; it counts 27 rules, the default ones among them, names 20 and says that it names fewer; it counts 25 owed breaches;
/// - `unaccepted` counts 15 certain breaches and no possible one, where the named rules' owed breaches less their accepted ones are 10.
#[test]
fn the_record_counts_the_owed_breaches_that_no_accept_takes_on_past_the_rules_it_names() {
    let (folder, home): (PathBuf, PathBuf) = fresh("declared-accepted-unnamed").unwrap();
    let files = owing(10);
    let lent: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    assert!(committed(&folder, &home, &lent).unwrap());

    let record = recorded(&asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap()).unwrap();

    let rules = &record.rules;
    let owed = record.owed.as_ref().map(formats::Shown::total);
    assert_eq!(
        (rules.total(), rules.count(), rules.truncated(), owed),
        (27, 20, true, Some(25))
    );
    let named: u64 = rules
        .items()
        .iter()
        .filter_map(|rule| {
            let owed = rule.counts?.owed.certain;
            Some(owed.saturating_sub(rule.accepted.map_or(0, |accepted| accepted.certain)))
        })
        .sum();
    assert_eq!(
        (record.unaccepted, named),
        (
            Some(formats::Split {
                certain: 15,
                possible: 0
            }),
            10
        )
    );
}
