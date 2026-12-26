// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of the question `profile`: the published profile, the bound of each list, and the refusal; `projects.rs`, the list by project and the two totals of the standard library; `questions.rs`, the questions `why`, `reach` and `dependents`; `checks.rs`, a check in its native reading; `init.rs`, a draft and its refusals; `migrate.rs`, a migration and its refusals; `freeze.rs`, a freezing and its refusals; `rule_file.rs`, the schemas of the two rule files; `elsewhere.rs`, the folder of a refusal, never the engine's; `typical.rs`, what a profile says of a typical change.

use formats::{Code, Reason};

use super::profile;
use crate::engine::{Asked, InMemory, Unanswered};
use crate::profile::{
    Cycle, Dropped, Files, Imports, LeftOut, NotThrough, Passed, Profile, Root, Roots, Source,
    Unread, Why,
};

mod checks;
mod compatible;
mod elsewhere;
mod freeze;
mod init;
mod links;
mod migrate;
mod opened;
mod projects;
mod questions;
mod rule_file;
mod typical;

/// The version of the program in these tests: a stand-in, since the host gives the real one.
pub(super) const AT: &str = "1.2.3";

/// Returns the paths `<stem>000.py` to the one numbered `count` less one, in order.
fn numbered(stem: &str, count: usize) -> Vec<String> {
    (0..count)
        .map(|number| format!("{stem}{number:03}.py"))
        .collect()
}

/// Returns the cycle of `files`, which a test gives two or more of.
fn cycle(files: Vec<String>) -> Cycle {
    Cycle::of(files).unwrap()
}

/// A profile is spelled with what wrote it, the revision that it read, its counts, its roots and the projects passed over, what its statements name outside it, how many cycles it holds with the files of the largest, the same of those that only possible edges close, what was not read whole and what was left out.
///
/// Scenario: an engine in memory holds, for the current folder, a profile of the files as they stand, of 6 source files and 1 test file; the roots `src`, stated by `pyproject.toml`, and `tools`, inferred, with `tools/pyproject.toml` passed over for its invalid file, `no TOML`, and `lib/pyproject.toml` for a form not read, and `lib/gone`, stated by `pyproject.toml`, dropped, and `lib`, stated by it too and judged by `lib/pkg`, dropped; 5 statements into `os` by 2 and `requests` by 3, 2 of them naming a package of the standard library, and one statement missing 2 names; a cycle of two files and a cycle of three, and one cycle of three that only possible edges close; one file that is not admitted; and left out the link `venv`, the nested tree `vendor/lib` and the file whose path is no text written `odd\xff.py`. The profile of the current folder is asked for a program at `1.2.3`.
///
/// Expected behavior:
/// - the published profile is exactly the value below: version `1`, the producer `ordy 1.2.3`, the revision `working`, the counts of the files, the two roots in their order, the two roots dropped, each with its file and the second with the path judged for it, the two projects passed over in the order of their files' paths, each with why and its words, an empty list by project, the 5 statements and the two packages, `requests` first, which is not of the standard library, and then `os`, which is, one package of the standard library named by 2 statements, the missing imports by statement and by name, the point `at-import`, 2 cycles, the largest holding 3 files, all three named in the order of their paths, one cycle that only possible edges close, of 3 files, the file not admitted, no file at a cap, and the three lists of what was left out, each of one path, written as given.
#[test]
fn a_profile_is_spelled_with_its_counts_its_cycles_the_largest_and_what_was_not_read() {
    let cycles = vec![
        cycle(vec!["x.py".to_owned(), "w.py".to_owned()]),
        cycle(vec![
            "billing/totals.py".to_owned(),
            "billing/invoice.py".to_owned(),
            "billing/ledger.py".to_owned(),
        ]),
    ];
    let left_out = LeftOut::new(
        vec![("venv".to_owned(), NotThrough::Outside)],
        vec!["vendor/lib".to_owned()],
        vec!["odd\\xff.py".to_owned()],
    );
    let unread = Unread::new(vec!["legacy/old.py".to_owned()], Vec::new()).with_left_out(left_out);
    let roots = Roots::new(
        vec![
            Root {
                folder: "src".to_owned(),
                source: Source::Stated("pyproject.toml".to_owned()),
            },
            Root {
                folder: "tools".to_owned(),
                source: Source::Inferred,
            },
        ],
        [
            Passed {
                file: "tools/pyproject.toml".to_owned(),
                why: Why::Invalid("no TOML".to_owned()),
            },
            Passed {
                file: "lib/pyproject.toml".to_owned(),
                why: Why::Form("the build backend `mesonpy` is not read".to_owned()),
            },
        ],
    )
    .with_dropped([
        Dropped {
            folder: "lib/gone".to_owned(),
            file: "pyproject.toml".to_owned(),
            judged: None,
        },
        Dropped {
            folder: "lib".to_owned(),
            file: "pyproject.toml".to_owned(),
            judged: Some("lib/pkg".to_owned()),
        },
    ]);
    let imports = Imports::new(5, [("os".to_owned(), 2), ("requests".to_owned(), 3)], 1, 2)
        .with_standard_library(2);
    let possible = vec![cycle(vec![
        "y.py".to_owned(),
        "w.py".to_owned(),
        "z.py".to_owned(),
    ])];
    let held = Profile::working(
        [0; 32],
        Files {
            source: 6,
            test: 1,
            through_links: 0,
        },
        cycles,
        unread,
    )
    .with_roots(roots)
    .with_imports(imports)
    .with_possible(possible);
    let engine = InMemory::new().with_profile(".", held);

    let spelled = profile(&engine, &Asked::here(), AT).unwrap();

    assert_eq!(
        spelled.value().to_string(),
        r#"{"format_version":2,"producer":"ordy 1.2.3","revision":{"working":{}},"digest":"0000000000000000000000000000000000000000000000000000000000000000","files":{"source":6,"test":1,"through_links":0},"roots":{"used":{"count":2,"total":2,"truncated":false,"roots":[{"folder":"src","source":"stated","file":"pyproject.toml"},{"folder":"tools","source":"inferred"}]},"dropped":{"count":2,"total":2,"truncated":false,"roots":[{"folder":"lib/gone","file":"pyproject.toml"},{"folder":"lib","file":"pyproject.toml","judged":"lib/pkg"}]},"passed_over":{"count":2,"total":2,"truncated":false,"projects":[{"file":"lib/pyproject.toml","why":"form","detail":"the build backend `mesonpy` is not read"},{"file":"tools/pyproject.toml","why":"invalid","detail":"no TOML"}]},"by_project":{"count":0,"total":0,"truncated":false,"projects":[]}},"imports":{"external":{"statements":5,"packages":{"count":2,"total":2,"truncated":false,"names":[{"name":"requests","statements":3,"standard_library":false},{"name":"os","statements":2,"standard_library":true}]},"standard_library":{"packages":1,"statements":2}},"missing":{"statements":1,"names":2},"several":{"names":0}},"cycles":{"when":"at-import","count":2,"largest":{"count":3,"total":3,"truncated":false,"files":["billing/invoice.py","billing/ledger.py","billing/totals.py"]},"possible":{"count":1,"largest":{"count":3,"total":3,"truncated":false,"files":["w.py","y.py","z.py"]}}},"unread":{"not_admitted":{"count":1,"total":1,"truncated":false,"files":["legacy/old.py"]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"links":{"count":1,"total":1,"truncated":false,"links":[{"path":"venv","why":"outside"}]},"nested":{"count":1,"total":1,"truncated":false,"files":["vendor/lib"]},"environments":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":1,"total":1,"truncated":false,"files":["odd\\xff.py"]}},"cut_at_bound":false},"unresolved":{"count":0,"total":0,"truncated":false,"calls":[]}}"#
    );
}

/// A profile with no cycle is spelled with a count of 0 and no largest.
///
/// Scenario: an engine in memory holds, for `src`, a profile of 2 source files with no cycle and nothing unread; the profile of `src` is asked.
///
/// Expected behavior:
/// - the published profile is exactly the value below: no root, no project passed over and no project listed, each count of the imports present as 0, the two of the standard library among them, 0 cycles of either kind, no `largest`, each list of what was not read whole present and empty, and each list of what was left out present and empty.
#[test]
fn a_profile_with_no_cycle_is_spelled_with_a_count_of_0_and_no_largest() {
    let held = Profile::working(
        [0; 32],
        Files {
            source: 2,
            test: 0,
            through_links: 0,
        },
        Vec::new(),
        Unread::default(),
    );
    let engine = InMemory::new().with_profile("src", held);

    let spelled = profile(&engine, &Asked::at("src"), AT).unwrap();

    assert_eq!(
        spelled.value().to_string(),
        r#"{"format_version":2,"producer":"ordy 1.2.3","revision":{"working":{}},"digest":"0000000000000000000000000000000000000000000000000000000000000000","files":{"source":2,"test":0,"through_links":0},"roots":{"used":{"count":0,"total":0,"truncated":false,"roots":[]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]},"passed_over":{"count":0,"total":0,"truncated":false,"projects":[]},"by_project":{"count":0,"total":0,"truncated":false,"projects":[]}},"imports":{"external":{"statements":0,"packages":{"count":0,"total":0,"truncated":false,"names":[]},"standard_library":{"packages":0,"statements":0}},"missing":{"statements":0,"names":0},"several":{"names":0}},"cycles":{"when":"at-import","count":0,"possible":{"count":0}},"unread":{"not_admitted":{"count":0,"total":0,"truncated":false,"files":[]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"links":{"count":0,"total":0,"truncated":false,"links":[]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"environments":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}},"cut_at_bound":false},"unresolved":{"count":0,"total":0,"truncated":false,"calls":[]}}"#
    );
}

/// A list names its first 100 files and says that it is truncated only when it counts more.
///
/// Scenario: an engine in memory holds a profile of 400 source files whose one cycle has 101 files, with 100 files that the grammar does not admit and 150 files past a cap; its profile is asked.
///
/// Expected behavior:
/// - the largest cycle states the total 101, names 100 files, the first `c000.py` and the last `c099.py`, and is truncated;
/// - the files not admitted are 100 in all, all 100 are named, and the list is not truncated;
/// - the files past a cap are 150 in all, 100 are named, the last `k099.py`, and the list is truncated.
#[test]
fn a_list_names_its_first_100_files_and_is_truncated_only_when_it_counts_more() {
    let unread = Unread::new(numbered("n", 100), numbered("k", 150));
    let held = Profile::working(
        [0; 32],
        Files {
            source: 400,
            test: 0,
            through_links: 0,
        },
        vec![cycle(numbered("c", 101))],
        unread,
    );
    let engine = InMemory::new().with_profile(".", held);

    let spelled = profile(&engine, &Asked::here(), AT).unwrap();

    let largest = spelled.cycles.largest.unwrap();
    assert_eq!((largest.total(), largest.count()), (101, 100));
    assert_eq!(
        (largest.files().first(), largest.files().last()),
        (Some(&"c000.py".to_owned()), Some(&"c099.py".to_owned()))
    );
    assert!(largest.truncated());
    let not_admitted = spelled.unread.not_admitted;
    assert_eq!((not_admitted.total(), not_admitted.count()), (100, 100));
    assert!(!not_admitted.truncated());
    let capped = spelled.unread.capped;
    assert_eq!((capped.total(), capped.count()), (150, 100));
    assert_eq!(capped.files().last(), Some(&"k099.py".to_owned()));
    assert!(capped.truncated());
}

/// A folder that is not there is spelled as the refusal `unknown_folder`, with the folder as it was given.
///
/// Scenario: an engine in memory that holds no folder is asked the profile of `nope`.
///
/// Expected behavior:
/// - the refusal's reason is `unknown_folder`, and its code `not_found`;
/// - its details hold `folder` alone, with `nope`.
#[test]
fn a_folder_that_is_not_there_is_spelled_as_the_refusal_unknown_folder() {
    let refusal = profile(&InMemory::new(), &Asked::at("nope"), AT)
        .unwrap_err()
        .refusal;

    assert_eq!(refusal.known(), Some(Reason::UnknownFolder));
    assert_eq!(refusal.code(), Code::NotFound);
    let keys: Vec<&str> = refusal.details().keys().map(String::as_str).collect();
    assert_eq!(keys, ["folder"]);
    assert_eq!(refusal.details()["folder"], "nope");
}

/// The folder of a refusal is carried no longer than its first 128 characters.
///
/// Scenario: an engine in memory that holds no folder is asked the profile of a folder whose path has 128 characters, and of one whose path has 129.
///
/// Expected behavior:
/// - the refusal of the first holds the path whole;
/// - the refusal of the second holds its first 128 characters and `…`.
#[test]
fn the_folder_of_a_refusal_is_carried_no_longer_than_its_first_128_characters() {
    let folder_of = |length: usize| {
        let refusal = profile(&InMemory::new(), &Asked::at("é".repeat(length)), AT)
            .unwrap_err()
            .refusal;
        refusal.details()["folder"].as_str().map(str::to_owned)
    };

    assert_eq!(folder_of(128), Some("é".repeat(128)));
    assert_eq!(folder_of(129), Some(format!("{}…", "é".repeat(128))));
}

/// A profile of a revision that a history holds is spelled with that revision's id, and its producer is the program's name and the version that was given.
///
/// Scenario: an engine in memory holds, for the current folder, a profile of the fixed revision `3f3e5f9`; the profile of the current folder is asked for a program at `0.9.0`, and then at `1.2.3`.
///
/// Expected behavior:
/// - the revision is spelled `fixed`, with the id `3f3e5f9`, both times;
/// - the producer is `ordy 0.9.0` the first time, and `ordy 1.2.3` the second.
#[test]
fn a_profile_of_a_fixed_revision_is_spelled_with_its_id_and_the_producer_with_the_version_given() {
    let held = Profile::fixed(
        "3f3e5f9",
        [0; 32],
        Files::default(),
        Vec::new(),
        Unread::default(),
    );
    let engine = InMemory::new().with_profile(".", held);

    let earlier = profile(&engine, &Asked::here(), "0.9.0").unwrap();
    let later = profile(&engine, &Asked::here(), AT).unwrap();

    let fixed = formats::Revision::Fixed {
        id: "3f3e5f9".to_owned(),
    };
    assert_eq!((&earlier.revision, &later.revision), (&fixed, &fixed));
    assert_eq!(
        earlier.value()["revision"].to_string(),
        r#"{"fixed":{"id":"3f3e5f9"}}"#
    );
    assert_eq!(
        (earlier.producer.as_str(), later.producer.as_str()),
        ("ordy 0.9.0", "ordy 1.2.3")
    );
}

/// A refusal as a test reads it: its reason, its code, and each key of its details with its text.
type Spelled = (String, Code, Vec<(String, String)>);

/// Returns `text`, owned.
fn text(text: &str) -> String {
    text.to_owned()
}

/// Returns an engine in memory that answers `a` to `g` with no profile, each for its own reason, each folder named by the engine's own path under `/w`.
fn refusing() -> InMemory {
    let answers = [
        (
            "a",
            Unanswered::NoRepository {
                folder: text("/w/a"),
            },
        ),
        (
            "b",
            Unanswered::InsideRepository {
                folder: text("/w/top/b"),
                top: text("/w/top"),
                resolved: true,
            },
        ),
        (
            "c",
            Unanswered::BareRepository {
                folder: text("/w/c"),
            },
        ),
        (
            "d",
            Unanswered::Unreadable {
                folder: text("/w/d"),
                why: text("permission denied"),
            },
        ),
        (
            "e",
            Unanswered::Unbuilt {
                folder: text("/w/e"),
                why: text("two kinds"),
            },
        ),
    ];
    answers
        .into_iter()
        .fold(InMemory::new(), |engine, (folder, unanswered)| {
            engine.with_unanswered(folder, unanswered)
        })
}

/// Each reason that an engine gives no answer for is spelled as its refusal, the folder as it was asked and the engine's own words under keys of their own.
///
/// Scenario: an engine in memory answers five folders with no profile: `a` is in no repository; `b` lies inside the repository whose top is `/w/top`; `c` is a repository with no working tree; `d` could not be read, `permission denied`; and `e` gives no graph, `two kinds`. Each answer names its folder by the engine's own path, under `/w`. The profile of each is asked, and each refusal is read as its reason, its code and its details.
///
/// Expected behavior:
/// - `a` is refused `no_repository`, code `not_found`, with `folder` `a`;
/// - `b` is refused `inside_repository`, code `invalid_input`, with `folder` `b` and `top` `/w/top`;
/// - `c` is refused `bare_repository`, code `invalid_input`, with `folder` `c`;
/// - `d` is refused `unreadable_folder`, code `generic`, with `folder` `d` and `why` `permission denied`;
/// - `e` is refused `unbuilt_graph`, code `generic`, with `folder` `e` and `why` `two kinds`.
#[test]
fn each_reason_that_an_engine_gives_no_answer_for_is_spelled_as_its_refusal() {
    let engine = refusing();

    let refused: Vec<Spelled> = ["a", "b", "c", "d", "e"]
        .into_iter()
        .map(|folder| {
            let refusal = profile(&engine, &Asked::at(folder), AT)
                .unwrap_err()
                .refusal;
            let details = refusal
                .details()
                .iter()
                .map(|(key, value)| (key.clone(), value.as_str().unwrap_or_default().to_owned()))
                .collect();
            (refusal.reason().to_owned(), refusal.code(), details)
        })
        .collect();

    let pairs = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(key, value)| (text(key), text(value)))
            .collect()
    };
    assert_eq!(
        refused,
        [
            (
                text("no_repository"),
                Code::NotFound,
                pairs(&[("folder", "a")])
            ),
            (
                text("inside_repository"),
                Code::InvalidInput,
                pairs(&[("folder", "b"), ("top", "/w/top")])
            ),
            (
                text("bare_repository"),
                Code::InvalidInput,
                pairs(&[("folder", "c")])
            ),
            (
                text("unreadable_folder"),
                Code::Generic,
                pairs(&[("folder", "d"), ("why", "permission denied")])
            ),
            (
                text("unbuilt_graph"),
                Code::Generic,
                pairs(&[("folder", "e"), ("why", "two kinds")])
            ),
        ]
    );
}

/// What an engine says beside the folder in a refusal, and why a project's file is invalid, are carried no longer than their first 128 characters, as a caller's text is.
///
/// Scenario: an engine in memory says that `b` lies inside a repository whose top is `/` and 200 times `t`; and that `d` could not be read, its why 200 times `w`; and it holds for `p` a profile whose project `lib` is passed over for an invalid file, its why 200 times `y`. The profile of each is asked.
///
/// Expected behavior:
/// - the refusal of `b` holds `top` as its first 128 characters and `…`;
/// - the refusal of `d` holds `why` as its first 128 characters and `…`;
/// - the profile of `p` holds the project's `detail` as its first 128 characters and `…`.
#[test]
fn what_an_engine_says_beside_the_folder_is_carried_no_longer_than_128_characters() {
    let top = format!("/{}", "t".repeat(200));
    let engine = InMemory::new()
        .with_unanswered(
            "b",
            Unanswered::InsideRepository {
                folder: text("/w/b"),
                top: top.clone(),
                resolved: true,
            },
        )
        .with_unanswered(
            "d",
            Unanswered::Unreadable {
                folder: text("/w/d"),
                why: "w".repeat(200),
            },
        )
        .with_profile(
            "p",
            Profile::working([0; 32], Files::default(), Vec::new(), Unread::default()).with_roots(
                Roots::new(
                    Vec::new(),
                    [Passed {
                        file: "lib/pyproject.toml".to_owned(),
                        why: Why::Invalid("y".repeat(200)),
                    }],
                ),
            ),
        );
    let said = |folder: &str, key: &str| {
        let refusal = profile(&engine, &Asked::at(folder), AT)
            .unwrap_err()
            .refusal;
        refusal.details()[key].as_str().map(str::to_owned)
    };

    let cut = top.chars().take(128).collect::<String>();
    assert_eq!(said("b", "top"), Some(format!("{cut}…")));
    assert_eq!(said("d", "why"), Some(format!("{}…", "w".repeat(128))));
    let spelled = profile(&engine, &Asked::at("p"), AT).unwrap().value();
    assert_eq!(
        spelled["roots"]["passed_over"]["projects"][0]["detail"],
        format!("{}…", "y".repeat(128))
    );
}

/// A refusal `inside_repository` hands its top as the folder that a next action may name where the engine gave the top resolved, and no other refusal hands one.
///
/// Scenario: an engine in memory says that `b` lies inside the repository whose top is `/w/top`, which it gave resolved; that `u` lies inside the one whose top is `/w/link`, which the system could not resolve; and that `a` is in no repository. The profile of each is asked.
///
/// Expected behavior:
/// - the refusal of `b` hands `/w/top` as found;
/// - the refusal of `u` hands nothing, and is `inside_repository` all the same, with `top` `/w/link`;
/// - the refusal of `a` hands nothing.
#[test]
fn an_inside_repository_hands_its_top_as_found_only_where_the_engine_resolved_it() {
    let inside = |top: &str, resolved: bool| Unanswered::InsideRepository {
        folder: text("/w/x"),
        top: text(top),
        resolved,
    };
    let engine = InMemory::new()
        .with_unanswered("b", inside("/w/top", true))
        .with_unanswered("u", inside("/w/link", false))
        .with_unanswered(
            "a",
            Unanswered::NoRepository {
                folder: text("/w/a"),
            },
        );
    let refused = |folder: &str| *profile(&engine, &Asked::at(folder), AT).unwrap_err();

    let (b, u, a) = (refused("b"), refused("u"), refused("a"));

    assert_eq!(b.found.as_deref(), Some("/w/top"));
    assert_eq!(u.found, None);
    assert_eq!(u.refusal.known(), Some(Reason::InsideRepository));
    assert_eq!(u.refusal.details()["top"], "/w/link");
    assert_eq!(a.found, None);
}
