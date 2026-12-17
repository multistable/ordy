// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which names a tree holds, what a holder that it does not hold is found
//! as, and which guides the lint asks.

use std::collections::BTreeSet;

use super::given::{MANIFEST, holding, opening, whole};
use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::stages::guides::Scope;
use crate::stages::guides::claims::held::{Names, findings, lints, unmet};
use crate::stages::guides::roster::{Guide, Kind};
use crate::stages::guides::stub::{Stub, context};

/// A crate's file of tests, with one test and, on a line that is a comment, an older one.
const TESTS: (&str, &str) = (
    "crates/formats/src/tests.rs",
    "#[test]\nfn a_line_is_read_whole() {}\n    // fn an_older_test_of_lines() {}\n",
);

/// A file in which a macro is given the name of the test that it makes.
const MADE: (&str, &str) = (
    "tools/ordy-model/src/laws/apart.rs",
    "a_test_for_each_fault! {\n    a_reading_is_red_where_a_pair_is_swapped => SwapsMembers;\n}\n",
);

/// The heads of `found`: each finding up to the name that it gives.
fn heads(found: &[crate::finding::Finding]) -> Vec<String> {
    found
        .iter()
        .map(|finding| {
            let line = finding.to_string();
            line.split("` stands where")
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// How many times `stub` was asked to read the file at `path`.
fn asked(stub: &Stub, path: &str) -> usize {
    stub.asked
        .lock()
        .map_or(0, |asked| asked.iter().filter(|read| *read == path).count())
}

/// A context like [`context`], whose change is `paths`, each modified.
fn changing(paths: &[&str]) -> Context {
    let paths = paths.iter().map(|path| Changed {
        path: (*path).to_owned(),
        deleted: false,
    });
    Context {
        change: Change::Known {
            base: "main".to_owned(),
            from: "0123456789ab".to_owned(),
            paths: paths.collect(),
        },
        ..context()
    }
}

/// A name resolves when a line of code of a Rust or Python file outside `upstream/` holds it as a whole identifier, a lint when the workspace's table names it, and an opening when an identifier opens with it.
///
/// Scenario: a tree holds a Rust file of tests with a test and, on a line that is a comment, an older one; a file in which a macro is given a test's name; a Python test with a comment that names another; a stub; a Rust file in a folder whose name only opens like `upstream`; a test of a copy under `upstream/`; a text file that holds a function; and the root manifest. It is asked for twelve names whole and for four openings.
///
/// Expected behavior:
/// - the Rust test, the test that the macro is given, the Python test, the stub's function and the function of the folder beside `upstream/` are held, and so is the lint of the manifest;
/// - the two names that only a comment holds, the test of the copy under `upstream/` and the function of the text file are not held;
/// - a name that only opens an identifier, and one that an identifier only opens, are not held;
/// - the opening of the Rust test's name is held; an opening that no identifier has, one that an identifier holds further on, and one that the lint alone opens with are not.
#[test]
fn a_name_resolves_when_a_line_of_code_holds_it_whole_and_a_lint_when_the_table_names_it() {
    let (tree, stub) = holding(&[
        ("Cargo.toml", MANIFEST),
        TESTS,
        MADE,
        (
            "python/tests/test_version.py",
            "def test_the_version_is_stated():\n    pass\n# def test_an_older_version():\n",
        ),
        (
            "python/src/ordy/__init__.pyi",
            "def a_stub_states_it() -> None: ...\n",
        ),
        (
            "upstreams/probe.rs",
            "fn a_folder_beside_upstream_holds() {}\n",
        ),
        (
            "upstream/grimp/tests/test_a.py",
            "def test_only_a_copy_holds():\n    pass\n",
        ),
        ("docs/notes.txt", "fn a_text_file_holds() {}\n"),
    ]);
    let held = [
        "a_line_is_read_whole",
        "a_reading_is_red_where_a_pair_is_swapped",
        "test_the_version_is_stated",
        "a_stub_states_it",
        "a_folder_beside_upstream_holds",
        "unwrap_used",
    ];
    let lacking = [
        "an_older_test_of_lines",
        "test_an_older_version",
        "test_only_a_copy_holds",
        "a_text_file_holds",
        "a_line_is_read",
        "a_line_is_read_whole_and_more",
    ];
    let openings = ["a_line_is_", "a_page_is_", "line_is_", "unwrap_"];
    let mut asked: Vec<_> = held
        .iter()
        .chain(&lacking)
        .map(|name| whole(1, name))
        .collect();
    asked.extend(openings.map(|name| opening(1, name)));

    let names = Names::read(&tree, &context(), &stub, &asked.iter().collect::<Vec<_>>());

    for held in held {
        assert!(names.holds(&whole(1, held)), "{held}");
    }
    for lacking in lacking {
        assert!(!names.holds(&whole(1, lacking)), "{lacking}");
    }
    assert!(names.holds(&opening(1, "a_line_is_")));
    for lacking in ["a_page_is_", "line_is_", "unwrap_"] {
        assert!(!names.holds(&opening(1, lacking)), "{lacking}");
    }
}

/// The lints of the workspace are the keys of each table of `[workspace.lints]` in the root manifest.
///
/// Scenario: a manifest whose workspace names a lint of the compiler, and a group and a lint of Clippy; a manifest with a crate's own `[lints]` and no workspace's; a text that is no TOML; and a manifest whose `lints` is no table.
///
/// Expected behavior:
/// - the first names the three, sorted;
/// - each of the others names none.
#[test]
fn the_lints_of_the_workspace_are_the_keys_of_each_table_of_workspace_lints() {
    let named: Vec<String> = lints(MANIFEST).into_iter().collect();

    assert_eq!(named, ["missing_docs", "pedantic", "unwrap_used"]);
    assert!(
        lints("[package]\nname = \"a\"\n\n[lints.clippy]\nunwrap_used = \"deny\"\n").is_empty()
    );
    assert!(lints("[workspace").is_empty());
    assert!(lints("[workspace]\nlints = 1\n").is_empty());
}

/// A holder that the tree does not hold is a finding at its line, worded for a whole name or for an opening, with the ways to write any other holder.
///
/// Scenario: names with one identifier and one lint are asked for a test and a lint that they hold, a test that they lack at line 5, and an opening that no identifier has at line 7.
///
/// Expected behavior:
/// - the two that are held give nothing;
/// - the test that they lack is one `GUIDE-001` finding at line 5, which names it, where a name is sought and where a lint is;
/// - the opening is one at line 7, which says that no identifier opens with it;
/// - each fix says how a test, a function or a lint is named, how a key, a lint with its tool and a name that is no code are written, and what to say where nothing holds the rule.
#[test]
fn a_holder_that_the_tree_does_not_hold_is_a_finding_at_its_line() {
    let names = Names {
        whole: BTreeSet::from(["a_line_is_read_whole".to_owned()]),
        opened: BTreeSet::new(),
        lints: BTreeSet::from(["unwrap_used".to_owned()]),
    };
    let asked = [
        whole(3, "a_line_is_read_whole"),
        whole(4, "unwrap_used"),
        whole(5, "a_line_is_read_in_part"),
        opening(7, "a_page_is_"),
    ];
    let fix = " — fix: Name the test, the function or the lint as its source spells it. Write a key or a setting before `of` and its file, as a key of `pyproject.toml`; a lint that the table does not name, with its tool, as `clippy::…`; and a name that is no code, on a line of its own or with no code span. Where nothing holds the rule, say so in words.";

    let found: Vec<String> = unmet("crates/formats/AGENTS.md", &asked, &names)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            format!(
                "[GUIDE-001] crates/formats/AGENTS.md:5: `a_line_is_read_in_part` stands where the guide says what holds a rule, and nothing of that name is there: no line of code in a Rust or Python file of the repository, outside `upstream/`, holds `a_line_is_read_in_part`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint.{fix}"
            ),
            format!(
                "[GUIDE-001] crates/formats/AGENTS.md:7: `a_page_is_` stands where the guide says what holds a rule, as the opening of names, and no identifier in a line of code in a Rust or Python file of the repository, outside `upstream/`, opens with it.{fix}"
            ),
        ]
    );
}

/// The lint asks each guide for its holders, reads the tree's code once, and not at all for guides that name no holder.
///
/// Scenario: a tree holds the root manifest and a crate's file of tests; two hubs each name, after `held by`, the test of that file and a test that no file defines, a skill's reference names another that no file defines, and a skill's index says the words and names one in the description of its front matter. Then the two hubs name the same tests in rules that do not say the words, and there is no other guide.
///
/// Expected behavior:
/// - the first tree gives three findings, one for each name that no file defines, at its guide and line, the hubs before the reference, and none for the index, whose front matter is no prose;
/// - for it the file of tests was read once;
/// - the second tree gives none, and the file of tests was not read.
#[test]
fn the_lint_asks_each_guide_and_reads_the_tree_s_code_once_or_not_at_all() {
    let files = [("Cargo.toml", MANIFEST), TESTS];
    let hubs = |rule: &str| {
        let (mut tree, stub) = holding(&files);
        for folder in ["crates/formats", "tools"] {
            tree.hubs.insert(
                folder.to_owned(),
                format!("A part.\n\n## Rules\n\n- **A rule.** {rule}\n"),
            );
        }
        (tree, stub)
    };
    let reference = Guide {
        path: ".agents/skills/probe/references/a.md".to_owned(),
        kind: Kind::Reference,
        text: "# A reference\n\nHeld by `a_test_that_a_reference_names`.\n".to_owned(),
    };

    let index = Guide {
        path: ".agents/skills/probe/SKILL.md".to_owned(),
        kind: Kind::Index,
        text: "---\nname: probe\ndescription: \"Held by `a_test_that_front_matter_names`. Use when probing.\"\n---\n\n# Probe\n".to_owned(),
    };

    let (tree, stub) = hubs("Held by `a_line_is_read_whole` and `a_line_is_read_in_part`.");
    let found = findings(&tree, &Scope::All, &[reference, index], &context(), &stub);
    let (plain, unasked) = hubs("As `a_line_is_read_whole` and `a_line_is_read_in_part` show.");
    let none = findings(&plain, &Scope::All, &[], &context(), &unasked);

    assert_eq!(
        heads(&found),
        [
            "[GUIDE-001] crates/formats/AGENTS.md:5: `a_line_is_read_in_part",
            "[GUIDE-001] tools/AGENTS.md:5: `a_line_is_read_in_part",
            "[GUIDE-001] .agents/skills/probe/references/a.md:3: `a_test_that_a_reference_names",
        ]
    );
    assert_eq!(asked(&stub, TESTS.0), 1);
    assert_eq!(none, Vec::new());
    assert_eq!(asked(&unasked, TESTS.0), 0);
}

/// A change to a Rust or Python file asks every hub, and any other change the hubs in scope alone.
///
/// Scenario: the hub of `crates/formats` names after `held by` a test that no file defines, and the scope covers `tools` alone. The change is in turn a Rust file, a Python file and a stub under `tools`; then the hub of `tools` and a Rust file together; then the hub of `tools` alone, and a manifest; then the changed set is unknown.
///
/// Expected behavior:
/// - for each of the three sources, and for the hub and the Rust file changed together, the hub of `crates/formats` is one finding;
/// - for the hub of `tools`, for the manifest, and with the changed set unknown, it is none, since the scope does not cover it.
#[test]
fn a_change_to_a_rust_or_python_file_asks_every_hub_and_any_other_the_hubs_in_scope() {
    let (mut tree, stub) = holding(&[("Cargo.toml", MANIFEST), TESTS]);
    tree.hubs.insert(
        "crates/formats".to_owned(),
        "A part.\n\n## Rules\n\n- **A rule.** Held by `a_line_is_read_in_part`.\n".to_owned(),
    );
    let scope = Scope::Owners(BTreeSet::from(["tools".to_owned()]));
    let found = |context: &Context| heads(&findings(&tree, &scope, &[], context, &stub));

    let with_code: [&[&str]; 4] = [
        &["tools/probe.rs"],
        &["tools/probe.py"],
        &["tools/probe.pyi"],
        &["tools/AGENTS.md", "tools/probe.rs"],
    ];
    for paths in with_code {
        assert_eq!(
            found(&changing(paths)),
            ["[GUIDE-001] crates/formats/AGENTS.md:5: `a_line_is_read_in_part"],
            "{paths:?}"
        );
    }
    for other in ["tools/AGENTS.md", "tools/probe/Cargo.toml"] {
        assert_eq!(found(&changing(&[other])), Vec::<String>::new(), "{other}");
    }
    assert_eq!(found(&context()), Vec::<String>::new());
}

/// Five rules that are true give nothing, and six that name what no code holds are each a finding.
///
/// Scenario: a tree holds a crate's test, a file in which a macro is given the name of a test, a source whose code reads the key `format_version`, and a root manifest whose workspace names the lint `iter_over_hash_type`. Its one hub states eleven rules. Five are true: two keys joined by `and` before `of` and their file; one key before `of` and its file; the lint, and in the next sentence the key that the code reads; the test that the macro is given; and a lint with its tool. Six name what no code holds: a test after a colon, behind a lint id and a stage; a test in a later sentence of the line; a check after "the suite's"; a name directly after the words; the lint with its last two letters swapped; and the second of two names joined by `and`.
///
/// Expected behavior:
/// - the five true rules, lines 5 to 9, give no finding;
/// - each of the six others gives one, at lines 10 to 15, for the name that no code holds.
#[test]
fn five_rules_that_are_true_give_nothing_and_six_that_name_what_no_code_holds_are_found() {
    let manifest =
        "[workspace]\nmembers = []\n\n[workspace.lints.clippy]\niter_over_hash_type = \"deny\"\n";
    let record = (
        "crates/formats/src/record.rs",
        "pub struct Record {\n    pub format_version: u32,\n}\n",
    );
    let (mut tree, stub) = holding(&[("Cargo.toml", manifest), TESTS, MADE, record]);
    tree.hubs.insert(
        "crates/formats".to_owned(),
        "A part.\n\n## Rules\n\n- **Two keys.** Held by `root_package` and `containers` of `pyproject.toml`.\n- **A key.** Held by `xfail_strict` of `pyproject.toml`.\n- **A lint.** Held by `iter_over_hash_type`. The key `format_version` is read first.\n- **A macro's test.** Held by `a_reading_is_red_where_a_pair_is_swapped`.\n- **A lint with its tool.** Held by `clippy::needless_pass_by_value`.\n- **After a colon.** Held by `STRUCT-009`, in the stage `sizes`: `a_folder_of_one_entry_that_is_gone`.\n- **A later sentence.** Held by `MAP-002`. The test `a_test_that_a_later_sentence_names` proves it.\n- **The suite's.** Held by the suite's `assert_a_check_that_is_gone`.\n- **Gone.** Held by `a_name_that_no_code_holds`.\n- **Misspelt.** Held by `iter_over_hash_tyep`, which refuses a hash container iterated.\n- **Half gone.** Held by `a_line_is_read_whole` and `a_second_name_that_no_code_holds`.\n".to_owned(),
    );

    let found = findings(&tree, &Scope::All, &[], &context(), &stub);

    assert_eq!(
        heads(&found),
        [
            "[GUIDE-001] crates/formats/AGENTS.md:10: `a_folder_of_one_entry_that_is_gone",
            "[GUIDE-001] crates/formats/AGENTS.md:11: `a_test_that_a_later_sentence_names",
            "[GUIDE-001] crates/formats/AGENTS.md:12: `assert_a_check_that_is_gone",
            "[GUIDE-001] crates/formats/AGENTS.md:13: `a_name_that_no_code_holds",
            "[GUIDE-001] crates/formats/AGENTS.md:14: `iter_over_hash_tyep",
            "[GUIDE-001] crates/formats/AGENTS.md:15: `a_second_name_that_no_code_holds",
        ]
    );
}
