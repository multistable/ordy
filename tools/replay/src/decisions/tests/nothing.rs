// SPDX-License-Identifier: MIT OR Apache-2.0
//! The planted faults that compare nothing or the wrong thing: an empty side, no decision in common, a file cut or missing, a decision the oracle could not make, the sides swapped, other recordings, and a decision of a working tree; each a failed comparer, exit `2`.

use serde_json::json;

use super::given::{base, changed, compared, header, oracle, ran, records, store};

/// The line of a comparison that compares no decision.
const NOTHING: &str =
    "error: no decision of the oracle's is answered by a record, so nothing is compared.";

/// A side that holds nothing, or two sides that share no decision, compare nothing and are a failed comparer.
///
/// Scenario: the members are four runs: the oracle's file holds its first line alone, which counts no line, beside the whole store; the records' file is empty; the records hold the store with each commit spelt backwards; the records hold the store with each base and commit swapped.
///
/// Expected behavior:
/// - each prints nothing on standard output, and on standard error that no decision of the oracle's is answered by a record;
/// - each exits `2`.
#[test]
fn a_side_that_holds_nothing_or_sides_that_share_no_decision_compare_nothing() {
    let reversed: Vec<_> = store()
        .into_iter()
        .map(|mut decision| {
            let commit: String = decision["commit"].as_str().unwrap().chars().rev().collect();
            decision["commit"] = json!(commit);
            decision
        })
        .collect();
    let swapped: Vec<_> = store()
        .into_iter()
        .map(|mut decision| {
            let base = decision["base"]["commits"][0].clone();
            decision["base"]["commits"][0] = decision["commit"].clone();
            decision["commit"] = base;
            decision
        })
        .collect();
    let runs = [
        compared(&format!("{}\n", header(0)), &records(&store()), None),
        compared(&oracle(&store()), "", None),
        compared(&oracle(&store()), &records(&reversed), None),
        compared(&oracle(&store()), &records(&swapped), None),
    ];

    for (member, ran) in runs.into_iter().enumerate() {
        assert_eq!(
            (ran.out, ran.err, ran.exit),
            (Vec::new(), vec![NOTHING.to_owned()], 2),
            "member {member}"
        );
    }
}

/// A file that is missing, cut at a decision's end or in a line, or holding more lines than its first line counts, is a failed comparer, and never compared as whole.
///
/// Scenario: the members are five runs: the records' path names no file; the oracle's first line counts 4 lines and 3 follow it; the oracle's first line counts 3 lines and 4 follow it; the oracle's last line is cut to its first 30 characters; the records' last line is cut likewise.
///
/// Expected behavior:
/// - each prints nothing on standard output, and exits `2`;
/// - the missing file is named as not read, with the system's words;
/// - the oracle cut at a decision's end is refused at its first line, which counts 4 lines where 3 follow, and the oracle that holds more is refused there too, which counts 3 lines where 4 follow;
/// - each line cut in its middle is refused at its line, line 5 of the oracle's and line 4 of the records', as not JSON, the parser saying that the line ended inside a value.
#[test]
fn a_file_that_is_missing_cut_or_counted_otherwise_is_a_failed_comparer() {
    let cut = |text: &str| {
        let last = text.trim_end().rsplit('\n').next().unwrap().to_owned();
        let kept: String = last.chars().take(30).collect();
        text.trim_end().replacen(&last, &kept, 1)
    };
    let missing = ran(
        "decisions oracle.jsonl records.jsonl",
        &[("oracle.jsonl", oracle(&store()))],
    );
    let short = compared(
        &format!("{}\n{}", header(4), records(&store()[..3])),
        &records(&store()),
        None,
    );
    let long = compared(
        &format!("{}\n{}", header(3), records(&store())),
        &records(&store()),
        None,
    );
    let oracle_cut = compared(&cut(&oracle(&store())), &records(&store()), None);
    let records_cut = compared(&oracle(&store()), &cut(&records(&store())), None);

    for ran in [&missing, &short, &long, &oracle_cut, &records_cut] {
        assert_eq!((ran.out.len(), ran.exit), (0, 2), "{:?}", ran.err);
    }
    assert_eq!(
        missing.err,
        ["error: the file `records.jsonl` cannot be read: No such file or directory (os error 2)"]
    );
    assert_eq!(
        short.err,
        [
            "error: `oracle.jsonl`, line 1: The header says that 4 lines follow it, and 3 do, so the file is not whole."
        ]
    );
    assert_eq!(
        long.err,
        [
            "error: `oracle.jsonl`, line 1: The header says that 3 lines follow it, and 4 do, so the file is not whole."
        ]
    );
    assert!(
        oracle_cut.err.len() == 1
            && oracle_cut.err[0].starts_with(
                "error: `oracle.jsonl`, line 5: The line is not JSON: EOF while parsing"
            ),
        "{:?}",
        oracle_cut.err
    );
    assert!(
        records_cut.err.len() == 1
            && records_cut.err[0].starts_with(
                "error: `records.jsonl`, line 4: The line is not JSON: EOF while parsing"
            ),
        "{:?}",
        records_cut.err
    );
}

/// A decision that the oracle could not make gives no outcome, whatever the records say.
///
/// Scenario: the oracle's file counts 5 lines: the store, then a line that names the base `b5` and the commit `c5` and says in `failed` that the run stopped; the records are the store.
///
/// Expected behavior:
/// - nothing is printed on standard output;
/// - standard error says that the oracle could not make the decision of `b5 c5`, with what it said;
/// - the exit is `2`.
#[test]
fn a_decision_that_the_oracle_could_not_make_gives_no_outcome() {
    let unmade = json!({"base": base("b5"), "commit": "c5", "failed": "The run stopped."});
    let text = format!("{}\n{}{unmade}\n", header(5), records(&store()));

    let ran = compared(&text, &records(&store()), None);

    assert_eq!(ran.out, Vec::<String>::new());
    assert_eq!(
        ran.err,
        ["error: the oracle could not make the decision of b5 c5: The run stopped."]
    );
    assert_eq!(ran.exit, 2);
}

/// A line of a decision not made names its base as a decision's record does: one that names it as a text, as a decision's record of version 0 did, is refused at its line.
///
/// Scenario: the oracle's file counts 5 lines: the store, then a line of a decision not made whose `base` is the text `b5`; the records are the store.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is `2`;
/// - standard error names the oracle's line 6, and says that its `base` is not a base whose `commits` names a merge base first.
#[test]
fn a_decision_not_made_whose_base_is_a_text_is_refused_at_its_line() {
    let unmade = json!({"base": "b5", "commit": "c5", "failed": "The run stopped."});
    let text = format!("{}\n{}{unmade}\n", header(5), records(&store()));

    let ran = compared(&text, &records(&store()), None);

    let refused = "error: `oracle.jsonl`, line 6: `base` is not a base whose `commits` names a merge base first, as a decision's record holds one.";
    assert_eq!(
        (ran.out, ran.err, ran.exit),
        (Vec::new(), vec![refused.to_owned()], 2)
    );
}

/// A line of the oracle's that holds `failed` is a decision not made, even where it also holds a whole decision, and gives no outcome.
///
/// Scenario: the oracle's file is the store whose `b2 c2`, a whole decision's record, also says in `failed` that the run stopped after it wrote the decision; the records are the store, which answer `b2 c2` alike.
///
/// Expected behavior:
/// - nothing is printed on standard output;
/// - standard error says that the oracle could not make the decision of `b2 c2`, with what it said;
/// - the exit is `2`, never the `0` of a decision compared as made.
#[test]
fn a_line_that_holds_failed_beside_a_whole_decision_is_a_decision_not_made() {
    let failed = changed(1, |decision| {
        decision["failed"] = json!("The run stopped after it wrote the decision.");
    });

    let ran = compared(&oracle(&failed), &records(&store()), None);

    assert_eq!(ran.out, Vec::<String>::new());
    assert_eq!(
        ran.err,
        [
            "error: the oracle could not make the decision of b2 c2: The run stopped after it wrote the decision."
        ]
    );
    assert_eq!(ran.exit, 2);
}

/// The sides given the wrong way round are a failed comparer, and never a pass.
///
/// Scenario: `replay decisions records.jsonl oracle.jsonl`: the records are given where the oracle's file goes, and the oracle's where the records go.
///
/// Expected behavior:
/// - standard error names the records' first line as no header of the oracle's decisions;
/// - nothing is printed on standard output, and the exit is `2`.
#[test]
fn the_sides_given_the_wrong_way_round_are_a_failed_comparer() {
    let ran = ran(
        "decisions records.jsonl oracle.jsonl",
        &[
            ("oracle.jsonl", oracle(&store())),
            ("records.jsonl", records(&store())),
        ],
    );

    assert_eq!(
        ran.err,
        [
            "error: `records.jsonl`, line 1: The first line is not the header of `oracle.decisions` at version 1, so the file is not a file of an oracle's decisions that this reader reads."
        ]
    );
    assert_eq!((ran.out.len(), ran.exit), (0, 2));
}

/// Two sides given other recordings at a decision answer other questions, and give no outcome.
///
/// Scenario: the members are three runs: the records' `b2 c2` was given the recording `r2` of `c0` where the oracle's was given `r1` of `c0`; the records' `b2 c2` was given `r1` of `c9`, a recording of the same name of another run; the records' `b3 c3` was given none where the oracle's was given `r1`.
///
/// Expected behavior:
/// - each prints nothing on standard output, and exits `2`;
/// - standard error names the decision and the recording that each side was given, by its name and its commit: `r1` of `c0` and `r2` of `c0`; `r1` of `c0` and `r1` of `c9`; `r1` of `c0` and none.
#[test]
fn sides_given_other_recordings_give_no_outcome() {
    let other = changed(1, |decision| decision["recording"]["name"] = json!("r2"));
    let of_another_run = changed(1, |decision| decision["recording"]["commit"] = json!("c9"));
    let none = changed(2, |decision| {
        decision.as_object_mut().unwrap().remove("recording");
    });
    let runs = [
        (
            compared(&oracle(&store()), &records(&other), None),
            "error: b2 c2: the oracle was given the recording `r1` of `c0` and the records `r2` of `c0`, so the two sides answer other questions.",
        ),
        (
            compared(&oracle(&store()), &records(&of_another_run), None),
            "error: b2 c2: the oracle was given the recording `r1` of `c0` and the records `r1` of `c9`, so the two sides answer other questions.",
        ),
        (
            compared(&oracle(&store()), &records(&none), None),
            "error: b3 c3: the oracle was given the recording `r1` of `c0` and the records none, so the two sides answer other questions.",
        ),
    ];

    for (ran, line) in runs {
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![line.to_owned()], 2),
            "{line}"
        );
    }
}

/// A decision that a side made of the working tree over its commit is never compared as the commit's, and gives no outcome.
///
/// Scenario: the members are three runs: the records' `b2 c2` says `working`, `true`; the same with the digest of its changed `shop/a.py`; and the oracle's `b4 c4` says `working`.
///
/// Expected behavior:
/// - each prints nothing on standard output, and exits `2`;
/// - standard error names the decision, and that a decision of a working tree is never compared as a commit's.
#[test]
fn a_decision_of_a_working_tree_gives_no_outcome() {
    let working = |index: usize| changed(index, |decision| decision["working"] = json!(true));
    let digested = changed(1, |decision| {
        decision["working"] = json!(true);
        decision["digests"] = json!({ "shop/a.py": "ab".repeat(32) });
    });
    let line = |change: &str| {
        format!(
            "error: {change}: a side decided the working tree over the commit, and a decision of a working tree is never compared as a commit's."
        )
    };
    let runs = [
        (
            compared(&oracle(&store()), &records(&working(1)), None),
            line("b2 c2"),
        ),
        (
            compared(&oracle(&store()), &records(&digested), None),
            line("b2 c2"),
        ),
        (
            compared(&oracle(&working(3)), &records(&store()), None),
            line("b4 c4"),
        ),
    ];

    for (ran, line) in runs {
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![line.clone()], 2),
            "{line}"
        );
    }
}
