// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a forbid's set or a rule's universe leaves out, `<set> except <part>`: nothing where import-linter reads nothing there, and else what the contract judges all the same, which is listed (7.2 and 7.3 of `docs/spec/migrate.md`).

use declarations::Value;
use graph::{Graph, Head};

use super::declared::{document, forbid_of, listed, tree};
use super::judged::{alone, frozen, read_from_the_top};
use super::whole::held_in;

/// A part that a set leaves out, and that names nothing that import-linter reads, is nothing: the rule is written as it is without that part, also where its glob holds a name that import-linter takes under no wildcard.
///
/// Scenario: on `app`, whose `a/k` imports `b`, and whose `a/my-old` and `old`, two folders that import-linter does not read, each hold `x`: the forbids to `//app/b`, reaching and direct, from `//app/a` less `//app/**/my-old`, less `//app/**/run-it.py`, which names nothing, and less that folder, by the glob and by its path, without `//app/b`; from `//app/a` less `//app/a/my-old`, joined with such a glob; and from `//app` less `//app/b` and each of `//app/**/my-old`, `//app/old` and `//app/*/x.py`; each with the import and without it.
///
/// Expected behavior:
/// - each is written as one contract, broken with the import and kept without it;
/// - nothing is listed but of the one whose first set holds `//app/old`: narrowed.
#[test]
fn a_part_left_out_that_names_nothing_that_import_linter_reads_is_nothing() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/a/__init__.py", "app.a"),
        ("app/a/k.py", "app.a.k"),
        ("app/a/my-old/x.py", ""),
        ("app/b/__init__.py", "app.b"),
        ("app/old/x.py", "app.old.x"),
    ];
    let joined = [("app/a/k.py", "app/b/__init__.py")];
    let sets = [
        "//app/a except //app/**/my-old",
        "//app/a except //app/**/run-it.py",
        "//app/a except (//app/**/my-old except //app/b)",
        "//app/a except (//app/a/my-old except //app/b)",
        "(//app/a except //app/a/my-old) union //app/**/run-it.py",
        "//app except (//app/b union //app/**/my-old)",
        "//app except (//app/b union //app/old)",
        "//app except (//app/b union //app/*/x.py)",
    ];
    for (imports, verdict) in [(&joined[..], "broken"), (&[][..], "kept")] {
        let snapshot = tree(&files, imports);
        let graph = Graph::<Head>::of(&snapshot);
        for (from, direct) in sets.iter().flat_map(|from| [(from, false), (from, true)]) {
            let mut settings = held_in("//app");
            settings.push(("direct", Value::Boolean(direct)));
            let forbid = forbid_of("it", 1, (from, "//app/b"), &settings);

            let frozen = frozen(&graph, &document(&[forbid], &[]));

            let unread = *from == "//app except (//app/b union //app/**/my-old)";
            let wanted = unread.then(|| ("it".to_owned(), "narrowed"));
            assert!(
                listed(&frozen).into_iter().eq(wanted),
                "{from}: {:?}",
                frozen.listed
            );
            let judged = read_from_the_top(&graph, &frozen.text);
            assert_eq!(alone(&judged), [verdict], "{from}: {}", frozen.text);
        }
    }
}

/// A rule whose universe leaves out a glob, or a path that import-linter reads, is listed widened, since the file names the root packages whole; and one that leaves out a path at which it reads nothing is not.
///
/// Scenario: on `app`, of the packages `a` and `b`, each of which holds `z`, and of `old`, a folder with no `__init__.py`: the forbid from `//app/a` to `//app/b`, of the universe `//app` less `//app/*/z.py`, less `//app/b/z.py`, and less `//app/old`.
///
/// Expected behavior:
/// - the first two are listed widened, each with the module or the expression that its universe leaves out, and the third is not listed.
#[test]
fn a_universe_that_leaves_out_what_import_linter_reads_is_listed_widened() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/a/__init__.py", "app.a"),
        ("app/a/z.py", "app.a.z"),
        ("app/b/__init__.py", "app.b"),
        ("app/b/z.py", "app.b.z"),
        ("app/old/x.py", "app.old.x"),
    ];
    let snapshot = tree(&files, &[]);
    let graph = Graph::<Head>::of(&snapshot);
    for (out, named) in [
        ("//app/*/z.py", Some("`app.*.z`")),
        ("//app/b/z.py", Some("`app.b.z`")),
        ("//app/old", None),
    ] {
        let settings = held_in(&format!("//app except {out}"));
        let forbid = forbid_of("it", 1, ("//app/a", "//app/b"), &settings);

        let frozen = frozen(&graph, &document(&[forbid], &[]));

        let widened = named.map(|_| ("it".to_owned(), "widened"));
        assert_eq!(listed(&frozen), Vec::from_iter(widened), "{out}");
        let whys = frozen.listed.iter();
        assert!(
            whys.zip(named).all(|(one, named)| one.why.contains(named)),
            "{out}: {:?}",
            frozen.listed
        );
    }
}
