// SPDX-License-Identifier: MIT OR Apache-2.0
//! Exceptions and accepts written into a record by the program and read back by its own reader: an accepted breach among the owed, with its accept, its rule's counts, and an exception that masks nothing at its own line (section 16 of `docs/spec/rules.md`, 3, 4 and 6.10 of `docs/spec/record.md`).

use formats::State;

use super::Room;
use crate::checked::recorded;
use crate::profile::placed;

/// The shop's open units `sales` and `billing`, `billing` importing
/// `sales`, and `shop/kernel.py`.
const TREE: [(&str, &str); 6] = [
    ("shop/__init__.py", ""),
    ("shop/kernel.py", "x = 1\n"),
    ("shop/sales/__init__.py", ""),
    ("shop/sales/order.py", "x = 1\n"),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/ledger.py", "import shop.sales.order\n"),
];

/// A root of the open units of `shop/*`, which make no rule.
const OPEN: &str = "\
[[units]]
match = \"shop/*\"
open = true
";

/// `billing`'s local file: a rule on what it names of `sales`, an accept
/// of the breach of `ledger.py`, and an exception that masks nothing.
const BILLING: &str = "\
[[forbid]]
id = \"names-no-sales\"
from = \".\"
to = \"../sales\"
direct = true

[[accept]]
rule = \"names-no-sales\"
from = \"ledger.py\"
to = \"../sales/order.py\"
why = \"The ledger reads orders until the port lands.\"
owner = \"billing\"

[[exceptions]]
rule = \"names-no-sales\"
from = \"ledger.py\"
to = \"../kernel.py\"
why = \"It names the kernel.\"
";

/// An accepted breach is written among the owed with its accept, its rule's counts say it, and the program's own reader reads the record back; an exception that masks nothing stands at its own line.
///
/// Scenario: a repository of `TREE`, whose base holds its files empty, declares `OPEN`, and `shop/billing/ordy.toml` holds `BILLING`; the check is asked as a record.
///
/// Expected behavior:
/// - the record is read back, and refuses the change;
/// - `billing/names-no-sales` is broken, with no breach new, one certain owed and one certain accepted;
/// - its one owed finding is `accepted`, of `shop/billing/ledger.py` and `shop/sales/order.py`, with the accept at the local file's line 7, its why and its owner;
/// - one finding of the declarations: `exception_matches_nothing` of `billing/names-no-sales` at the local file's line 14, saying what an exception masks, of every exception alike.
#[test]
fn an_accepted_breach_and_an_exception_of_nothing_are_written_and_read_back() {
    let room = Room::changed("declared-asides", &TREE).unwrap();
    placed(&room.folder, "shop/billing/ordy.toml", BILLING).unwrap();

    let printed = room.under(OPEN).unwrap();

    let record = recorded(&printed).unwrap();
    assert!(record.refuses);
    let rule = record
        .rules
        .items()
        .iter()
        .find(|rule| rule.id == "billing/names-no-sales")
        .unwrap();
    let counts = rule.counts.unwrap();
    let one = formats::Split {
        certain: 1,
        possible: 0,
    };
    assert_eq!(
        (counts.new.total(), counts.owed, rule.accepted),
        (0, one, Some(one))
    );
    let owed: Vec<_> = record
        .owed
        .iter()
        .flat_map(formats::Shown::items)
        .map(|finding| {
            let accept = finding.accept.as_ref().map(|accept| {
                (
                    accept.file.as_str(),
                    accept.line,
                    accept.why.as_str(),
                    accept.owner.as_str(),
                )
            });
            (finding.state, finding.fingerprint.clone(), accept)
        })
        .collect();
    assert_eq!(
        owed,
        [(
            State::Accepted,
            vec![
                "shop/billing/ledger.py".to_owned(),
                "shop/sales/order.py".to_owned()
            ],
            Some((
                "shop/billing/ordy.toml",
                7,
                "The ledger reads orders until the port lands.",
                "billing"
            ))
        )]
    );
    let told: Vec<_> = record
        .declarations
        .iter()
        .map(|found| {
            (
                found.says.as_str(),
                found.code.as_str(),
                found.declared.file.as_str(),
                found.declared.line,
                found.message.as_str(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [(
            "exception_matches_nothing",
            "billing/names-no-sales",
            "shop/billing/ordy.toml",
            14,
            "The exception masks no import that is a breach of the rule `billing/names-no-sales` on the head, or a step of one, with an end in its unit where a unit's file holds it."
        )]
    );
}
