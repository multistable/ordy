// SPDX-License-Identifier: MIT OR Apache-2.0
//! Forbids whose subject and second set share a file, drawn over one repository: every record that the check writes is read back by the program's own reader and rendered for a person, each breach of no hop at its member's file of the second set (1.5 of `docs/spec/rules.md`, 4.2 of `docs/spec/record.md`).

use std::fmt::Write as _;

use formats::Finding;

use super::Room;
use crate::checked::{asked, recorded};
use crate::profile::placed;

/// The tree committed: the packages `a`, `a/b` and `shop`, whose units
/// `sales` and `billing` the configuration declares, with the texts that
/// the working tree gives them.
const TREE: [(&str, &str); 11] = [
    ("a/__init__.py", ""),
    ("a/b/__init__.py", ""),
    ("a/b/x.py", "import a.c\n"),
    ("a/c.py", ""),
    ("shop/__init__.py", ""),
    ("shop/sales/__init__.py", ""),
    ("shop/sales/api/__init__.py", ""),
    ("shop/sales/api/quote.py", "import shop.sales.orders\n"),
    ("shop/sales/orders.py", ""),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/ledger.py", "import shop.sales.api.quote\n"),
];

/// The files that the change adds, which the base lacks.
const ADDED: [(&str, &str); 4] = [
    ("a/b/w.py", ""),
    ("a/b/z.py", "import a.b.x\n"),
    ("shop/sales/api/new.py", ""),
    ("shop/sales/new.py", "import shop.sales.api.new\n"),
];

/// The subjects and second sets that a forbid is drawn from, each pair
/// sharing a file: paths, a unit, `self` and operators over them.
const PAIRS: [(&str, &str); 12] = [
    ("a", "a/b"),
    ("//a/b", "a"),
    ("a/b/z.py", "a/b"),
    ("a", "self"),
    ("shop", "shop/sales/api"),
    ("unit:sales", "shop/sales/api"),
    ("unit:sales", "self"),
    ("shop/sales", "unit:sales"),
    ("a union shop/sales/api", "reach(shop/sales/api)"),
    ("//shop except shop/billing", "shop/sales"),
    ("reach(a/b/z.py)", "a/b"),
    ("a/b", "dependents(a/c.py)"),
];

/// The keys that a forbid may take beside its sets.
const KEYS: [&str; 5] = [
    "",
    "direct = true\n",
    "when = \"at-import\"\n",
    "avoiding = \"a/c.py\"\n",
    "mode = \"report\"\n",
];

/// A draw of numbers, the same for one seed.
struct Draw(u64);

impl Draw {
    /// Returns a number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(bound.max(1)).unwrap_or(1)).unwrap_or(0)
    }

    /// Returns one of `items`.
    fn pick<T: Copy + Default>(&mut self, items: &[T]) -> T {
        items
            .get(self.below(items.len()))
            .copied()
            .unwrap_or_default()
    }
}

/// Returns a configuration drawn: the units of `shop/*`, open, and one to
/// three forbids, each of a pair of `PAIRS`, with a key.
fn drawn(draw: &mut Draw) -> String {
    let mut configuration = "[[units]]\nmatch = \"shop/*\"\nopen = true\n".to_owned();
    for at in 0..=draw.below(3) {
        let ((from, to), key) = (draw.pick(&PAIRS), draw.pick(&KEYS));
        let _ = write!(
            configuration,
            "\n[[forbid]]\nid = \"f{at}\"\nfrom = \"{from}\"\nto = \"{to}\"\n{key}"
        );
    }
    configuration
}

/// Returns, of `findings`, each of no hop with whether its span stands at
/// the file of the second set that it reaches, with no line.
fn of_no_hop(findings: &[Finding]) -> Vec<bool> {
    findings
        .iter()
        .filter(|finding| finding.chain.is_empty())
        .map(|finding| {
            let reached = finding.fingerprint.last().map(String::as_str);
            finding.span.line.is_none() && Some(finding.span.file.as_str()) == reached
        })
        .collect()
}

/// Every record that the check writes of forbids whose subject and second set share a file is read back by the program's own reader and rendered for a person, each breach of no hop at its file.
///
/// Scenario: a repository of `TREE` whose change adds `ADDED`; over the seeds 1 to 12, a configuration of the open units of `shop/*` and one to three forbids is drawn, each of a subject and a second set that share a file, a pair of `PAIRS`, and a key of `KEYS`, and the check is asked against `HEAD` as a record, and again with `--human`.
///
/// Expected behavior:
/// - each record is read back by the program's own reader;
/// - each rendering for a person is the check's, and no dump of the line;
/// - each finding of no hop, new or owed, stands at the file of the second set that it reaches, with no line;
/// - findings of no hop are drawn, four new at least and twenty owed.
#[test]
fn every_record_of_forbids_whose_sets_share_a_file_is_read_back_and_rendered() {
    let room = Room::changed("declared-shared", &TREE).unwrap();
    for (path, text) in ADDED {
        placed(&room.folder, path, text).unwrap();
    }
    let (mut new, mut owed) = (0, 0);
    for seed in 1..=12_u64 {
        let mut draw = Draw(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let configuration = drawn(&mut draw);

        let printed = room.under(&configuration).unwrap();
        let human = asked(
            &room.folder,
            &room.home,
            &["check", "--base", "HEAD", "--human"],
        )
        .unwrap();

        let record = recorded(&printed).unwrap_or_else(|line| panic!("seed {seed}: {line}"));
        let rendered = String::from_utf8_lossy(&human.stdout);
        assert!(
            !rendered.contains("format_version"),
            "seed {seed}: {rendered}"
        );
        let findings = of_no_hop(record.findings.items());
        let owing = record.owed.as_ref().map_or(&[][..], |owed| owed.items());
        let owing = of_no_hop(owing);
        assert!(
            findings.iter().chain(&owing).all(|at| *at),
            "seed {seed}: {configuration}"
        );
        new += findings.len();
        owed += owing.len();
    }
    assert!(new >= 4 && owed >= 20, "{new}, {owed}");
}
