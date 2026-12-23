// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule that keeps a library out of some folders, asked of a change that loads the library by its name in a call, over a repository that `git` made.

use formats::Verdict;

use super::{asked, recorded};
use crate::lines::committed;
use crate::profile::{fresh, placed};

/// The files of the change, each with its text: one that loads the library by a call, on line 3, and one that writes its name in a text and asks whether it is installed.
const CHANGE: [(&str, &str); 3] = [
    ("src/shop/__init__.py", ""),
    (
        "src/shop/client.py",
        "import importlib\n\nhttpx = importlib.import_module(\"httpx\")\n",
    ),
    (
        "src/shop/asks.py",
        "from importlib.util import find_spec\n\nNAME = \"httpx\"\nINSTALLED = find_spec(\"httpx\")\n",
    ),
];

/// The rule: no file of the shop loads `httpx`.
const RULE: &str = "[[forbid]]\nid = \"no-client\"\nfrom = \"//src/shop\"\nto = \"ext:httpx\"\n";

/// A library that a call loads by its name is told of as possibly broken, and refused only where the rule holds its possible breaches; a text of the name, and a call that asks whether the library is installed, break nothing; and a declaration beside the call is as sure as an import.
///
/// Scenario: a repository of three empty files under `src/shop` gains, in its working tree, the texts of `CHANGE`, checked under `RULE`, as it is and with `possible = "hold"`; then with `client.py` empty again; and then with `client.py` calling `import_module` of a name that it does not work out, beside `# ordy: loads(httpx)` on line 3.
///
/// Expected behavior:
/// - under the rule as it is the check exits `0`, and its one finding is `no-client`, possibly broken, by one hop from `src/shop/client.py` line 3 into `ext:httpx`, possible, at import, by `string`;
/// - under `possible = "hold"` it exits `4`, with the same finding;
/// - with `client.py` empty, neither finds anything, and each exits `0`;
/// - with the declaration it exits `4`, and the finding is broken, by one hop from line 3, certain, by `declared`.
#[test]
fn a_library_that_a_call_loads_by_its_name_is_possibly_broken_and_a_declared_one_broken() {
    let (folder, home) = fresh("called-library").unwrap();
    let empty = CHANGE.map(|(path, _)| (path, ""));
    let made = committed(&folder, &home, &empty).unwrap();
    let held = format!("{RULE}possible = \"hold\"\n");
    let declared =
        "import importlib\n\nhttpx = importlib.import_module(NAME)  # ordy: loads(httpx)\n";
    let under = |configuration: &str, client: &str| {
        for (path, text) in CHANGE {
            placed(&folder, path, text).unwrap();
        }
        placed(&folder, "src/shop/client.py", client).unwrap();
        placed(&folder, "ordy.toml", configuration).unwrap();
        let printed = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();
        let record = recorded(&printed).unwrap();
        let findings = record.findings.items().iter().map(|finding| {
            let hops = finding.chain.iter().map(|hop| {
                let line = hop.line.unwrap_or_default();
                format!(
                    "{}:{line} {}, {:?} {:?} by {}",
                    hop.file, hop.imports, hop.edge, hop.when, hop.mechanism
                )
            });
            (finding.code.clone(), finding.verdict, hops.collect())
        });
        let findings: Vec<(String, Verdict, Vec<String>)> = findings.collect();
        (printed.status.code(), findings)
    };
    let [_, (_, client), _] = CHANGE;

    let by_a_call = [under(RULE, client), under(&held, client)];
    let by_none = [under(RULE, ""), under(&held, "")];
    let by_a_declaration = under(RULE, declared);

    assert!(made);
    let found = |verdict, hop: &str| vec![("no-client".to_owned(), verdict, vec![hop.to_owned()])];
    let called = found(
        Verdict::PossiblyBroken,
        "src/shop/client.py:3 ext:httpx, Possible AtImport by string",
    );
    let sure = found(
        Verdict::Broken,
        "src/shop/client.py:3 ext:httpx, Certain AtImport by declared",
    );
    assert_eq!(by_a_call, [(Some(0), called.clone()), (Some(4), called)]);
    assert_eq!(by_none, [(Some(0), Vec::new()), (Some(0), Vec::new())]);
    assert_eq!(by_a_declaration, (Some(4), sure));
}
