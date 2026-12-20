The comparer of decisions, as section 10 of `docs/spec/record.md` states it.

## Rules

- **Both sides are read by `formats::Decision::read`; the oracle's file opens with `{"format": "oracle.decisions", "version": 1, "decisions": n}`, counting the lines after it, and a line of `base`, as a decision's record holds it, `commit` and `failed` is a decision it could not make, whatever else the line holds,** so that the sides meet in the published format alone. Held by `tests/read.rs` and `tests/nothing.rs`.
- **The comparison is over the oracle's decisions, by the first commit of `base.commits` and the commit, and a superset is the records selecting more, never less:** equal and an explained superset exit `0`, unexplained `1`. Held by `tests/less.rs`, `tests/more.rs` and `tests/compared.rs`.
- **Nothing that compared nothing or the wrong thing is a pass:** no decision in common, a file not whole, a decision not made, other recordings, a change decided twice, the sides swapped, and a file that cannot be read or is not of its format each exit `2`. Held by `tests/nothing.rs`, `tests/read.rs` and `tests/explained.rs`.
- **An explanation is a person's, of a test at a decision or at every decision or of a decision as a whole, never a record's `by`; its reader refuses a field it does not know,** since an explanation widens what passes. Held by `tests/explained.rs` and `tests/more.rs`.
- **Each path is numbered once in `Paths` for both sides, and each explanation is found by what it names,** so that a store of thousands of decisions compares in seconds; a report lists a decision's tests by path, never by number, so that the files' order changes no line. Held by `tests/compared.rs`, for the order.

## Commands

```sh
cargo nextest run -p replay -E 'test(/^decisions::/)'  # the readers, the comparison and the planted faults
cargo run -p replay -- decisions oracle.jsonl records.jsonl --explained explained.jsonl  # compares two files of decisions
```
