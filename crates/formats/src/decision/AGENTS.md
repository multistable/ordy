A decision's record: what a run answers of one change, as section 9 of `docs/spec/record.md` states it.

## Rules

- **Every decision's record carries `format_version` 0, the one constant `DECISION_VERSION` and the number in its schema's name, `decision.v0`, a format of its own beside a run's record,** so that each is versioned apart. Held by `tests/schema.rs`.
- **`Decision::read` refuses a line deeper than `DEPTH` first, then another version, then a value outside the page's sets, field by field, then what 9.4 does not hold: the decision's word, then `changed`, then `digests`, then `suite`, then the tests,** so that a comparer never reads a decision it would misread. Held by `tests/read.rs`, `tests/held.rs`, `tests/suite.rs` and `tests/digests.rs`.
- **The `by` of a test's record and of a ground is a closed word, `TestedBy` or `UnnarrowedBy`, and its `says` the producer's own sentence, which no comparison reads,** so that why a decision decided is read and never compared. Held by `tests/read.rs`.
- **`Decision::line` writes the one line that `Decision::read` reads back as the same decision, with `digests`, each in 64 hexadecimal digits in small letters, `suite`, `at_least`, each test's `chain` and each ground's `paths` where it holds them,** so that what `impact --out` writes is what a comparer reads. Held by `tests/written.rs`, `tests/suite.rs` and `tests/digests.rs`.
- **No test of a decision is a `conftest.py` (9.2), and the changed paths, the suite and the tests are returned in the order of their paths,** so that no answer depends on the order a record gave. Held by `tests/held.rs` and `tests/read.rs`.
