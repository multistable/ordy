// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration that `ordy init` drafts, checked: nothing owed and nothing new for what stands, whatever form the code gives it, a new breach for an import that the draft does not grant, and nothing written where a draft is refused.

use std::path::Path;
use std::process::Output;

use formats::Outcome;

use super::{asked, recorded};
use crate::lines::committed;
use crate::profile::{fresh, placed};

/// A shop of four packages and a module, and the tests beside them: an import at the top of a file, one inside a function, one for a type checker alone, one that is guarded, relative ones, one of the shop's own `__init__.py`, and one of a name that opens with `_`.
const SHOP: [(&str, &str); 12] = [
    ("shop/__init__.py", "VERSION = \"1\"\n"),
    ("shop/money.py", "class Money: ...\n"),
    ("shop/sales/__init__.py", "from .orders import Order\n"),
    (
        "shop/sales/orders.py",
        "from typing import TYPE_CHECKING\n\nfrom shop import VERSION\nfrom shop.money import Money\n\nif TYPE_CHECKING:\n    from shop.billing.ledger import Ledger\n\nclass Order: ...\n",
    ),
    ("shop/billing/__init__.py", ""),
    (
        "shop/billing/ledger.py",
        "def total():\n    from ..sales import Order\n    return Order\n\nclass Ledger: ...\n",
    ),
    ("shop/billing/_rates.py", "RATE = 1\n"),
    (
        "shop/stock/api/levels.py",
        "from shop.billing._rates import RATE\n",
    ),
    (
        "shop/web/views.py",
        "try:\n    from shop.stock.api import levels\nexcept ImportError:\n    levels = None\n",
    ),
    ("tests/test_web.py", "from shop.web import views\n"),
    ("pyproject.toml", "[project]\nname = \"shop\"\n"),
    ("ordy.toml", "# ours\n[impact]\n"),
];

/// The `ordy.toml` of [`SHOP`] once it is drafted, by 3.2, 3.3, 4.1, 4.3 and 4.6 of `docs/spec/init.md`.
const DRAFT: &str = r#"# ours
[impact]

[[units]]
match = "//shop/billing"
publishes = [
    "_rates.py",
    "ledger.py",
]
reads = ["unit:sales"]

[[units]]
match = "//shop/money"
publishes = ["//shop/money.py"]

[[units]]
match = "//shop/sales"
publishes = ["__init__.py"]
reads = [
    "//shop/__init__.py",
    "unit:billing",
    "unit:money",
]

[[units]]
match = "//shop/stock"
publishes = ["api"]
reads = ["unit:billing"]

[[units]]
match = "//shop/web"
reads = ["unit:stock"]
"#;

/// Returns what the draft that `printed` answers says: its file, the names of its units, in their order, and how many entries of `reads` and of `publishes` they hold; or what it printed in place of the names, where it is no result.
pub(super) fn drafted(printed: &Output) -> (Option<String>, String, [u64; 2]) {
    let line = String::from_utf8_lossy(&printed.stdout);
    let output = formats::Output::read(&line);
    let outcome = output.as_ref().ok().map(formats::Output::outcome);
    let Some(Outcome::Result { result, .. }) = outcome else {
        return (None, line.into_owned(), [0, 0]);
    };
    let at = |at: &str| result.pointer(at);
    let units = at("/units/units").and_then(|units| units.as_array());
    let names = units.into_iter().flatten();
    let names: Vec<&str> = names
        .filter_map(|unit| unit.get("name")?.as_str())
        .collect();
    let count = |key: &str| at(key).map_or(0, |count| count.as_u64().unwrap_or(0));
    (
        at("/file").and_then(|file| Some(file.as_str()?.to_owned())),
        names.join(" "),
        [count("/grants/reads"), count("/grants/publishes")],
    )
}

/// Returns the exit of a check of `folder` against its last commit, with the id of each rule that is not kept.
///
/// # Errors
///
/// What the program printed, where it is no record, or why it did not start.
fn checked(folder: &Path, home: &Path) -> Result<(Option<i32>, Vec<String>), String> {
    let printed = asked(folder, home, &["check", "--base", "HEAD"]);
    let printed = printed.map_err(|error| error.to_string())?;
    let record = recorded(&printed)?;
    let broken = record.rules.items().iter();
    let broken = broken.filter(|rule| rule.verdict != formats::Verdict::Kept);
    Ok((
        printed.status.code(),
        broken.map(|rule| rule.id.clone()).collect(),
    ))
}

/// A draft is kept by the code that it is drafted from, and refuses the next import that it does not grant.
///
/// Scenario: a repository of [`SHOP`], whose `ordy.toml` declares nothing, is given its draft and checked; then a function of the module `money`, which imports nothing today, imports a file of the package `sales` that no file outside it imports, and the change is checked again.
///
/// Expected behavior:
/// - the draft holds the units `billing`, `money`, `sales`, `stock` and `web`, with six entries of `reads`, the shop's `__init__.py` among them, and five of `publishes`;
/// - the `ordy.toml` is [`DRAFT`]: what it held, and then each unit, with an entry a line where a list holds two or more;
/// - the check exits `0`, every rule kept;
/// - with the new import it exits `4`, and the rules that are not kept are what `money` may read and what `sales` publishes.
#[test]
fn a_draft_is_kept_as_the_code_stands_and_refuses_an_import_that_it_does_not_grant() {
    let (folder, home) = fresh("drafted").unwrap();
    let made = committed(&folder, &home, &SHOP).unwrap();

    let first = drafted(&asked(&folder, &home, &["init"]).unwrap());
    let written = std::fs::read_to_string(folder.join("ordy.toml")).unwrap();
    let standing = checked(&folder, &home).unwrap();
    let import = "class Money: ...\n\ndef last():\n    from shop.sales.orders import Order\n    return Order\n";
    placed(&folder, "shop/money.py", import).unwrap();
    let changed = checked(&folder, &home).unwrap();

    assert!(made);
    let units = "billing money sales stock web".to_owned();
    assert_eq!(first, (Some("ordy.toml".to_owned()), units, [6, 5]));
    assert_eq!(written, DRAFT);
    assert_eq!(standing, (Some(0), Vec::new()), "{written}");
    let broken = ["money/reads", "sales/publishes"].map(str::to_owned);
    assert_eq!(changed, (Some(4), broken.to_vec()), "{written}");
}

/// A draft that is refused writes nothing, and one of a codebase with a configuration that declares something is refused each time.
///
/// Scenario: the repository's draft is written, and a second is asked; then, in a repository whose `ordy.toml` is a link to a file that declares nothing, and in one whose `.gitignore` names it, a draft is asked.
///
/// Expected behavior:
/// - the three are refused, with the exits `4`, `4` and `1`;
/// - the first leaves `ordy.toml` as the first draft wrote it, the second the file that the link leads to as it was, and the third makes no file.
#[test]
fn a_refused_draft_writes_nothing() {
    let (folder, home) = fresh("undrafted").unwrap();
    let code = |path: &'static str| {
        [
            ("shop/a.py", "import shop.b\n"),
            ("shop/b.py", ""),
            (path, ""),
        ]
    };
    let drafted = folder.join("drafted");
    let linked = folder.join("linked");
    let ignored = folder.join("ignored");
    let made = [
        committed(&drafted, &home, &code("README.md")).unwrap(),
        committed(&linked, &home, &code("shared.toml")).unwrap(),
        committed(&ignored, &home, &code("README.md")).unwrap(),
    ];
    std::os::unix::fs::symlink("shared.toml", linked.join("ordy.toml")).unwrap();
    placed(&ignored, ".gitignore", "ordy.toml\n").unwrap();
    let first = asked(&drafted, &home, &["init"]).unwrap();
    let read = |path: &Path| std::fs::read_to_string(path).ok();
    let written = read(&drafted.join("ordy.toml"));

    let exits = [&drafted, &linked, &ignored]
        .map(|folder| asked(folder, &home, &["init"]).unwrap().status.code());

    assert_eq!(made, [true; 3]);
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(exits, [Some(4), Some(4), Some(1)]);
    assert!(written.is_some());
    assert_eq!(read(&drafted.join("ordy.toml")), written);
    assert_eq!(read(&linked.join("shared.toml")), Some(String::new()));
    assert_eq!(read(&ignored.join("ordy.toml")), None);
}
