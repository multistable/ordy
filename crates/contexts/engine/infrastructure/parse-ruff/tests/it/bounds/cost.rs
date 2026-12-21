// SPDX-License-Identifier: MIT OR Apache-2.0
//! The time that a reading takes grows with the size of the file, and never
//! with its square: each test here reads a file large enough that a step
//! taken once for each pair of its parts would not end within the time that
//! `verify` gives a test, TEST-027.

use std::fmt::Write as _;

use facts::{Guard, Within};

use crate::given::{at, extracted};

/// A place on a long line is found without counting the line again for each place.
///
/// Scenario: a file of one line holds an assignment of a string of 4,000,000 characters, `x = "aaa…";`, and after it 100,000 assignments, `a=1;`, with no line end but its last: each definition's place asks the column of its name, the characters before it on the line, of which there are four million and more.
///
/// Expected behavior:
/// - the file is read whole, with 100,001 definitions;
/// - the first is at line 1 column 1, the second at column 4,000,008, after the string and its statement, and the last at column 4,400,004.
#[test]
fn a_place_on_a_long_line_is_found_without_counting_the_line_again() {
    let text = format!(
        "x = \"{}\";{}",
        "a".repeat(4_000_000),
        "a=1;".repeat(100_000)
    );

    let facts = extracted(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(facts.definitions.len(), 100_001);
    assert_eq!(
        facts.definitions.first().map(|definition| definition.place),
        Some(at(1, 1))
    );
    assert_eq!(
        facts.definitions.get(1).map(|definition| definition.place),
        Some(at(1, 4_000_008))
    );
    assert_eq!(
        facts.definitions.last().map(|definition| definition.place),
        Some(at(1, 4_400_004))
    );
}

/// A use is given to the imports that wait for it once, and never to each import of the name again.
///
/// Scenario: a file imports `x` on each of its first 50,000 lines, and then uses `x` on each of the next 50,000. A reading that gave each use to every import of the name again, whether or not it waits, takes 55 seconds at this size, where a test may take 4.
///
/// Expected behavior:
/// - the file is read whole, with 50,000 imports;
/// - each import's bound name is first used at line 50,001 column 1, the first use written after it.
#[test]
fn a_use_is_given_to_the_imports_that_wait_for_it_once() {
    let text = format!("{}{}", "import x\n".repeat(50_000), "x\n".repeat(50_000));

    let facts = extracted(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(facts.imports.len(), 50_000);
    assert!(
        facts
            .imports
            .iter()
            .all(|import| import.used_while_loading == Some(at(50_001, 1)))
    );
}

/// A comprehension's own names are looked up, and never looked through.
///
/// Scenario: a file imports `n0` on line 1, and on line 2 holds a list comprehension that binds 50,000 names, `n0` first, in one target, and reads each of them in its element. A reading that looked each name up through the list of names takes more than three times the 4 seconds that a test may take at this size, and under a second if they are looked up in a map.
///
/// Expected behavior:
/// - the file is read whole, with its one import;
/// - the import has no use while the module loads: each name read in the element is the comprehension's own.
#[test]
fn a_comprehension_s_own_names_are_looked_up_and_never_looked_through() {
    const SIZE: usize = 50_000;
    let own: Vec<String> = (0..SIZE).map(|name| format!("n{name}")).collect();
    let own = own.join(", ");
    let text = format!("import n0\ny = [({own}) for ({own}) in z]\n");

    let facts = extracted(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(facts.imports.len(), 1);
    assert_eq!(
        facts
            .imports
            .first()
            .map(|import| import.used_while_loading),
        Some(None)
    );
}

/// A name that an import binds to `typing` is looked up among the names kept for `TYPE_CHECKING`, and never looked through them.
///
/// Scenario: a file binds `typing` under 50,000 names, `import typing as t0` to `t49999`, one to a line, and then writes `if t<n>.TYPE_CHECKING:` for each of them, in the same order, each over `pass` but the last, which is over `import a`. A reading that looked each name up through the names kept compares more than a billion pairs of names at this size.
///
/// Expected behavior:
/// - the file is read whole, with 50,001 imports;
/// - the import of `a` stands in one guard, `TypeChecking`.
#[test]
fn a_name_bound_to_typing_is_looked_up_and_never_looked_through() {
    const SIZE: usize = 50_000;
    let mut text = String::new();
    for name in 0..SIZE {
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(text, "import typing as t{name}");
    }
    for name in 0..SIZE {
        let body = if name + 1 == SIZE { "import a" } else { "pass" };
        let _ = writeln!(text, "if t{name}.TYPE_CHECKING:\n    {body}");
    }

    let facts = extracted(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(facts.imports.len(), SIZE + 1);
    let last = facts
        .imports
        .last()
        .map(|import| facts.within(import.within));
    assert_eq!(last, Some(vec![&Within::Guard(Guard::TypeChecking)]));
}

/// A run of lines continued by backslashes, in a text that is not well formed, is one indentation, read once.
///
/// Scenario: a file's first line is `)`, which closes nothing and makes the text not well formed; then 2,000,000 lines that each hold a backslash alone, which continues the line, and then `import after`. The line after `)` is written with an indentation of all of them, and no line end inside it starts a line: a reading that read an indentation again at each of them would read the run once for each line.
///
/// Expected behavior:
/// - the file hits no cap: the run is one indentation, which counts two;
/// - `import after` is read, at line 2,000,002 column 1.
#[test]
fn a_run_of_continued_lines_is_one_indentation_read_once() {
    let text = format!(")\n{}import after\n", "\\\n".repeat(2_000_000));

    let facts = extracted(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(
        facts
            .imports
            .iter()
            .map(|import| (import.binds(), import.place))
            .collect::<Vec<_>>(),
        [(Some("after"), at(2_000_002, 1))]
    );
}

/// A string and a chain are kept once by a lookup, and never by looking through those kept.
///
/// Scenario: a function holds 50,000 statements, each a distinct dotted string and a distinct chain on an imported name, `"a.b0"; m.c0`, and then each of them again. A reading that looked each text up through the strings and the chains kept so far would compare more than a billion pairs of texts at this size.
///
/// Expected behavior:
/// - the file is read whole, with 50,000 strings and 50,000 chains, each kept once;
/// - the last of each is at line 50,002, where the first run of statements ends.
#[test]
fn a_string_and_a_chain_are_kept_once_by_a_lookup() {
    const SIZE: usize = 50_000;
    let run = (0..SIZE)
        .map(|at| format!("    \"a.b{at}\"; m.c{at}\n"))
        .collect::<Vec<_>>()
        .concat();
    let text = format!("import m\ndef f():\n{run}{run}");

    let facts = extracted(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!((facts.strings.len(), facts.chains.len()), (SIZE, SIZE));
    assert_eq!(
        (
            facts.strings.last().map(|string| string.place),
            facts.chains.last().map(|chain| chain.place)
        ),
        (Some(at(50_002, 5)), Some(at(50_002, 17)))
    );
}

/// The folding of a file makes at most 64 characters for each of its bytes and 4,096 besides, and every value after that is any string.
///
/// Scenario: a module assigns `A` 100 times, each a distinct string of 250 characters that starts `pkg.m`, so that `A` is 100 known strings; then writes 5,000 lines `f"{A}{A}.x<n>"`, each of which pairs the strings of `A` until the width's 100 strings are passed, some 150,000 characters made for each line. A reading with no fuel makes some 750 million characters; the file's 125,000 bytes give a fuel of some 8 million.
///
/// Expected behavior:
/// - the file is read whole;
/// - the first line's value is kept, at line 101: its prefix the 248 characters that the strings of `A` share, and its suffix `.x0`;
/// - fewer than 1 line in 50 is kept: after the fuel runs out, each value is any string, which is not kept;
/// - the last line's value is not kept.
#[test]
fn the_folding_of_a_file_makes_at_most_its_fuel() {
    const LINES: usize = 5_000;
    let shared = format!("pkg.m{}", "x".repeat(243));
    let assigned: Vec<String> = (0..100)
        .map(|index| format!("A = \"{shared}{index:02}\"\n"))
        .collect();
    let written: Vec<String> = (0..LINES)
        .map(|index| format!("f\"{{A}}{{A}}.x{index}\"\n"))
        .collect();
    let text = format!("{}{}", assigned.concat(), written.concat());

    let facts = extracted(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    let first = facts.folded.first();
    assert_eq!(first.map(|folded| folded.place), Some(at(101, 1)));
    assert_eq!(
        first.map(|folded| &folded.value),
        Some(&facts::Values::Open {
            prefix: shared,
            suffix: ".x0".to_owned()
        })
    );
    assert!(
        (1..LINES / 50).contains(&facts.folded.len()),
        "{}",
        facts.folded.len()
    );
    let last = u32::try_from(100 + LINES).unwrap();
    assert!(
        facts
            .folded
            .last()
            .is_some_and(|folded| folded.place.line.get() < last)
    );
}

/// The facts keep a value that many names share no more often than the fuel pays for: each copy burns its characters.
///
/// Scenario: a module assigns `W` a value of 64 strings of 996 characters each, by six conditionals in a row, and `A = __name__ + "." + W`; then 2,000 functions each return `f"{A}"`, a value that starts with the module's anchor and is kept in each function's body, where nothing but the facts' copy burns, since `A`'s value is shared.
///
/// Expected behavior:
/// - the file is read whole;
/// - the facts hold no more characters of folded strings than the fuel of the file's size: 64 for each byte and 4,096 besides;
/// - `A`'s own value is kept first, at line 3, and the first function's after it; the last function's is not.
#[test]
fn the_facts_keep_a_shared_value_no_more_often_than_the_fuel_pays_for() {
    const FUNCTIONS: usize = 2_000;
    let wide: Vec<String> = (0..6u8)
        .map(|at| {
            let one = char::from(b'a' + at).to_string().repeat(166);
            let other = char::from(b'n' + at).to_string().repeat(166);
            format!("('{one}' if c else '{other}')")
        })
        .collect();
    let functions = (0..FUNCTIONS)
        .map(|at| format!("def f{at}():\n    return f\"{{A}}\"\n"))
        .collect::<Vec<_>>()
        .concat();
    let text = format!(
        "c = 1\nW = {}\nA = __name__ + \".\" + W\n{functions}",
        wide.join(" + ")
    );

    let facts = extracted(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    let held: usize = facts
        .folded
        .iter()
        .map(|folded| match &folded.value {
            facts::Values::Known(strings) => strings.iter().map(|text| text.chars().count()).sum(),
            facts::Values::Open { prefix, suffix } => {
                prefix.chars().count() + suffix.chars().count()
            }
        })
        .sum();
    assert!(held <= text.len() * 64 + 4_096, "{held}");
    let places: Vec<_> = facts
        .folded
        .iter()
        .take(2)
        .map(|folded| folded.place)
        .collect();
    assert_eq!(places, [at(3, 5), at(5, 12)]);
    let last = u32::try_from(3 + 2 * FUNCTIONS).unwrap();
    assert!(
        facts
            .folded
            .last()
            .is_some_and(|folded| folded.place.line.get() < last)
    );
}
