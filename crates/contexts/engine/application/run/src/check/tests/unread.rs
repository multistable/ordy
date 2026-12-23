// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change adds or changes and that the head does not read whole, which refuse a check, and those that it does not touch, which refuse nothing; and a file of a member of an acyclic rule of units, which no edge needs to go to (4.3 of `docs/spec/check.md`).

use declarations::{Entry, Value};
use ports::{MemoryProjects, MemoryRevisions, Reading, StatedRoot};

use super::declared::{asked, declaring, rule, set, text};
use super::{FOLDER, commit, engine, history, judged};
use crate::check::Unjudged;
use crate::spell::Refused;

/// Returns the text of a statement that nests past the bound, which caps the file that holds it.
fn deep() -> String {
    format!("x = {}0{}\n", "(".repeat(1_025), ")".repeat(1_025))
}

/// A file that the change adds or changes and that the head does not read whole refuses the check, each named in the order of the paths; one that the change does not touch refuses nothing.
///
/// Scenario: the base holds `old.py`, which the grammar refuses, and `bad.py` and `nested.py`, plain; the head keeps `old.py` as it is, changes `bad.py` into one that the grammar refuses and `nested.py` into one that nests past the bound, and adds one of each, `new_bad.py` and `new_nested.py`. The check is asked, and its refusal spelled; then of a head that changes nothing but a plain file.
///
/// Expected behavior:
/// - the first is refused as an unread change of the folder, naming `bad.py`, `nested.py`, `new_bad.py` and `new_nested.py`, and not `old.py`; spelled, its files are joined by `, ` and counted, and `truncated` is `false`;
/// - the second runs, and its profile counts `old.py` as not admitted.
#[test]
fn a_file_that_the_change_touches_and_that_is_not_read_whole_refuses_the_check() {
    let deep = deep();
    let base = [
        ("shop/__init__.py", ""),
        ("shop/old.py", "def (\n"),
        ("shop/bad.py", "x = 1\n"),
        ("shop/nested.py", "y = 1\n"),
    ];
    let head = [
        ("shop/__init__.py", ""),
        ("shop/old.py", "def (\n"),
        ("shop/bad.py", "def (\n"),
        ("shop/nested.py", deep.as_str()),
        ("shop/new_bad.py", "def (\n"),
        ("shop/new_nested.py", deep.as_str()),
    ];
    let mut quiet = base.to_vec();
    quiet[2] = ("shop/bad.py", "x = 2\n");
    let touched = engine(&head, history(&base, &head), MemoryProjects::new());
    let untouched = engine(&quiet, history(&base, &quiet), MemoryProjects::new());

    let refused = judged(&touched).unwrap_err();
    let profile = judged(&untouched).unwrap().profile;

    let files = ["bad", "nested", "new_bad", "new_nested"].map(|name| format!("shop/{name}.py"));
    assert_eq!(
        refused,
        Unjudged::UnreadChange {
            folder: FOLDER.to_owned(),
            files: files.to_vec(),
        }
    );
    let spelled = Refused::unjudged(FOLDER, refused).refusal;
    assert_eq!(spelled.details()["files"], files.join(", "));
    assert_eq!(spelled.details()["count"], "4");
    assert_eq!(spelled.details()["truncated"], false);
    assert_eq!(profile.unread().not_admitted(), ["shop/old.py"]);
}

/// A file whose bytes differ from the base's only by line ends, each CRLF of one side an LF of the other, is no change, since Python reads its statements alike; an edit beside such a conversion, and a lone CR, are changes.
///
/// Scenario: the base holds `crlf.py`, which the grammar refuses, with CRLF line ends, and `lf.py`, which it refuses too, with LF ones. One head turns the ends of each into the other's; one turns `lf.py`'s ends into CRLF and adds a line; one ends `lf.py`'s line with a lone CR. The check is asked of each.
///
/// Expected behavior:
/// - the first runs, and its profile counts both files as not admitted;
/// - the second is refused as an unread change naming `lf.py`;
/// - the third is refused the same way.
#[test]
fn a_file_whose_only_edit_is_its_line_ends_is_no_change_and_any_other_edit_is_one() {
    let base = [
        ("shop/__init__.py", ""),
        ("shop/crlf.py", "def (\r\n"),
        ("shop/lf.py", "def (\n"),
    ];
    let turned = [
        ("shop/__init__.py", ""),
        ("shop/crlf.py", "def (\n"),
        ("shop/lf.py", "def (\r\n"),
    ];
    let edited = [
        ("shop/__init__.py", ""),
        ("shop/crlf.py", "def (\r\n"),
        ("shop/lf.py", "def (\r\ny = 2\r\n"),
    ];
    let lone = [
        ("shop/__init__.py", ""),
        ("shop/crlf.py", "def (\r\n"),
        ("shop/lf.py", "def (\r"),
    ];
    let asked =
        |head: &[(&str, &str)]| judged(&engine(head, history(&base, head), MemoryProjects::new()));

    let turned = asked(&turned).unwrap().profile;
    let edited = asked(&edited).unwrap_err();
    let lone = asked(&lone).unwrap_err();

    assert_eq!(
        turned.unread().not_admitted(),
        ["shop/crlf.py", "shop/lf.py"]
    );
    let refused = Unjudged::UnreadChange {
        folder: FOLDER.to_owned(),
        files: vec!["shop/lf.py".to_owned()],
    };
    assert_eq!(edited, refused);
    assert_eq!(lone, refused);
}

/// A file that git holds as binary is compared by its bytes, since git never writes its line ends anew on its own.
///
/// Scenario: the base holds `zero.py`, which the grammar refuses, with a zero byte and an LF, and the head holds it with a CRLF in its place. The check is asked.
///
/// Expected behavior:
/// - it is refused as an unread change naming `zero.py`.
#[test]
fn a_binary_file_whose_line_ends_alone_differ_is_a_change() {
    let base = [("shop/__init__.py", ""), ("shop/zero.py", "\0def (\n")];
    let head = [("shop/__init__.py", ""), ("shop/zero.py", "\0def (\r\n")];

    let refused = judged(&engine(&head, history(&base, &head), MemoryProjects::new())).unwrap_err();

    let unread = Unjudged::UnreadChange {
        folder: FOLDER.to_owned(),
        files: vec!["shop/zero.py".to_owned()],
    };
    assert_eq!(refused, unread);
}

/// A file that git holds as binary on one side alone, whose first zero byte the line ends move past the first 8,000 bytes on the other, is compared by its bytes, whichever side it is on.
///
/// Scenario: `zero.py`, which the grammar refuses, is 1,200 lines and then a zero byte: with LF ends that byte is the 7,201st, and git holds the file as binary; with CRLF ones it is the 8,401st, and git holds it as text. One change writes the LF ends as CRLF, the other the CRLF ones as LF. The check is asked of each.
///
/// Expected behavior:
/// - each is refused as an unread change naming `zero.py`.
#[test]
fn a_file_that_is_binary_on_one_side_alone_is_compared_by_its_bytes() {
    let ended = |end: &str| format!("{}\0{end}", format!("a = 1{end}").repeat(1_200));
    let (lf, crlf) = (ended("\n"), ended("\r\n"));
    let files = |text| [("shop/__init__.py", ""), ("shop/zero.py", text)];

    let refused = [(&lf, &crlf), (&crlf, &lf)].map(|(base, head)| {
        let (base, head) = (files(base), files(head));
        judged(&engine(&head, history(&base, &head), MemoryProjects::new())).unwrap_err()
    });

    assert_eq!(
        [&lf, &crlf].map(|text| text.find('\0')),
        [Some(7_200), Some(8_400)]
    );
    let unread = Unjudged::UnreadChange {
        folder: FOLDER.to_owned(),
        files: vec!["shop/zero.py".to_owned()],
    };
    assert_eq!(refused, [unread.clone(), unread]);
}

/// The refusal names the first ten files, each cut as a caller's text is, counts them all, and says that it names fewer than there are.
///
/// Scenario: the head adds twelve files that the grammar refuses, each at a path of 150 characters, past the 128 that a caller's text is cut to. The check is asked, and its refusal spelled.
///
/// Expected behavior:
/// - it is refused naming all twelve, in the order of the paths;
/// - spelled, its files are the first ten, each its first 128 characters and `…`, joined by `, `; its count is `12`, and `truncated` is `true`.
#[test]
fn the_refusal_names_the_first_ten_files_each_cut_and_counts_them_all() {
    let paths: Vec<String> = (0..12)
        .map(|place| format!("shop/{}_{place:02}.py", "m".repeat(139)))
        .collect();
    let mut head = vec![("shop/__init__.py", "")];
    head.extend(paths.iter().map(|path| (path.as_str(), "def (\n")));
    let base = [("shop/__init__.py", "")];
    let engine = engine(&head, history(&base, &head), MemoryProjects::new());

    let refused = judged(&engine).unwrap_err();

    assert!(paths.iter().all(|path| path.len() == 150));
    assert_eq!(
        refused,
        Unjudged::UnreadChange {
            folder: FOLDER.to_owned(),
            files: paths.clone(),
        }
    );
    let spelled = Refused::unjudged(FOLDER, refused).refusal;
    let cut: Vec<String> = paths[..10]
        .iter()
        .map(|path| format!("{}…", path.chars().take(128).collect::<String>()))
        .collect();
    assert_eq!(spelled.details()["files"], cut.join(", "));
    assert_eq!(spelled.details()["count"], "12");
    assert_eq!(spelled.details()["truncated"], true);
}

/// A file that the change touches and that is not read whole refuses the check only where a held rule could judge it: a file with a module name, for the two default rules. One with no module name, such as a template whose folder's name holds braces, can be in no cycle and writes no missing name, so it refuses nothing, and the profile counts it as not admitted.
///
/// Scenario: the base holds a package `shop` and a template `templates/{{ name }}/conf.py`, plain; the head changes the template into one that the grammar refuses, as a template's own syntax is. Then a head that changes `shop/conf.py` the same way beside it. The check is asked of each.
///
/// Expected behavior:
/// - the first runs, and its profile counts the template as not admitted;
/// - the second is refused as an unread change naming `shop/conf.py` alone.
#[test]
fn a_touched_file_with_no_module_name_refuses_nothing_and_is_counted() {
    let template = "templates/{{ name }}/conf.py";
    let base = [
        ("shop/__init__.py", ""),
        ("shop/conf.py", "x = 1\n"),
        (template, "x = 1\n"),
    ];
    let head = [
        ("shop/__init__.py", ""),
        ("shop/conf.py", "x = 1\n"),
        (template, "from {{ name }} import x\n"),
    ];
    let both = [
        ("shop/__init__.py", ""),
        ("shop/conf.py", "from {{ name }} import x\n"),
        (template, "from {{ name }} import x\n"),
    ];
    let asked =
        |head: &[(&str, &str)]| judged(&engine(head, history(&base, head), MemoryProjects::new()));

    let profile = asked(&head).unwrap().profile;
    let refused = asked(&both).unwrap_err();

    assert_eq!(profile.unread().not_admitted(), [template]);
    assert_eq!(
        refused,
        Unjudged::UnreadChange {
            folder: FOLDER.to_owned(),
            files: vec!["shop/conf.py".to_owned()],
        }
    );
}

/// A file not read whole that a change gives a module name, where its base gives it none or another, counts as touched though its bytes stay as they were: a rule could judge it now, so its edges may decide a breach. A base that gives it the same name leaves it untouched.
///
/// Scenario: a change adds `my-scripts/job.py`, which the grammar refuses, beside a package `shop`; with the top's inferred root its folder's name is no identifier, so it has no module name. The next change adds a `pyproject.toml` that states the root `my-scripts`, and touches nothing of the file. A third changes `shop/a.py` alone. The check is asked of each against its parent.
///
/// Expected behavior:
/// - the first runs, and its profile counts `my-scripts/job.py` as not admitted;
/// - the second is refused as an unread change naming `my-scripts/job.py`;
/// - the third runs.
#[test]
fn an_unread_file_that_the_change_gives_a_module_name_counts_as_touched() {
    let job = "my-scripts/job.py";
    let project = "[project]\n";
    let first = [("shop/__init__.py", ""), ("shop/a.py", "x = 1\n")];
    let added = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "x = 1\n"),
        (job, "def (\n"),
    ];
    let rooted = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "x = 1\n"),
        (job, "def (\n"),
        ("pyproject.toml", project),
    ];
    let edited = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "x = 2\n"),
        (job, "def (\n"),
        ("pyproject.toml", project),
    ];
    let projects = MemoryProjects::new().with(
        project.as_bytes(),
        Reading::Roots(vec![StatedRoot::itself("my-scripts")]),
    );
    let asked = |base: &[(&str, &str)], head: &[(&str, &str)]| {
        judged(&engine(head, history(base, head), projects.clone()))
    };

    let profile = asked(&first, &added).unwrap().profile;
    let refused = asked(&added, &rooted).unwrap_err();
    let untouched = asked(&rooted, &edited);

    assert_eq!(profile.unread().not_admitted(), [job]);
    assert_eq!(
        refused,
        Unjudged::UnreadChange {
            folder: FOLDER.to_owned(),
            files: vec![job.to_owned()],
        }
    );
    assert!(untouched.is_ok(), "{untouched:?}");
}

/// Over several merge bases, a file not read whole counts as touched where any base gives it another module name, each base read by its own graph.
///
/// Scenario: a criss-cross: `c2` and `c3`, children of `c1`, each merged into the other, as `HEAD`'s `c4` and the default branch's `c5`, so that both are merge bases. Both hold `my-scripts/job.py`, which the grammar refuses, with the same bytes; one adds a `pyproject.toml` that states the root `my-scripts`, giving the file a module name, and the other does not, so it gives it none. The head holds the stated root and changes `shop/a.py` alone. The check is asked with the base that states the root first, `c2`, and again with it second, `c3`.
///
/// Expected behavior:
/// - each is refused as an unread change naming `my-scripts/job.py`: the base that states no root gives the file no module name, though the first base gives it the head's.
#[test]
fn over_several_bases_an_unread_file_counts_as_touched_where_any_base_names_it_otherwise() {
    let job = "my-scripts/job.py";
    let project = "[project]\n";
    let plain = [("shop/__init__.py", ""), ("shop/a.py", "x = 1\n")];
    let unrooted = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "x = 1\n"),
        (job, "def (\n"),
    ];
    let rooted = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "x = 1\n"),
        (job, "def (\n"),
        ("pyproject.toml", project),
    ];
    let head = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "x = 2\n"),
        (job, "def (\n"),
        ("pyproject.toml", project),
    ];
    let projects = MemoryProjects::new().with(
        project.as_bytes(),
        Reading::Roots(vec![StatedRoot::itself("my-scripts")]),
    );
    let asked = |first: &[(&str, &str)], second: &[(&str, &str)]| {
        let history = MemoryRevisions::new()
            .with("c1", commit("c1", &plain))
            .with_parents("c2", commit("c2", first), &["c1"])
            .with_parents("c3", commit("c3", second), &["c1"])
            .with_parents("c4", commit("c4", &head), &["c2", "c3"])
            .with_parents("c5", commit("c5", &head), &["c3", "c2"])
            .named("HEAD", "c4")
            .named("origin/main", "c5")
            .with_default("origin/main");
        judged(&engine(&head, history, projects.clone()))
    };

    let stated_first = asked(&rooted, &unrooted);
    let stated_second = asked(&unrooted, &rooted);

    let refused = Unjudged::UnreadChange {
        folder: FOLDER.to_owned(),
        files: vec![job.to_owned()],
    };
    assert_eq!(stated_first, Err(refused.clone()));
    assert_eq!(stated_second, Err(refused));
}

/// A file that the change touches and that is not read whole refuses the check where it is a file of a member of a held acyclic rule of units, though no edge goes to it, since a route that comes to the member may go on from it; of an acyclic rule of files, such a file refuses nothing.
///
/// Scenario: the units of `shop/*`, open, and the default rules declined; `shop/b/f.py` imports `shop/a/g.py`, on the base and the head; the head adds `shop/a/new.py`, which the grammar refuses after `import shop.b.f`, so that the graph lacks the import by which `a` and `b` reach each other. `ordy.toml` declares an acyclic rule of `unit:a union unit:b`; then one of their three files.
///
/// Expected behavior:
/// - the first is refused as an unread change of `shop/a/new.py`;
/// - the second runs, since nothing imports the file.
#[test]
fn a_file_of_a_member_of_an_acyclic_rule_of_units_refuses_the_check_though_nothing_imports_it() {
    let base = [
        ("shop/__init__.py", ""),
        ("shop/a/__init__.py", ""),
        ("shop/a/g.py", "x = 1\n"),
        ("shop/b/__init__.py", ""),
        ("shop/b/f.py", "import shop.a.g\n"),
    ];
    let head = [
        base.as_slice(),
        &[("shop/a/new.py", "import shop.b.f\ndef (\n")],
    ]
    .concat();
    let refusing = |members| {
        let units = rule("units", 1, vec![text("match", 2, "shop/*"), set("open", 3)]);
        let acyclic = vec![text("id", 5, "apart"), text("members", 6, members)];
        let mut document = declaring(vec![units, rule("acyclic", 4, acyclic)]);
        let declined = ["ordy/no-cycle-at-import", "ordy/no-missing-import"];
        let declined = declined.map(|id| (1, Value::Text(id.to_owned())));
        document.entries.push(Entry {
            key: "decline".to_owned(),
            line: 1,
            value: Value::List(declined.to_vec()),
        });
        match judged(&asked((&base, &head), document)) {
            Err(Unjudged::UnreadChange { files, .. }) => files,
            Err(other) => vec![format!("{other:?}")],
            Ok(_) => Vec::new(),
        }
    };

    let units = refusing("unit:a union unit:b");
    let files = refusing("shop/a/g.py union shop/a/new.py union shop/b/f.py");

    assert_eq!(units, ["shop/a/new.py"]);
    assert_eq!(files, Vec::<String>::new());
}
