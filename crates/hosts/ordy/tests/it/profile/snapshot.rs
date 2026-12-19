// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph that `ordy profile --snapshot` writes: the one that the profile counts, opened again by the reader that a run gives, and never written over a file that stands.

use run::Opened;

use super::{SHOP, fresh, profiled, ran};

/// The program writes the graph that it profiles to the file that `--snapshot` names, answers the profile that it answers without it, and writes over no file.
///
/// Scenario: in a folder of its own, `git init` makes a repository that holds the shop's seven files. The program is asked `profile` of it, then `profile --snapshot` with a file in the home, then the same again.
///
/// Expected behavior:
/// - the first two runs exit `0`, and their profiles are the same;
/// - the file opens again as a graph whose files are the shop's six files of Python, in the order of their paths;
/// - the third run is refused `output_exists`, and the file holds what the second run wrote.
#[test]
fn the_program_writes_the_graph_it_profiles_and_writes_over_no_file() {
    let (shop, home) = fresh("profile-snapshot").unwrap();
    for (path, text) in SHOP {
        let file = shop.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let user = [("HOME", home.as_path())];
    let made = ran("git", &["init", "--quiet"], &shop, &user).unwrap();
    assert!(made.status.success());
    let program = env!("CARGO_BIN_EXE_ordy");
    let graph = home.join("graph");
    let asked = ["profile", "--snapshot", graph.to_str().unwrap()];

    let plain = ran(program, &["profile"], &shop, &user).unwrap();
    let written = ran(program, &asked, &shop, &user).unwrap();
    let bytes = std::fs::read(&graph).unwrap();
    let again = ran(program, &asked, &shop, &user).unwrap();

    assert_eq!(
        (plain.status.code(), written.status.code()),
        (Some(0), Some(0))
    );
    assert_eq!(profiled(&written), profiled(&plain));
    let opened = Opened::read(bytes.clone()).unwrap();
    assert_eq!(
        opened.files(),
        [
            "app.py",
            "billing/__init__.py",
            "billing/invoice.py",
            "billing/ledger.py",
            "broken.py",
            "tests/test_app.py",
        ]
    );
    let line = String::from_utf8_lossy(&again.stdout);
    assert!(line.contains(r#""reason":"output_exists""#), "{line}");
    assert_eq!(std::fs::read(&graph).unwrap(), bytes);
}
