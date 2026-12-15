// SPDX-License-Identifier: MIT OR Apache-2.0
//! The case `docs/spec/cases/u02-layered-monorepo.md` as a root file: its first layer's rules, written as this version declares them, over a tree whose text gives the first layer's edges, find the breaches that the case records.
//!
//! The root file declares the contexts and the vendors as units, so that
//! the vendors' peers are one rule judged unit by unit, as the case's, and
//! each breach is held with its member.

use std::collections::BTreeMap;

use formats::Verdict;
use toml::de::DeTable;

use super::Room;
use crate::checked::recorded;
use crate::stated::{at, block, tables, text};

/// The case, as the tree holds it.
const CASE: &str = include_str!("../../../../../../../docs/spec/cases/u02-layered-monorepo.md");

/// The tree whose text gives the edges of the case's first layer, each file with its text: `rates.py` asks for `http` of a package that binds that name itself, when a function runs, so that its edge to the client is possible and later.
const TREE: [(&str, &str); 10] = [
    ("clients/__init__.py", "http = None\n"),
    ("clients/http.py", ""),
    (
        "contexts/billing/application/send.py",
        "import contexts.billing.domain.invoice\nimport contexts.billing.infrastructure.mail\n",
    ),
    (
        "contexts/billing/domain/invoice.py",
        "from typing import TYPE_CHECKING\n\nimport contexts.billing.domain.rates\n\nif TYPE_CHECKING:\n    import clients.http\n",
    ),
    (
        "contexts/billing/domain/rates.py",
        "def client():\n    from clients import http\n\n    return http\n",
    ),
    (
        "contexts/billing/infrastructure/mail.py",
        "import vendors.post.api\n",
    ),
    (
        "contexts/orders/application/place.py",
        "import contexts.billing.application.send\nimport contexts.orders.domain.order\n",
    ),
    ("contexts/orders/domain/order.py", ""),
    ("vendors/pay/api.py", "import vendors.post.api\n"),
    ("vendors/post/api.py", ""),
];

/// The first layer's units and rules as a root file declares them.
const CONFIGURATION: &str = "\
[[units]]
match = \"contexts/*\"
open = true

[[units]]
match = \"vendors/*\"
open = true

[[forbid]]
id = \"domain-loads-no-client\"
from = \"contexts/billing/domain\"
to = \"clients/http.py\"

[[forbid]]
id = \"vendors-are-peers\"
from = \"unit:pay union unit:post\"
to = \"siblings(self)\"

[[forbid]]
id = \"billing-loads-no-orders\"
from = \"unit:billing\"
to = \"unit:orders\"
";

/// The case's rule that each declared rule restates.
const RESTATED: [(&str, &str); 3] = [
    ("domain-loads-no-client", "billing/domain-loads-no-client"),
    ("vendors-are-peers", "vendors-are-peers"),
    (
        "billing-loads-no-orders",
        "context-map/billing-loads-no-orders",
    ),
];

/// A breach as the case records one: its member, a file or a unit's name;
/// the file or the package that it reaches; the files of its chain; and its
/// certainty.
pub(super) type Breach = (String, String, Vec<String>, String);

/// Returns each rule of the first layer `layer` with the breaches that it records, in order.
pub(super) fn judged(layer: &DeTable<'_>) -> Result<BTreeMap<String, Vec<Breach>>, String> {
    let mut judged = BTreeMap::new();
    for judgment in tables(at(layer, "judged")?)? {
        let mut breaches = Vec::new();
        for breach in tables(at(judgment, "breaches")?)? {
            let chain = at(breach, "chain")?.as_array().ok_or("no chain")?;
            let chain = chain
                .iter()
                .map(|file| text(file.get_ref()).map(str::to_owned));
            breaches.push((
                text(at(breach, "member")?)?.to_owned(),
                text(at(breach, "reached")?)?.to_owned(),
                chain.collect::<Result<Vec<String>, String>>()?,
                text(at(breach, "certainty")?)?.to_owned(),
            ));
        }
        breaches.sort();
        judged.insert(text(at(judgment, "rule")?)?.to_owned(), breaches);
    }
    Ok(judged)
}

/// The first layer of the layered monorepo, declared in a root file, gives the breaches that the case records.
///
/// Scenario: the case's first layer is read for the breaches of each of its three rules. A repository holds its nine files and the client's package, whose text gives its edges, all of it new against a base whose files import nothing; `ordy.toml` declares the contexts and the vendors as open units, and the three rules, the vendors' and the context map's over units.
///
/// Expected behavior:
/// - each breach is the case's, by its member, what it reaches, its chain and its certainty;
/// - the domain's rule finds the case's two breaches, both possible, one for each file, and the rule is possibly broken;
/// - the vendors' rule finds its one, certain, of the unit `pay`;
/// - the context map's rule is kept;
/// - the check exits `4`, for the vendors' breach.
#[test]
fn the_layered_monorepo_s_first_layer_declared_in_a_root_file_gives_its_recorded_breaches() {
    let layer = block(CASE, "toml layer-1");
    let recorded_there = judged(DeTable::parse(&layer).unwrap().get_ref()).unwrap();
    let room = Room::changed("declared-layers", &TREE).unwrap();

    let printed = room.under(CONFIGURATION).unwrap();
    let record = recorded(&printed).unwrap();

    let mut found: BTreeMap<String, Vec<Breach>> = BTreeMap::new();
    for (id, restated) in RESTATED {
        let breaches = found.entry(restated.to_owned()).or_default();
        for finding in record
            .findings
            .items()
            .iter()
            .filter(|finding| finding.code == id)
        {
            let certainty = match finding.verdict {
                Verdict::PossiblyBroken => "possible",
                Verdict::Kept | Verdict::Broken | Verdict::NotJudged => "certain",
            };
            breaches.push((
                finding.fingerprint[0].clone(),
                finding.fingerprint[1].clone(),
                super::route(finding)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                certainty.to_owned(),
            ));
        }
        breaches.sort();
    }
    assert_eq!(found, recorded_there);
    let verdicts: BTreeMap<&str, Verdict> = record
        .rules
        .items()
        .iter()
        .filter(|rule| rule.declared.is_some())
        .map(|rule| (rule.id.as_str(), rule.verdict))
        .collect();
    assert_eq!(
        verdicts,
        BTreeMap::from([
            ("domain-loads-no-client", Verdict::PossiblyBroken),
            ("vendors-are-peers", Verdict::Broken),
            ("billing-loads-no-orders", Verdict::Kept),
        ])
    );
    assert_eq!(printed.status.code(), Some(4));
}
