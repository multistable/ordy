// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `check`: the native reading by default, `--base` and `--at` reaching the engine whole, and a check against a branch offered only where the line names neither a folder nor `--at`; the compatible reading that `--compat` chooses, the file that `--config` names reaching the engine whole; each reading's own options; and each reading's exits, with `--exit-zero`.

use std::sync::Arc;

use ::run::compat::{Checked as Contract, Report, Unseen, Verdict};
use ::run::judged::{
    BaseAsked, Judged, Judgement, Mode, RuleChanges, Split, Totals, Unjudged, Unresolved,
    Verdict as Judging,
};
use ::run::{Checked, Files, InMemory, Profile, Unchecked, Unread, UnresolvedCalls};
use formats::Outcome;
use serde_json::json;

use crate::check::command;
use crate::check::run::{failing, refusing};
use crate::{Tree, answer};

/// Returns a check of `file` whose one contract has the verdict `verdict`.
fn contracted(file: &str, verdict: Verdict) -> Checked {
    let contract = Contract {
        id: "alone".to_owned(),
        name: "Alone".to_owned(),
        kind: "independence".to_owned(),
        verdict,
        pairs: Vec::new(),
        cycles: Vec::new(),
        undeclared: Vec::new(),
        ignored: 0,
        warnings: Vec::new(),
    };
    Checked {
        file: file.to_owned(),
        report: Report {
            files: 1,
            dependencies: 0,
            contracts: vec![contract],
            twice: Vec::new(),
            unseen: Unseen::default(),
        },
    }
}

/// Returns a check of `file` whose one contract is kept.
fn kept(file: &str) -> Checked {
    contracted(file, Verdict::Kept)
}

/// Returns the judgement of the cycle rule with `verdict`, and `new` and `owed`, each certain and possible.
fn rule(verdict: Option<Judging>, new: (usize, usize), owed: (usize, usize)) -> Judgement {
    let split = |(certain, possible)| Split { certain, possible };
    Judgement {
        id: "ordy/no-cycle-at-import".to_owned(),
        mode: Mode::Hold,
        place: None,
        verdict,
        new: split(new),
        owed: split(owed),
        paid: Split::default(),
        undecided: None,
        refused: verdict.is_none().then(|| "It cannot be judged.".to_owned()),
        accepted: None,
        masked: None,
    }
}

/// Returns the check of the change at the commit `commit`, against `main`'s merge base `c1`, whose one rule is judged as `judgement` says.
fn judged(commit: &str, judgement: Judgement) -> Judged {
    Judged {
        commit: commit.to_owned(),
        working: true,
        base: BaseAsked {
            asked: "main".to_owned(),
            default: false,
            commits: vec!["c1".to_owned()],
            shallow: false,
        },
        configuration: None,
        local_files: Vec::new(),
        refuses: judgement.refused.is_some() || judgement.new.certain > 0,
        totals: Totals {
            rules: 1,
            new: judgement.new.certain + judgement.new.possible,
            owed: judgement.owed.certain + judgement.owed.possible,
            unaccepted: judgement.owed,
            paid: 0,
        },
        declarations: Vec::new(),
        rule_changes: RuleChanges::Listed(Vec::new()),
        rules: vec![judgement],
        new: Vec::new(),
        owed: Vec::new(),
        paid: Vec::new(),
        unresolved: UnresolvedCalls::default(),
        profile: Profile::working([0; 32], Files::default(), Vec::new(), Unread::default()),
        contracts: false,
    }
}

/// Returns the tree of the leaf `check` over a stand-in that answers, in the compatible reading, the current folder with `lint/contracts.ini` named, `pkg` with `setup.cfg` named, `broken`, whose one contract is broken, and refuses `odd.cfg`, named, as a file that does not read; and in the native reading, the current folder's change against `main`, as it stands, at `c2`, or at `v2`, and `pkg`'s, at `p1`, each kept, and `new`, `possible`, `owed` and `unjudged`, whose cycle rule has a new certain breach, a new possible one, an owed one, and was not judged.
fn planted() -> Tree {
    let unread = Unchecked::Unread {
        file: "odd.cfg".to_owned(),
        why: "File contains no section headers.".to_owned(),
        cure: None,
    };
    let kept_rule = || rule(Some(Judging::Kept), (0, 0), (0, 0));
    let broken = |new, owed| Ok(judged("c2", rule(Some(Judging::Broken), new, owed)));
    let engine = InMemory::new()
        .with_check(
            ".",
            Some("lint/contracts.ini"),
            Ok(kept("lint/contracts.ini")),
        )
        .with_check("pkg", Some("setup.cfg"), Ok(kept("setup.cfg")))
        .with_check(
            "broken",
            None,
            Ok(contracted(".importlinter", Verdict::Broken)),
        )
        .with_check(".", Some("odd.cfg"), Err(unread))
        .with_judged(".", (None, Some("main")), Ok(judged("c2", kept_rule())))
        .with_judged(
            ".",
            (Some("v2"), Some("main")),
            Ok(judged("v2", kept_rule())),
        )
        .with_judged("pkg", (None, None), Ok(judged("p1", kept_rule())))
        .with_judged("new", (None, None), broken((1, 0), (0, 0)))
        .with_judged(
            "possible",
            (None, None),
            Ok(judged(
                "c2",
                rule(Some(Judging::PossiblyBroken), (0, 1), (0, 0)),
            )),
        )
        .with_judged("owed", (None, None), broken((0, 0), (1, 0)))
        .with_judged(
            "unjudged",
            (None, None),
            Ok(judged("c2", rule(None, (0, 0), (0, 0)))),
        );
    Tree::new(vec![command(Arc::new(engine))])
}

/// Returns what `tree` tells of `line`: the file that a compatible result read, or the commit that a native one judged, or the reason of a refusal with its details; and the exit.
fn told(tree: &Tree, line: &[&str]) -> (serde_json::Value, u8) {
    let words: Vec<String> = line.iter().map(|word| (*word).to_owned()).collect();
    let answered = answer(tree, &words, None, "1.2.3");
    let told = match answered.output().outcome() {
        Outcome::Result { result, .. } => result
            .get("file")
            .or_else(|| result.get("commit"))
            .cloned()
            .unwrap_or_default(),
        Outcome::Refusal { refusal, .. } => json!([refusal.reason(), refusal.details()]),
    };
    (told, answered.exit())
}

/// The file that `--config` names reaches the engine whole, in either spelling, and the folder with it, where `--compat` chooses the reading.
///
/// Scenario: on [`planted`], the leaf is asked `check --compat --config lint/contracts.ini`, `check pkg --config=setup.cfg --compat` and `check --compat --config odd.cfg`.
///
/// Expected behavior:
/// - the first two are results, which name `lint/contracts.ini` and `setup.cfg` as the file read, and exit `0`;
/// - the third is refused `invalid_contract_file`, and exits `6`.
#[test]
fn the_file_that_config_names_reaches_the_engine_whole() {
    let tree = planted();

    let told = [
        told(
            &tree,
            &["check", "--compat", "--config", "lint/contracts.ini"],
        ),
        told(&tree, &["check", "pkg", "--config=setup.cfg", "--compat"]),
        told(&tree, &["check", "--compat", "--config", "odd.cfg"]),
    ];

    assert_eq!(
        told,
        [
            (json!("lint/contracts.ini"), 0),
            (json!("setup.cfg"), 0),
            (
                json!(["invalid_contract_file", {"file": "odd.cfg", "why": "File contains no section headers."}]),
                6
            ),
        ]
    );
}

/// Without `--compat` the check is of the change, in the native reading: `--base` and `--at` reach the engine whole, and an option that the reading chosen does not take is refused; each of the leaf's options is given once, with its value.
///
/// Scenario: on [`planted`], whose stand-in judges the current folder's change against `main`, at `v2` against `main`, and with no base, and `pkg`'s with no base, the leaf is asked `check --base main`, `check --at v2 --base=main`, `check pkg`, `check --config lint/contracts.ini`, `check --compat --base main`, `check --at v2 --compat`, `check --base main --base main`, `check --base`, `check --compat --compat` and `check --compat=yes`.
///
/// Expected behavior:
/// - the first three are records of the commit that each judged, and exit `0`;
/// - `--config` without `--compat`, and `--base` or `--at` with it, are refused `invalid_option_use`, the why `reading`, naming the first such option, and exit `2`;
/// - `--base` twice and with no value, and `--compat` twice, are refused `invalid_option_use`, `twice` or `no_value`, and exit `2`;
/// - `--compat=yes` is refused `unknown_option`, and exits `2`.
#[test]
fn without_compat_the_check_is_of_the_change_and_each_reading_takes_its_own_options() {
    let tree = planted();

    let told = [
        "check --base main",
        "check --at v2 --base=main",
        "check pkg",
        "check --config lint/contracts.ini",
        "check --compat --base main",
        "check --at v2 --compat",
        "check --base main --base main",
        "check --base",
        "check --compat --compat",
        "check --compat=yes",
    ]
    .map(|line| told(&tree, &line.split(' ').collect::<Vec<_>>()));

    let misused = |option: &str, why: &str| {
        (
            json!(["invalid_option_use", {"option": option, "why": why}]),
            2,
        )
    };
    assert_eq!(
        told,
        [
            (json!("c2"), 0),
            (json!("v2"), 0),
            (json!("p1"), 0),
            misused("--config", "reading"),
            misused("--base", "reading"),
            misused("--at", "reading"),
            misused("--base", "twice"),
            misused("--base", "no_value"),
            misused("--compat", "twice"),
            (json!(["unknown_option", {"option": "--compat=yes"}]), 2),
        ]
    );
}

/// A native result exits `4` where a held rule has a new certain breach, or was not judged, and `0` otherwise, a new possible breach among them; a compatible one exits `1` where a contract is not kept; `--exit-zero` turns either to `0`, and a refusal keeps its class.
///
/// Scenario: on [`planted`], the leaf is asked `check new`, whose cycle rule has a new certain breach, `check possible`, a new possible one, `check owed`, an owed one alone, and `check unjudged`, a rule not judged; then `check new --exit-zero`, `check --compat broken`, `check --compat broken --exit-zero`, and `check nope --exit-zero`, refused.
///
/// Expected behavior:
/// - `new` and `unjudged` exit `4`, and `possible` and `owed` `0`;
/// - with `--exit-zero`, `new` exits `0`, and the line carries `exit_zero`;
/// - the broken contracts exit `1`, and `0` with `--exit-zero`;
/// - the refusal exits `3`, the class of `unknown_folder`, with `--exit-zero` too.
#[test]
fn a_result_exits_as_its_reading_says_and_exit_zero_turns_it_to_zero() {
    let tree = planted();
    let exit = |line: &str| {
        let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
        let answered = answer(&tree, &words, None, "1.2.3");
        let zero = match answered.output().outcome() {
            Outcome::Result { args, .. } => args.get("exit_zero").cloned(),
            Outcome::Refusal { args, .. } => args
                .as_ref()
                .and_then(|args| args.get("exit_zero").cloned()),
        };
        (answered.exit(), zero)
    };

    let exits = [
        "check new",
        "check possible",
        "check owed",
        "check unjudged",
        "check new --exit-zero",
        "check --compat broken",
        "check --compat broken --exit-zero",
        "check nope --exit-zero",
    ]
    .map(exit);

    let zero = Some(json!(true));
    assert_eq!(
        exits,
        [
            (4, None),
            (0, None),
            (0, None),
            (4, None),
            (0, zero.clone()),
            (1, None),
            (0, zero.clone()),
            (3, zero),
        ]
    );
}

/// A result fails, as import-linter exits 1, only where a contract is broken or not judged, or an id is given twice.
///
/// Scenario: five results: all kept; one broken; one not judged; all kept with one id given twice; and one that holds no count, as no check writes.
///
/// Expected behavior:
/// - the first and the last do not fail;
/// - the other three do.
#[test]
fn a_result_fails_only_where_a_contract_is_not_kept_or_an_id_is_given_twice() {
    let results = [
        json!({ "kept": 2, "broken": 0, "not_judged": 0, "twice": [] }),
        json!({ "kept": 1, "broken": 1, "not_judged": 0, "twice": [] }),
        json!({ "kept": 1, "broken": 0, "not_judged": 1, "twice": [] }),
        json!({ "kept": 2, "broken": 0, "not_judged": 0, "twice": ["one"] }),
        json!({}),
    ];

    let failed = results.map(|result| failing(&result));

    assert_eq!(failed, [false, true, true, true, false]);
}

/// A check refuses the change exactly where its record says so, whatever its rules' modes and counts say, which a later version may weigh otherwise (3.1 of `docs/spec/record.md`, 5.1 of `docs/spec/check.md`).
///
/// Scenario: three results: one whose `refuses` is `true`, its one rule held and kept; one whose `refuses` is `false`, its one rule held and broken by a new certain breach; and one that holds no `refuses`.
///
/// Expected behavior:
/// - the first refuses, and neither of the others does.
#[test]
fn a_check_refuses_the_change_exactly_where_its_record_says_so() {
    let rule = |verdict: &str, certain: u64| {
        let new = json!({ "certain": certain, "possible": 0 });
        let rule = json!({ "mode": "hold", "verdict": verdict, "new": new });
        json!({ "count": 1, "total": 1, "truncated": false, "rules": [rule] })
    };
    let records = [
        json!({ "refuses": true, "rules": rule("kept", 0) }),
        json!({ "refuses": false, "rules": rule("broken", 1) }),
        json!({ "rules": rule("broken", 1) }),
    ];

    let refused = records.map(|record| refusing(&record));

    assert_eq!(refused, [true, false, false]);
}

/// After `no_default_base`, a check against each branch is offered only where the line names no folder and no `--at`, since an action that left either out would check another change.
///
/// Scenario: a stand-in refuses the current folder's change for no default branch, with `origin/main` held, as it stands, at `HEAD`, and of `pkg`; the leaf is asked `check`, `check --at HEAD` and `check pkg`.
///
/// Expected behavior:
/// - the first offers `ordy check --base origin/main`, then describes the leaf and lists the tree;
/// - the other two offer only the description of the leaf and the list of the tree.
#[test]
fn a_check_against_a_branch_is_offered_only_where_the_line_names_no_folder_and_no_at() {
    let no_base = || {
        Err(Unjudged::Unresolved(Unresolved::NoDefaultBase {
            folder: ".".to_owned(),
            remote: "origin".to_owned(),
            branches: vec!["origin/main".to_owned()],
        }))
    };
    let engine = InMemory::new()
        .with_judged(".", (None, None), no_base())
        .with_judged(".", (Some("HEAD"), None), no_base())
        .with_judged("pkg", (None, None), no_base());
    let tree = Tree::new(vec![command(Arc::new(engine))]);
    let offered = |line: &[&str]| -> Vec<String> {
        let words: Vec<String> = line.iter().map(|word| (*word).to_owned()).collect();
        let answered = answer(&tree, &words, None, "1.2.3");
        let next = answered.output().next_actions();
        next.iter().map(|next| next.command.clone()).collect()
    };

    let described = ["ordy describe check", "ordy describe"];
    assert_eq!(
        offered(&["check"]),
        ["ordy check --base origin/main", described[0], described[1]]
    );
    assert_eq!(offered(&["check", "--at", "HEAD"]), described);
    assert_eq!(offered(&["check", "pkg"]), described);
}

/// Each next action that runs `check` again keeps `--exit-zero` where the line gives it, since without it the check would exit otherwise.
///
/// Scenario: a stand-in judges the current folder's change against `main`, kept, at a top that holds import-linter's contracts, and refuses it with no base for no default branch, with `origin/main` held; the leaf is asked `check --base main --exit-zero`, `check --exit-zero` and `check --base main`.
///
/// Expected behavior:
/// - the first offers `ordy check --compat --exit-zero`, and the second `ordy check --base origin/main --exit-zero`, each then describing the leaf and listing the tree;
/// - the third offers `ordy check --compat`.
#[test]
fn each_next_action_that_runs_check_again_keeps_exit_zero() {
    let no_base = Unjudged::Unresolved(Unresolved::NoDefaultBase {
        folder: ".".to_owned(),
        remote: "origin".to_owned(),
        branches: vec!["origin/main".to_owned()],
    });
    let contracted = Judged {
        contracts: true,
        ..judged("c2", rule(Some(Judging::Kept), (0, 0), (0, 0)))
    };
    let engine = InMemory::new()
        .with_judged(".", (None, Some("main")), Ok(contracted))
        .with_judged(".", (None, None), Err(no_base));
    let tree = Tree::new(vec![command(Arc::new(engine))]);
    let offered = |line: &[&str]| -> Vec<String> {
        let words: Vec<String> = line.iter().map(|word| (*word).to_owned()).collect();
        let answered = answer(&tree, &words, None, "1.2.3");
        let next = answered.output().next_actions();
        next.iter().map(|next| next.command.clone()).collect()
    };

    let (leaf, listed) = ("ordy describe check", "ordy describe");
    assert_eq!(
        offered(&["check", "--base", "main", "--exit-zero"]),
        ["ordy check --compat --exit-zero", leaf, listed]
    );
    assert_eq!(
        offered(&["check", "--exit-zero"]),
        ["ordy check --base origin/main --exit-zero", leaf, listed]
    );
    assert_eq!(
        offered(&["check", "--base", "main"]),
        ["ordy check --compat", leaf, listed]
    );
}
