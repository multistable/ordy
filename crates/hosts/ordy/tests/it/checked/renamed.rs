// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder that `git mv` renames, with files that the change edits and that git still pairs by their likeness, under a declared forbid that names the folder where it moved (7.1, 7.11 and 7.12 of `docs/spec/rules.md`).

use super::{asked, committed, fresh, git, placed, recorded};

/// Lines that make a module long enough for an edit of one line to leave it more than half alike, as git measures it.
const BODY: &str = "def one():\n    return 1\n\n\ndef two():\n    return 2\n\n\ndef three():\n    return 3\n\n\ndef four():\n    return 4\n";

/// Returns, of the record that `printed` carries, the rule `drawn`'s certain breaches new, owed and paid, and the fingerprints of its new findings; or what it printed, where it carries no record or the record no counts of `drawn`.
fn drawn(printed: &std::process::Output) -> Result<([u64; 3], Vec<Vec<String>>), String> {
    let record = recorded(printed)?;
    let counts = record
        .rules
        .items()
        .iter()
        .find(|rule| rule.id == "drawn")
        .and_then(|rule| rule.counts.as_ref())
        .map(|counts| [counts.new.certain, counts.owed.certain, counts.paid.certain])
        .ok_or_else(|| String::from_utf8_lossy(&printed.stdout).into_owned())?;
    let new = record
        .findings
        .items()
        .iter()
        .filter(|found| found.code == "drawn")
        .map(|found| found.fingerprint.clone())
        .collect();
    Ok((counts, new))
}

/// A package renamed with `git mv` keeps its debt owed under a rule that follows it, and an import that the change adds to one of its moved files is new.
///
/// Scenario: the package `pkg` holds `checkers/one.py`, which imports `pkg.helpers.tools`, `checkers/two.py`, which imports nothing, and `helpers/tools.py`, each package's `__init__.py` holding a line; the forbid `drawn` keeps `//pkg/checkers` from loading `//pkg/helpers`. The change renames `pkg` to `kit` with `git mv`, `one.py` imports `kit.helpers.tools`, `two.py` comes to import it too, and the forbid names `//kit/checkers` and `//kit/helpers`.
///
/// Expected behavior:
/// - `one.py`'s two breaches, of `tools.py` and of its package's `__init__.py`, are owed;
/// - `two.py`'s two are new, and the check exits `4`.
#[test]
fn a_package_renamed_keeps_its_debt_and_an_import_added_to_a_moved_file_is_new() {
    let (folder, home) = fresh("renamed-package").unwrap();
    let rule = |from: &str, to: &str| {
        format!("[[forbid]]\nid = \"drawn\"\nfrom = \"//{from}\"\nto = \"//{to}\"\n")
    };
    let base = rule("pkg/checkers", "pkg/helpers");
    let one = format!("from pkg.helpers import tools\n\n\n{BODY}");
    let base_files = [
        ("ordy.toml", base.as_str()),
        ("pkg/__init__.py", "\"\"\"The package.\"\"\"\n"),
        ("pkg/checkers/__init__.py", "\"\"\"The checkers.\"\"\"\n"),
        ("pkg/checkers/one.py", one.as_str()),
        ("pkg/checkers/two.py", BODY),
        ("pkg/helpers/__init__.py", "\"\"\"The helpers.\"\"\"\n"),
        ("pkg/helpers/tools.py", "x = 1\n"),
    ];
    assert!(committed(&folder, &home, &base_files).unwrap());
    assert!(git(&folder, &home, &["mv", "pkg", "kit"]).unwrap());
    placed(&folder, "ordy.toml", &rule("kit/checkers", "kit/helpers")).unwrap();
    placed(
        &folder,
        "kit/checkers/one.py",
        &format!("from kit.helpers import tools\n\n\n{BODY}"),
    )
    .unwrap();
    placed(
        &folder,
        "kit/checkers/two.py",
        &format!("from kit.helpers import tools\n\n\n{BODY}"),
    )
    .unwrap();

    let printed = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();

    let (counts, new) = drawn(&printed).unwrap();
    assert_eq!(counts, [2, 2, 0]);
    assert_eq!(
        new,
        [
            ["kit/checkers/two.py", "kit/helpers/__init__.py"]
                .map(str::to_owned)
                .to_vec(),
            ["kit/checkers/two.py", "kit/helpers/tools.py"]
                .map(str::to_owned)
                .to_vec(),
        ]
    );
    assert_eq!(printed.status.code(), Some(4));
}

/// A file that a rename carries and the change edits, still paired by its likeness, pays the breaches that its edit takes away.
///
/// Scenario: `p/a.py` imports `db.api` above a body of several functions; the forbid `drawn` keeps `//p` from loading `//db`. The change renames `p` to `q` with `git mv`, `q/a.py` drops its import and keeps its body, and the forbid names `//q`.
///
/// Expected behavior:
/// - `drawn` has no breach new or owed, and two paid: `a.py`'s of `db/api.py` and of `db/__init__.py`;
/// - the check exits `0`.
#[test]
fn a_moved_file_that_drops_its_import_pays_its_breaches() {
    let (folder, home) = fresh("renamed-paid").unwrap();
    let rule =
        |from: &str| format!("[[forbid]]\nid = \"drawn\"\nfrom = \"//{from}\"\nto = \"//db\"\n");
    let base = rule("p");
    let a = format!("import db.api\n\n\n{BODY}");
    let base_files = [
        ("ordy.toml", base.as_str()),
        ("db/__init__.py", "\"\"\"The store.\"\"\"\n"),
        ("db/api.py", "x = 1\n"),
        ("p/__init__.py", "\"\"\"The package.\"\"\"\n"),
        ("p/a.py", a.as_str()),
    ];
    assert!(committed(&folder, &home, &base_files).unwrap());
    assert!(git(&folder, &home, &["mv", "p", "q"]).unwrap());
    placed(&folder, "ordy.toml", &rule("q")).unwrap();
    placed(&folder, "q/a.py", BODY).unwrap();

    let printed = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();

    let (counts, new) = drawn(&printed).unwrap();
    assert_eq!(counts, [0, 0, 2]);
    assert_eq!(new, Vec::<Vec<String>>::new());
    assert_eq!(printed.status.code(), Some(0));
}

/// An exception of a rule that follows a renamed folder masks on the base what 16.2 pairs with what it masks on the head, and no more: an import of the base that the change drops is no import that the head masks, so its breach is paid.
///
/// Scenario: `p/a.py` imports `db.api` and `db.other` above a body of several functions; the forbid `drawn` keeps `//p` from loading `//db`. The change renames `p` to `q` with `git mv`, `q/a.py` drops its import of `db.other`, the forbid names `//q`, and an exception of `drawn` lets `//q` import `//db`.
///
/// Expected behavior:
/// - `drawn` is kept, and the base's breach of `db/other.py` is paid, the one breach paid;
/// - the check exits `0`.
#[test]
fn an_exception_of_a_rule_that_follows_a_rename_masks_on_the_base_only_what_it_pairs() {
    let (folder, home) = fresh("renamed-exception").unwrap();
    let rule =
        |from: &str| format!("[[forbid]]\nid = \"drawn\"\nfrom = \"//{from}\"\nto = \"//db\"\n");
    let excepted = format!(
        "{}\n[[exceptions]]\nrule = \"drawn\"\nfrom = \"//q\"\nto = \"//db\"\nwhy = \"The package may import the store.\"\n",
        rule("q")
    );
    let base = rule("p");
    let a = format!("import db.api\nimport db.other\n\n\n{BODY}");
    let base_files = [
        ("ordy.toml", base.as_str()),
        ("db/__init__.py", "\"\"\"The store.\"\"\"\n"),
        ("db/api.py", "x = 1\n"),
        ("db/other.py", "y = 2\n"),
        ("p/__init__.py", "\"\"\"The package.\"\"\"\n"),
        ("p/a.py", a.as_str()),
    ];
    assert!(committed(&folder, &home, &base_files).unwrap());
    assert!(git(&folder, &home, &["mv", "p", "q"]).unwrap());
    placed(&folder, "ordy.toml", &excepted).unwrap();
    placed(&folder, "q/a.py", &format!("import db.api\n\n\n{BODY}")).unwrap();

    let printed = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();

    let record = recorded(&printed).unwrap();
    let paid: Vec<Vec<String>> = record
        .paid
        .as_ref()
        .map_or(&[][..], |paid| paid.items())
        .iter()
        .filter(|paid| paid.code == "drawn")
        .map(|paid| paid.fingerprint.clone())
        .collect();
    assert_eq!(drawn(&printed).unwrap().0, [0, 0, 1]);
    assert_eq!(
        paid,
        [["p/a.py", "db/other.py"].map(str::to_owned).to_vec()]
    );
    assert_eq!(printed.status.code(), Some(0));
}

/// A file that git moves to a folder's `__init__.py` is paired by that move alone, and not with the base's `__init__.py` that the change deletes: the breaches of the new `__init__.py` stay new.
///
/// Scenario: `p/__init__.py` imports `db.api`, and `p/core.py`, a body of several functions, and `p/a.py` import nothing; the forbid `drawn` keeps `//p` from loading `//db`. The change renames `p` to `q` with `git mv`, moves `q/core.py` over the importing `q/__init__.py` with `git mv -f`, puts an import of `db.api` above its body, and the forbid names `//q`.
///
/// Expected behavior:
/// - `drawn` has the two breaches of `q/__init__.py`, of `db/api.py` and `db/__init__.py`, new, none owed or paid, and the check exits `4`.
#[test]
fn a_file_moved_to_an_init_leaves_the_new_init_s_breaches_new() {
    let (folder, home) = fresh("renamed-init").unwrap();
    let rule =
        |from: &str| format!("[[forbid]]\nid = \"drawn\"\nfrom = \"//{from}\"\nto = \"//db\"\n");
    let base = rule("p");
    let base_files = [
        ("ordy.toml", base.as_str()),
        ("db/__init__.py", "\"\"\"The store.\"\"\"\n"),
        ("db/api.py", "x = 1\n"),
        ("p/__init__.py", "import db.api\n"),
        ("p/core.py", BODY),
        ("p/a.py", "a = 1\n"),
    ];
    assert!(committed(&folder, &home, &base_files).unwrap());
    assert!(git(&folder, &home, &["mv", "p", "q"]).unwrap());
    assert!(git(&folder, &home, &["mv", "-f", "q/core.py", "q/__init__.py"]).unwrap());
    placed(&folder, "ordy.toml", &rule("q")).unwrap();
    placed(
        &folder,
        "q/__init__.py",
        &format!("import db.api\n\n\n{BODY}"),
    )
    .unwrap();

    let printed = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();

    assert_eq!(drawn(&printed).unwrap().0, [2, 0, 0]);
    assert_eq!(printed.status.code(), Some(4));
}
