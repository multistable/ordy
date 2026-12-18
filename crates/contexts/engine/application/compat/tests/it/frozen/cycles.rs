// SPDX-License-Identifier: MIT OR Apache-2.0
//! An `acyclic_siblings` contract whose ignored imports are accepts between units: it freezes with them, so that a contract that is kept comes back kept (7.2 of `docs/spec/migrate.md`).

use declarations::{Table, Value};
use graph::{Graph, Head};
use ordy_compat::Listing;

use super::declared::{document, listed, table, text, tree};
use super::judged::{alone, aside, frozen, held, read_from_the_top, refrozen};

/// The files of a package `app` whose four children `a`, `b`, `c` and `d` each hold a module `p`.
const FILES: [(&str, &str); 9] = [
    ("app/__init__.py", "app"),
    ("app/a/__init__.py", "app.a"),
    ("app/a/p.py", "app.a.p"),
    ("app/b/__init__.py", "app.b"),
    ("app/b/p.py", "app.b.p"),
    ("app/c/__init__.py", "app.c"),
    ("app/c/p.py", "app.c.p"),
    ("app/d/__init__.py", "app.d"),
    ("app/d/p.py", "app.d.p"),
];

/// Returns the contract file that keeps the children of `app` acyclic, with the ignored imports `ignored`, each owed.
fn siblings(ignored: &[String]) -> String {
    let head = "[importlinter]\nroot_packages =\n    app\n\n[importlinter:contract:it]\nname = it\ntype = acyclic_siblings\nancestors =\n    app\ndepth = 0\n";
    if ignored.is_empty() {
        return head.to_owned();
    }
    let owed: Vec<String> = ignored
        .iter()
        .map(|import| format!("    # debt (owner: us): It waits.\n    {import}\n"))
        .collect();
    format!("{head}ignore_imports =\n{}", owed.concat())
}

/// Returns the open units of the children of `app`, and the rule `it`, which keeps the four of [`FILES`] acyclic, as a migration writes it.
fn acyclic() -> [(&'static str, Table); 2] {
    let open = ("open", Value::Boolean(true));
    let mut rule = held();
    rule.retain(|(key, _)| *key != "universe");
    rule.extend([
        ("id", text("it")),
        (
            "members",
            text("unit:a union unit:b union unit:c union unit:d"),
        ),
        ("universe", text("//app")),
        ("avoiding", text("//app except units(//app)")),
    ]);
    let units = table(1, &[("match", text("app/*")), open]);
    [("units", units), ("acyclic", table(2, &rule))]
}

/// An accept between two units of an acyclic rule is written as an ignored import between their modules, whichever of the two it names first.
///
/// Scenario: on `app`, whose children `a` and `b` import each other: the contract that keeps its children acyclic and ignores `app.a.p -> app.b.p`, and that which ignores the import back; and the rule written by hand, with an accept from `a` to `b`, one from `b` to `a`, and an exception from each to the other.
///
/// Expected behavior:
/// - each frozen contract is kept, and ignores one import or more between the two;
/// - an accept is listed widened, and an exception is not listed.
#[test]
fn an_aside_between_two_units_is_written_as_the_imports_between_their_modules() {
    let imports = [("app/a/p.py", "app/b/p.py"), ("app/b/p.py", "app/a/p.py")];
    let snapshot = tree(&FILES, &imports);
    let graph = Graph::<Head>::of(&snapshot);
    for ignored in ["app.a.p -> app.b.p", "app.b.p -> app.a.p"] {
        let given = siblings(&[ignored.to_owned()]);
        let frozen = refrozen(&graph, &given);

        assert_eq!(alone(&read_from_the_top(&graph, &given)), ["kept"]);
        let judged = read_from_the_top(&graph, &frozen.text);
        assert_eq!(alone(&judged), ["kept"], "{ignored}: {}", frozen.text);
        assert!(frozen.text.contains(" -> "), "{}", frozen.text);
        let said: Vec<&str> = listed(&frozen).into_iter().map(|(_, said)| said).collect();
        assert_eq!(said, ["widened"], "{ignored}");
    }

    let [units, rule] = acyclic();
    let why = ("why", text("It waits."));
    let owed = [why.clone(), ("owner", text("us"))];
    for ends in [("unit:a", "unit:b"), ("unit:b", "unit:a")] {
        for (name, more, said) in [
            ("exceptions", &[why.clone()][..], &[][..]),
            ("accept", &owed[..], &["widened"][..]),
        ] {
            let tables = [
                units.clone(),
                rule.clone(),
                aside((name, 3), "it", ends, more),
            ];
            let frozen = frozen(&graph, &document(&tables, &[]));
            let full = frozen.listed.clone();

            let judged = read_from_the_top(&graph, &frozen.text);
            assert_eq!(alone(&judged), ["kept"], "{name} {ends:?}: {}", frozen.text);
            let listed: Vec<&str> = listed(&frozen).into_iter().map(|(_, said)| said).collect();
            assert_eq!(listed, said, "{name} {ends:?}: {full:?}");
        }
    }
}

/// An end that names a package's own file alone masks the imports of that file, and of no module below the package; and one that joins units, paths and own files, those of the modules of each.
///
/// Scenario: on `app`, the rule that keeps its children acyclic, with an exception each way between an end and `unit:b`, and with an accept from that end to `unit:b`. Where `a/p` and `b/p` import each other, the ends are the own file of `a`, and, `c/p` and `b/p` importing each other too, `unit:a`, alone, and joined with `//app/c`, with `//app/c/p.py` and with the own file of `c`. Where the own file of `a` and `b/p` import each other, they are that file, and, with `c` as before, that file joined with `unit:c` and with `//app/c`.
///
/// Expected behavior:
/// - the contract is kept where the ends name each import between `b` and the two, and broken where an own file stands for a module below it;
/// - where no import joins them, the aside is listed left out, and else an accept is listed widened, and an exception is not listed.
#[test]
fn an_end_masks_the_imports_of_the_modules_that_it_names_and_of_no_other() {
    let below = [("app/a/p.py", "app/b/p.py"), ("app/b/p.py", "app/a/p.py")];
    let own = [
        ("app/a/__init__.py", "app/b/p.py"),
        ("app/b/p.py", "app/a/__init__.py"),
    ];
    let third = [("app/c/p.py", "app/b/p.py"), ("app/b/p.py", "app/c/p.py")];
    let file = "//app/a/__init__.py";
    let rows = [
        (below, &[][..], file, "broken", false),
        (own, &[], file, "kept", true),
        (below, &third, "unit:a", "broken", true),
        (below, &third, "unit:a union //app/c", "kept", true),
        (below, &third, "//app/c/p.py union unit:a", "kept", true),
        (
            below,
            &third,
            "unit:a union //app/c/__init__.py",
            "broken",
            true,
        ),
        (
            own,
            &third,
            "unit:c union //app/a/__init__.py",
            "kept",
            true,
        ),
        (
            own,
            &third,
            "//app/c union //app/a/__init__.py",
            "kept",
            true,
        ),
    ];
    let why = ("why", text("It waits."));
    let owed = [why.clone(), ("owner", text("us"))];
    for (first, more, end, verdict, written) in rows {
        let snapshot = tree(&FILES, &[&first[..], more].concat());
        let graph = Graph::<Head>::of(&snapshot);
        for (name, more, said) in [
            ("exceptions", &owed[..1], None),
            ("accept", &owed[..], Some("widened")),
        ] {
            let mut tables = acyclic().to_vec();
            tables.push(aside((name, 3), "it", (end, "unit:b"), more));
            if name == "exceptions" {
                tables.push(aside((name, 4), "it", ("unit:b", end), more));
            }

            let frozen = frozen(&graph, &document(&tables, &[]));

            let judged = read_from_the_top(&graph, &frozen.text);
            assert_eq!(alone(&judged), [verdict], "{name} {end}: {}", frozen.text);
            let said = if written { said } else { Some("left_out") };
            let listed = listed(&frozen);
            assert!(
                listed.iter().all(|(_, how)| Some(*how) == said),
                "{name} {end}: {:?}",
                frozen.listed
            );
            assert_eq!(listed.is_empty(), said.is_none(), "{name} {end}");
        }
    }
}

/// An `acyclic_siblings` contract of one generation with ignored imports has the verdict of its frozen file: kept where they keep it, and broken where a cycle is left.
///
/// Scenario: every set of up to twelve imports among the modules of four siblings that a number below 4096 gives, one bit an import, each nineteenth of them, with the ignored imports that a second number draws among those that the tree holds, each owed.
///
/// Expected behavior:
/// - the two verdicts are one for each; 60 of the contracts kept and more ignore an import, and 20 and more are broken.
#[test]
fn a_contract_with_ignored_imports_is_judged_as_its_frozen_file_is() {
    let children = ["a", "b", "c", "d"];
    let ordered = children
        .iter()
        .flat_map(|from| children.iter().map(move |to| (*from, *to)));
    let all: Vec<(&str, &str)> = ordered.filter(|(from, to)| from != to).collect();
    let (mut kept, mut broken, mut failed) = (0, 0, Vec::new());
    for number in (0..4096_u32).step_by(19) {
        let held = all.iter().zip(0..).filter(|(_, at)| number >> at & 1 == 1);
        let held: Vec<(&str, &str)> = held.map(|(pair, _)| *pair).collect();
        let path = |child: &str| format!("app/{child}/p.py");
        let paths: Vec<(String, String)> = held
            .iter()
            .map(|(from, to)| (path(from), path(to)))
            .collect();
        let imports: Vec<(&str, &str)> = paths
            .iter()
            .map(|(from, to)| (from.as_str(), to.as_str()))
            .collect();
        let snapshot = tree(&FILES, &imports);
        let graph = Graph::<Head>::of(&snapshot);
        let drawn = number.wrapping_mul(2_654_435_769) >> 16;
        let ignored = held.iter().zip(0..).filter(|(_, at)| drawn >> at & 1 == 1);
        let ignored: Vec<String> = ignored
            .map(|((from, to), _)| format!("app.{from}.p -> app.{to}.p"))
            .collect();
        let given = siblings(&ignored);
        let verdict = read_from_the_top(&graph, &given);
        let frozen = refrozen(&graph, &given).text;
        if alone(&read_from_the_top(&graph, &frozen)) != alone(&verdict) {
            failed.push(format!("{verdict:?}\n{given}\n{frozen}"));
        }
        if alone(&verdict) == ["kept"] {
            kept += usize::from(!ignored.is_empty());
        } else {
            broken += 1;
        }
    }
    assert!(failed.is_empty(), "{}: {}", failed.len(), failed[0]);
    assert!(kept > 60 && broken > 20, "{kept} kept, {broken} broken");
}

/// Accepts of every two members of a cycle leave no cycle, whichever member each names first, since each is written one way, by the names of its two.
///
/// Scenario: on `app`, whose `a` imports `c`, `c` imports `b` and `b` imports `a`, the rule that keeps its children acyclic, with the accepts from `a` to `b`, from `b` to `c` and from `c` to `a`, none of which names an import as it stands.
///
/// Expected behavior:
/// - the frozen contract ignores the import from `a` to `c` alone, and is kept;
/// - the two accepts whose import leads the other way are listed left out, with that way named.
#[test]
fn accepts_round_a_cycle_are_written_one_way() {
    let imports = [
        ("app/a/p.py", "app/c/p.py"),
        ("app/c/p.py", "app/b/p.py"),
        ("app/b/p.py", "app/a/p.py"),
    ];
    let snapshot = tree(&FILES, &imports);
    let graph = Graph::<Head>::of(&snapshot);
    let owed = [("why", text("It waits.")), ("owner", text("us"))];
    let mut tables = acyclic().to_vec();
    for (line, ends) in [(3, ("a", "b")), (4, ("b", "c")), (5, ("c", "a"))] {
        let (from, to) = (format!("unit:{}", ends.0), format!("unit:{}", ends.1));
        tables.push(aside(("accept", line), "it", (&from, &to), &owed));
    }

    let written = frozen(&graph, &document(&tables, &[]));

    let frozen = &written.text;
    let judged = read_from_the_top(&graph, frozen);
    assert_eq!(alone(&judged), ["kept"], "{frozen}");
    assert_eq!(frozen.matches(" -> ").count(), 1, "{frozen}");
    assert!(frozen.contains("    app.a.** -> app.c.**\n"), "{frozen}");
    let out = written.listed.iter();
    let out: Vec<&str> = out
        .filter(|one| one.listing == Listing::LeftOut)
        .map(|one| one.why.as_str())
        .collect();
    assert_eq!(out.len(), 2, "{out:?}");
    let way = "leads from the first of its two ends by name to the second";
    assert!(out.iter().all(|why| why.contains(way)), "{out:?}");
}

/// A generation whose universe leaves out a folder that import-linter does not read, as a migration writes it where a route through the folder breaks the rule, is written as that generation, so that the file breaks on a cycle that the contract breaks on.
///
/// Scenario: on `app`, whose `m` and `n` are joined in a cycle through `old`, a folder with no `__init__.py`, and which holds `my-old`, a folder whose name is no identifier: the two generations below `app`, each over the units of one match, and each with a universe that leaves out `old`, where `m/x` and `m/y` import each other, and where they do not; and the same with universes that leave out `m`, which import-linter reads.
///
/// Expected behavior:
/// - the frozen contract is of two generations, with nothing listed, and is broken where the two import each other and kept where they do not;
/// - the rules whose universes leave out `m` are left out.
#[test]
fn a_generation_that_leaves_out_what_import_linter_does_not_read_is_written() {
    let files = [
        ("app/__init__.py", "app"),
        ("app/m/__init__.py", "app.m"),
        ("app/m/k.py", "app.m.k"),
        ("app/m/x.py", "app.m.x"),
        ("app/m/y.py", "app.m.y"),
        ("app/my-old/z.py", ""),
        ("app/n/__init__.py", "app.n"),
        ("app/n/k.py", "app.n.k"),
        ("app/old/z.py", "app.old.z"),
    ];
    let mut imports = vec![
        ("app/m/k.py", "app/old/z.py"),
        ("app/old/z.py", "app/n/k.py"),
        ("app/n/k.py", "app/m/k.py"),
    ];
    let declared = |left: &str| {
        let generation = |line: u32, depth: &str, units: &str| {
            let mut rule = held();
            rule.retain(|(key, _)| *key != "universe");
            rule.extend([
                ("id", text(&format!("it-app-{depth}"))),
                ("members", text(&format!("unit:{units}"))),
                ("universe", text(&format!("//app except {left}"))),
                ("avoiding", text(&format!("//app except unit:{units}"))),
            ]);
            ("acyclic", table(line, &rule))
        };
        let matched = |line: u32, of: &str, name: &str| {
            let open = ("open", Value::Boolean(true));
            let entries = [("match", text(of)), ("name", text(name)), open];
            ("units", table(line, &entries))
        };
        let tables = [
            matched(1, "//app/*", "app/*"),
            matched(2, "//app/*/*", "app-2/*/*"),
            generation(3, "1", "app/*"),
            generation(4, "2", "app-2/*/*"),
        ];
        document(&tables, &[])
    };
    for verdict in ["kept", "broken"] {
        if verdict == "broken" {
            imports.extend([("app/m/x.py", "app/m/y.py"), ("app/m/y.py", "app/m/x.py")]);
        }
        let snapshot = tree(&files, &imports);
        let graph = Graph::<Head>::of(&snapshot);

        let written = frozen(&graph, &declared("//app/old"));

        let judged = read_from_the_top(&graph, &written.text);
        assert_eq!(alone(&judged), [verdict], "{}", written.text);
        assert!(written.text.contains("depth = 1"), "{}", written.text);
        assert_eq!(listed(&written), [], "{:?}", written.listed);

        let read = listed(&frozen(&graph, &declared("//app/m")));
        let out = |id: &str| read.contains(&(id.to_owned(), "left_out"));
        assert!(out("it-app-1") && out("it-app-2"), "{read:?}");
    }
}
