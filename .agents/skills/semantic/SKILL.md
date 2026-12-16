---
name: semantic
description: "How the semantic tier is used: when `cargo xtask semantic` runs, how a finding of a rule is fixed or dismissed in place, what its four exits mean, and how a rule is proposed, measured and made to gate. Use when a change is about to be called ready, when a finding of a rule under `.perch/rules/` arrives, when you write or read a dismissal, or when you propose or change a rule."
---

# The semantic tier

`cargo xtask semantic` asks a model, through the program perch, what no lint can answer about a change. A rule is one item of a file under [`.perch/rules/`](../../../.perch/rules/): a sentence that must hold of each file, each method or each test that the rule covers. "Rule" and "gate" are perch's words, said here of perch's things alone. The part's own rules are in its hub, [`tools/xtask/src/semantic/AGENTS.md`](../../../tools/xtask/src/semantic/AGENTS.md), which this file does not repeat.

Of a test's doc, each half has its own holder: the lints `TEST-005` and `TEST-017`, in the stage `source` of `verify`, hold that the doc has its three parts in their order and that the test asserts, and the rule `TEST-005.outcomes` judges what no lint can read, whether the outcomes that the list names are the ones that the body asserts.

## When it runs

1. **Once, before a change is called ready,** as `cargo xtask semantic --base origin/main`: each file that the change edited is put to each rule that covers it. A second run asks only of a file that changed since.
2. **Never at a stop, and never as a stage of `verify`:** each question is a request to a service, which costs time and money, and may not be answered. What needs no model is held by `verify`: its stage `semantic-files` judges the rule files and their cases on every change.
3. **By a maintainer.** The command needs the endpoint and its key in its environment, `PERCH_BASE_URL` and `PERCH_API_KEY`, for that one command. A contributor needs no key: `cargo xtask verify` is all that a contribution owes.
4. **As advice.** Every rule in force states `gate: false`, so what the model finds is printed and fails no run. Only a rule that gates fails a run, and only under `ORDY_SEMANTIC=enforce`.

## A finding, and how it is answered

A finding of a rule is one line on standard output: the rule's id, the unit's place, how sure the model is, and the rule's sentence. A unit that also fires on the base's text is inherited, and one under a dismissal is dismissed; each is a note, and neither is a finding. Each finding gets one of two answers.

- **Fix the unit,** where the sentence does not hold of it.
- **Dismiss it in place, with the reason,** where the model is wrong: `// perch: ignore[ID] -- why` on a line of its own directly above the unit, with nothing between the two but comment lines and attributes, each on one line; `#` in Python. For a rule of whole files, the line stands among the comment lines that open the file. The reason stands in the file's text, so the model reads it with the unit, as a person does: it can move the answer.

A rule over a part's language, one of whole files that sends a hub and has no labelled case, is judged on each file by two of three askings, since one answer moves between two askings. Where the first two answers agree, that is the verdict, and a third is asked only where they differ; a note gives the answers wherever one is past the floor.

A dismissal is counted in the run's notes, with its reason, and is never silent. One whose unit answers under the floor in a run is no finding: it is said in a note, with the answer, since an answer moves between two askings.

The findings of the command's own, `[semantic]`, fail the run under either mode. They are a dismissal that no asking can make good, one that gives no reason, names no rule of its file or stands above no unit; a rule file that does not read; a rule whose document is not there for a file it covers, whose `where` covers no tracked file, or that no labelled case and no planted offender measures; a labelled case whose rule, file or unit is not there; and a covered file that is a link or is not text.

Two things are judged by no rule, and are held by review: a test that a macro makes, which perch does not read (a note names its file), and a rule that its own change weakens (a note names each rule that the change edits, with whether it gates, and one more names a rule that gates from the change). A change that edits a file that labelled cases name is told to measure those rules again.

## The four exits

| Exit | A change's run | A measurement, `--calibrate` | What to do |
|---|---|---|---|
| `0` | nothing that the change brought fires, or what fires is advice | every case answers as it is labelled | read the findings and the notes, and answer each finding |
| `1` | a finding of the command's own, or, under `ORDY_SEMANTIC=enforce`, of a rule that gates | a finding of the command's own, or a case or a planted offender that answers otherwise, whatever the mode and the rule's gate | fix what the line names |
| `2` | a tool failed, or the far side fell silent after a unit had fired | a tool failed | follow the failure's own fix, and run it again |
| `3` | the far side did not answer, and nothing had fired: the run fails open | the far side did not answer: the measurement is not whole | run it again later; nothing was judged |

A tool fails when perch cannot be installed or started, when the key is refused, and when a covered file cannot be read by perch, which is spared with the rule's `except`.

## Proposing a rule

1. **The maintainer approves the rule first:** its sentence, what it covers and its floor. A change of a rule's sentence or floor that changes what it judges goes back to the maintainer.
2. **It lands as advice:** `gate: false`, written out, with a floor from 50 to 99.
3. **It lands with its labelled cases,** in [`.perch/rules/cases.toml`](../../../.perch/rules/cases.toml): a planted offender that must fire, and at least six exemplars that must stay quiet, with a twin in each language that the rule covers. A rule of a part's language has no labelled case: its id opens with `LANG-`, its document is the hub that states the language in a `## Language` section, it is asked three times of every file it covers and judged two of three, and its offender is a text planted where it reaches, which must fire.
4. **`cargo xtask semantic --calibrate` measures it** against the far side, and the pull request states each case's probability. A case that the model answers otherwise is a finding: reword the sentence until the case answers as expected. The floor is never raised to pass a case, and no case is removed for its answer.
5. **It gates only after it has been measured on this repository's own pull requests,** by a change of its own, on the maintainer's word.

## What holds this

The command holds its own contract: the tests of [`tools/xtask/src/semantic/`](../../../tools/xtask/src/semantic/AGENTS.md) and of `tools/xtask/tests/verify/semantic/`. The stage `semantic-files` holds, with no model, that each rule file and case reads and names what is there, and that each rule has what measures it. A rule file and the cases beside it are among the files that judge a change, which [`GOVERNANCE.md`](../../../GOVERNANCE.md) says wait for one whole read by an agent, and a read of each round of fixes after it, before they merge, and a rule's text waits for the maintainer's word. Nothing holds when the tier is run, or that a finding was answered: each is held by the one who follows this file.
