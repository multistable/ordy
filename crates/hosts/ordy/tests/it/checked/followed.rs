// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration at the top that `ordy init` and `ordy rules migrate` follow, over repositories that `git` made: one whose policy a check refuses is refused alike, and one that git ignores, but not one that it tracks.

use std::path::Path;

use super::asked;
use crate::lines::{committed, git};
use crate::profile::{fresh, placed};

/// A package of two modules, one of which a contract keeps from the other, and a test that loads both.
const SHOP: [(&str, &str); 5] = [
    (
        ".importlinter",
        "[importlinter]\nroot_package = shop\n\n[importlinter:contract:apart]\nname = Apart\ntype = forbidden\nsource_modules =\n    shop.a\nforbidden_modules =\n    shop.b\n",
    ),
    ("shop/__init__.py", ""),
    ("shop/a.py", ""),
    ("shop/b.py", ""),
    ("tests/test_shop.py", "import shop.a\nimport shop.b\n"),
];

/// The lines of the two leaves that write after a configuration.
const LEAVES: [&[&str]; 2] = [&["init"], &["rules", "migrate"]];

/// Returns the exit of `line` in `folder`, and whether its answer holds `with`.
///
/// # Errors
///
/// Where the program does not start.
fn told(
    folder: &Path,
    home: &Path,
    line: &[&str],
    with: &str,
) -> std::io::Result<(Option<i32>, bool)> {
    let printed = asked(folder, home, line)?;
    let holds = String::from_utf8_lossy(&printed.stdout).contains(with);
    Ok((printed.status.code(), holds))
}

/// A configuration whose policy a check refuses is followed by neither leaf, since a check right after would refuse it still; and one whose policy it takes is followed by both.
///
/// Scenario: a repository of [`SHOP`], whose tests lie outside the package that its contract names, holds an `ordy.toml` of `[impact]` whose `suite` names nothing; then one whose entry of `owes` names no test; and then one whose `suite` is `tests`. A check, `init` and `rules migrate` are asked of the first two, and of the third the two leaves, each by a user of whom no graph is kept.
///
/// Expected behavior:
/// - of the first two, the check and both leaves exit `6`, each naming the key that names no test, and `ordy.toml` holds what it held;
/// - of the third both leaves exit `0`, and the file opens with what it held.
#[test]
fn a_configuration_whose_policy_a_check_refuses_is_not_followed() {
    let (folder, home) = fresh("policed").unwrap();
    let made = committed(&folder, &home, &SHOP).unwrap();
    let nothing = "[impact]\nsuite = \"//nothing\"\n";
    let owes = "[[impact.owes]]\nchange = \"shop\"\ntests = \"//shop/a.py\"\nwhy = \"None.\"\n";
    let tests = "[impact]\nsuite = \"tests\"\n";
    let own = folder.join("ordy.toml");
    let mut answers = Vec::new();

    for (policy, key) in [
        (nothing, "`impact.suite`"),
        (owes, "`impact.owes[1].tests`"),
    ] {
        let check: &[&str] = &["check", "--base", "HEAD"];
        for line in [check, LEAVES[0], LEAVES[1]] {
            placed(&folder, "ordy.toml", policy).unwrap();
            let told = told(&folder, &home, line, key).unwrap();
            let kept = std::fs::read_to_string(&own).unwrap() == policy;
            answers.push((told, kept));
        }
    }
    for line in LEAVES {
        let cold = home.join(line.join("-"));
        std::fs::create_dir_all(&cold).unwrap();
        placed(&folder, "ordy.toml", tests).unwrap();
        let told = told(&folder, &cold, line, "\"ok\":true").unwrap();
        let held = std::fs::read_to_string(&own).unwrap();
        answers.push((told, held.starts_with(tests) && held != tests));
    }

    assert!(made);
    assert_eq!(answers.get(..6), Some(&[((Some(6), true), true); 6][..]));
    assert_eq!(answers.get(6..), Some(&[((Some(0), true), true); 2][..]));
}

/// A configuration at the top that git ignores is refused though it stands, since no commit would carry its rules, and one that git tracks is followed, whatever its rules of ignoring name.
///
/// Scenario: a repository of [`SHOP`] whose `.gitignore` names `ordy.toml`, where an `ordy.toml` of `[impact]` stands that no commit holds; and the same once a commit holds it.
///
/// Expected behavior:
/// - untracked, both leaves exit `1`, refused `unwritable_output`, say that no commit carries the rules, and leave the file as it was;
/// - tracked, both exit `0`, and the file opens with what it held.
#[test]
fn a_configuration_that_git_ignores_is_not_followed_though_it_stands() {
    let (folder, home) = fresh("ignored").unwrap();
    let ignoring = [&SHOP[..], &[(".gitignore", "/ordy.toml\n")]].concat();
    let made = committed(&folder, &home, &ignoring).unwrap();
    let own = folder.join("ordy.toml");
    let held = "[impact]\n";
    let asked = |with: &str| {
        LEAVES.map(|line| {
            placed(&folder, "ordy.toml", held).unwrap();
            let told = told(&folder, &home, line, with).unwrap();
            (told, std::fs::read_to_string(&own).unwrap() == held)
        })
    };

    let untracked = asked("by line 1 of `.gitignore`, so that no commit carries the rules");
    placed(&folder, "ordy.toml", held).unwrap();
    let added = git(&folder, &home, &["add", "--force", "ordy.toml"]).unwrap();
    let tracked = asked("\"ok\":true");

    assert!(made && added);
    assert_eq!(untracked, [((Some(1), true), true); 2]);
    assert_eq!(tracked, [((Some(0), true), false); 2]);
}
