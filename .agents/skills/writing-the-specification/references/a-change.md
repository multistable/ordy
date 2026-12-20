# A change

How a behaviour or a word changes: the page first. Open this when you change what a caller can observe, add a word, remove a promise or change a format's version, and when you find that the code and a page disagree.

## The order

**The order of every change is the page, its cases, then the code, in one change,** so that the code is written to a statement and tested against it, and the page never trails what the program does.

1. **The page.** Write the statement, and define each word that it brings: [`a-page.md`](a-page.md).
2. **Its cases.** Give each statement at least one input with the exact answer that the page gives it. A case is a test that writes the value out, and for an answer of the program a golden as well, with the exit that the page gives: [`form.md`](../../writing-tests/references/form.md) and [`cases-and-goldens.md`](../../writing-tests/references/cases-and-goldens.md) of `writing-tests`. Run them, and see them fail.
3. **The code,** until the cases pass.
4. **The last section.** Name the test's file beside the statement, after you have opened the test.

One pull request holds all four. A statement that lands with no test promises what nothing checks; code that lands with no statement does what no reader was told.

Exemplar: statement 8.6 of [`docs/spec/output.md`](../../../../docs/spec/output.md) bounds how deep a line nests. Its cases are `a_reader_reads_a_line_that_nests_64_levels_and_refuses_one_that_nests_65`, in [`crates/formats/src/output/tests/read.rs`](../../../../crates/formats/src/output/tests/read.rs), and the census's check of every line that the program prints; the page's last section names both files.

Held by nothing yet.

## A word

**A word enters the page first, and the `## Language` of the hub that owns it in the same change,** so that a word has one definition.

1. Define the word in the page, in the sentence that first uses it.
2. List it under Owns in the hub of the part that decides it, with the same meaning in one line.
3. Search the hubs: a word that another hub owns in the same sense is not coined again, and neither is a word that this part's hub lists under Never says or Synonyms to avoid. Use the other hub's word, or choose another.
4. Spell it the same in the code, in a message and in a test's doc.

Exemplar: output, refusal, code, reason, exit class and next action are each defined in [`docs/spec/output.md`](../../../../docs/spec/output.md) and owned by [`crates/formats/AGENTS.md`](../../../../crates/formats/AGENTS.md), which also lists response and reply as synonyms to avoid for output.

Held by the fifth check of [`REVIEW.md`](../../../../REVIEW.md), a name with no home, for the hub. Nothing yet holds that the page has the word.

## A behaviour and its page change together

**A change of behaviour with no change to the page is a finding of review, and so is a change to the page that no code and no test follow,** so that the page and the program never say two different things.

| The change | What it is |
|---|---|
| the program does otherwise than a statement says | a broken promise of a published format: mend the code, or change the statement, its cases and its row in the same change |
| the program does what no statement says | a behaviour with no statement: write the statement first |
| a statement is added or changed, and no test holds it | a promise that nothing checks: write its case, or take the statement out |
| the code and the value that its test expects change together, and no statement changes | a test moved to follow the code: an expected value comes from the page, so the page changes first, or the code is wrong |
| a statement is changed, and its test still writes out the old value | the test fails, which is the page and the code telling you that they differ |

When you find that the code and a page disagree, and the disagreement is not your change, do not mend either in passing. Report it: which statement, which input, and what the program gives. The page is what a reader was promised, so the code is mended to it unless the page is wrong, and a wrong page changes with its cases, in a change that says so.

Held by the sixth check of [`REVIEW.md`](../../../../REVIEW.md), a behaviour and its page apart, for the first row and the third; by its seventh, an expected value moved with the code, for the fourth; and by each test that writes out a value of the page, for the last. Nothing yet holds the second row: a behaviour that no page states is found by neither check.

## Removing a promise

**A statement stops promising in the change that stops holding it,** so that the page is never wider than what is held, and no other statement's number moves.

- Where it is the last statement of its section, it leaves the page, and its row leaves the last section with it.
- Where a statement of its section follows it, it stays at its number as one line that says where its matter went, such as "A missing import is not counted here: `imports.missing` counts them (10.3)", and its row says what holds that line, or that the code alone does. A list of a page has no gap, so this is how a number stays put.
- If a caller could still take the thing for a promise, it gains its line under what is not promised.
- The test that held it goes or changes in the same change. A test of Rust that is removed, skipped or loosened owes its trailer, `Test-Change`, which names the test and says why: `TEST-016` asks for it.

Held by nothing yet, for the statement; by `TEST-016`, for its test.

## A format's version

**A change that a reader of the older format would misread raises the format's version; adding a field never does,** so that a reader that checks the number first is never wrong about what it reads.

Section 3 of the exemplar states the rule, every kind of such a change, and what a reader does with it. A field removed, renamed, or given another type or another meaning is such a change. A field added to any object is not, and a reader ignores it.

Held by `OUT-003` for each kind that a schema spells: `cargo xtask gen` and `gen --check` judge each committed schema against the one that the code states, and refuse such a change before any file is written, and `cargo xtask verify` judges the committed schemas that a change touches against the base's once the base holds a release entry, each by the format that it states where the newest release publishes it; the tests of `crates/formats/src/output/tests/breaks.rs` plant each kind. The schemas of `ordy.toml`, which a person writes, are judged the other way, by what they take no more: `crates/formats/src/output/tests/narrowed.rs`. A field given another meaning, which no schema spells, is held by nothing: it is the rule for whoever changes the format. That is you.

## The committed files follow the code

**The committed files of a format are what the code states, written by `cargo xtask gen` alone,** so that a schema, the registry and the code never differ.

For the output the order inside step 3 is: the types of `crates/formats`, then `cargo xtask gen`, which writes the schemas and the registry, then the goldens, written again on purpose and read. [`crates/formats/AGENTS.md`](../../../../crates/formats/AGENTS.md) states the crate's rules.

Held by `each_committed_file_is_what_the_code_states_and_carries_the_version_in_its_name`, in [`crates/formats/src/output/tests/schema.rs`](../../../../crates/formats/src/output/tests/schema.rs): a committed file that is not what the code states fails it.
