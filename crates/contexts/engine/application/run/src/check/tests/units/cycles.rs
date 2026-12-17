// SPDX-License-Identifier: MIT OR Apache-2.0
//! An acyclic rule of units judged by a check: a cycle that passes a unit, owed where the base holds it and new where the change closes it, its line naming the unit passed; and an exception of a rule that avoids a set, which stays set aside where the check splits the rule's view at the set (1.6, 1.32 and 16.4 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};
use rules::Split;

use super::super::declared::{declaring, rule, text};
use super::asides::{checked, exception, tables};
use crate::check::{Judged, Verdict};

/// Returns the root that declares the open units of `shop/*` and the
/// acyclic rule `apart` of `members`, avoiding `avoiding` where it gives a
/// set, up to the point `when`, with `exceptions` of it.
fn apart(members: &str, (avoiding, when): (Option<&str>, &str), exceptions: Vec<Table>) -> Table {
    let open = Entry {
        key: "open".to_owned(),
        line: 3,
        value: Value::Boolean(true),
    };
    let units = rule("units", 1, vec![text("match", 2, "shop/*"), open]);
    let mut entries = vec![text("id", 5, "apart"), text("members", 6, members)];
    entries.extend(avoiding.map(|avoiding| text("avoiding", 7, avoiding)));
    entries.push(text("when", 8, when));
    let mut root = declaring(vec![units, rule("acyclic", 4, entries)]);
    if !exceptions.is_empty() {
        root.entries.push(tables("exceptions", 10, exceptions));
    }
    root
}

/// Returns the new and the owed breaches of `apart` in `judged`, and their
/// lines.
fn of_apart(judged: &Judged) -> (Split, Split, Vec<(bool, &str)>) {
    let rule = judged.rules.iter().find(|rule| rule.id == "apart");
    let (new, owed) = rule.map_or_else(Default::default, |rule| (rule.new, rule.owed));
    let found = judged.new.iter().chain(&judged.owed);
    let lines = found
        .filter(|finding| finding.code == "apart")
        .map(|finding| (finding.new, finding.message.as_str()));
    (new, owed, lines.collect())
}

/// A cycle through three units, each entered by one file and left by another, is a breach of each pair, the route between two passing the third: owed where the base holds it, so that the check refuses nothing, and new where the change closes it; each line names the unit that its routes pass.
///
/// Scenario: the open units `a`, `b` and `c` of `shop/*`, each of `enter.py` and `leave.py`; `a/leave.py` imports `shop.b.enter`, `b/leave.py` `shop.c.enter` and `c/leave.py` `shop.a.enter`, so that no file reaches back the file that it leaves from; an acyclic rule `apart` of the three units. The base holds the three imports, then only the first two; the head holds all three.
///
/// Expected behavior:
/// - where the base holds them, three breaches are owed and none new, each named, and the check refuses nothing;
/// - where the change closes the cycle, the three are new, the check names the one of `a` and `c`, which the import that it adds joins (4.6 of `docs/spec/check.md`), and it refuses.
#[test]
fn a_cycle_through_three_units_is_owed_where_the_base_holds_it_and_new_where_the_change_closes_it()
{
    let files = |last: &'static str| {
        vec![
            ("shop/__init__.py", ""),
            ("shop/a/__init__.py", ""),
            ("shop/a/enter.py", "x = 1\n"),
            ("shop/a/leave.py", "import shop.b.enter\n"),
            ("shop/b/__init__.py", ""),
            ("shop/b/enter.py", "x = 1\n"),
            ("shop/b/leave.py", "import shop.c.enter\n"),
            ("shop/c/__init__.py", ""),
            ("shop/c/enter.py", "x = 1\n"),
            ("shop/c/leave.py", last),
        ]
    };
    let (closed, open) = (files("import shop.a.enter\n"), files("x = 1\n"));
    let root = || {
        apart(
            "unit:a union unit:b union unit:c",
            (None, "at-import"),
            Vec::new(),
        )
    };

    let held = checked((&closed, &closed), root(), &[]);
    let added = checked((&open, &closed), root(), &[]);

    let three = Split {
        certain: 3,
        possible: 0,
    };
    let (new, owed, lines) = of_apart(&held);
    assert_eq!((new, owed), (Split::default(), three));
    assert_eq!(
        lines,
        [
            (false, "a and b load each other at import, through c."),
            (false, "a and c load each other at import, through b."),
            (false, "b and c load each other at import, through a."),
        ]
    );
    assert!(!held.refuses);
    let (new, owed, lines) = of_apart(&added);
    assert_eq!((new, owed), (three, Split::default()));
    assert_eq!(
        lines,
        [(true, "a and c now load each other at import, through b.")]
    );
    assert!(added.refuses);
}

/// An exception of an acyclic rule that avoids a set stays set aside where the check splits the rule's view at the set, which gives the view a second cut beside the exception's.
///
/// Scenario: the open units `a` and `b` of `shop/*`; `a/x.py` imports `shop.b.f`, `a/w.py` imports `shop.common`, which imports `shop.b.f`, and `b/g.py` imports `shop.a.z`, on the base and the head. The root declares `apart`, an acyclic rule of the two units avoiding `shop/common.py` and `shop/__init__.py`, up to `loaded`, and an exception of it from `a/x.py` to `b/f.py` and `b/__init__.py`.
///
/// Expected behavior:
/// - `apart` is kept, with no breach new or owed, since nothing that the rule follows joins `a` to `b`; its record counts the two imports that the exception masks;
/// - no finding of the declarations is told, and the check refuses nothing.
#[test]
fn an_exception_of_a_rule_that_avoids_a_set_stays_set_aside_where_the_view_is_split() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/common.py", "import shop.b.f\n"),
        ("shop/a/__init__.py", ""),
        ("shop/a/w.py", "import shop.common\n"),
        ("shop/a/x.py", "import shop.b.f\n"),
        ("shop/a/z.py", "x = 1\n"),
        ("shop/b/__init__.py", ""),
        ("shop/b/f.py", "x = 1\n"),
        ("shop/b/g.py", "import shop.a.z\n"),
    ];
    let masked = exception(
        11,
        "apart",
        ("//shop/a/x.py", "//shop/b/f.py union //shop/b/__init__.py"),
    );
    let avoiding = "//shop/common.py union //shop/__init__.py";
    let root = apart(
        "unit:a union unit:b",
        (Some(avoiding), "loaded"),
        vec![masked],
    );

    let judged = checked((&files, &files), root, &[]);

    let rule = judged.rules.iter().find(|rule| rule.id == "apart").unwrap();
    assert_eq!(rule.verdict, Some(Verdict::Kept));
    assert_eq!((rule.new, rule.owed), (Split::default(), Split::default()));
    assert_eq!(rule.masked, Some(2));
    assert!(judged.declarations.is_empty());
    assert!(!judged.refuses);
}
