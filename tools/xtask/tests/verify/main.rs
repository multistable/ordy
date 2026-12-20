// SPDX-License-Identifier: MIT OR Apache-2.0
//! The contract of the tool's commands, end to end, over a fake machine: no
//! program starts, no file is touched, no clock runs. Two kinds of test are
//! the exceptions: the tests of the hooks' script, which start `sh`, as the
//! hooks' hub says; and the tests that hold a committed file or folder to the
//! code, which read it from the tree when they run: `table/census.rs`, which
//! reads the tool's sources and hubs, `ci/workflow.rs`, which lists the
//! folder of the workflows, `ci/runners/`, which reads each workflow in it,
//! `guides/harness.rs`, which reads the link that
//! a harness finds the skills by, and `changelog/table.rs`, which reads the file
//! that the versioning page's example names, or the release entries. It holds each lint of the workspace and each
//! stage of `verify` with a case that must fail.
//!
//! Where each kind of lint keeps its case:
//!
//! - a lint of the table or a method of `clippy.toml`: a line of
//!   `cases/planted.txt` and its finding in `lints.rs`, which fails while one
//!   has none;
//! - any other stage: its tool's failing output, in `contract.rs` and in the
//!   stage's own tests; a file that does not parse, in `contract/unparsed.rs`;
//! - a pinned tool of the dependencies: its moved pin, in `dependencies.rs`;
//! - what a change's tests are: nextest's report for each fault that a
//!   narrower choice of tests misses, in `cases/selection/`, replayed in
//!   `selection.rs`;
//! - a variable that tells a test to rewrite what it compares with: an
//!   environment that sets it, in `rewrite.rs`, and a cargo configuration
//!   that sets it, recorded under `cases/rewrite/`;
//! - a lint of the map (`MAP-001` to `MAP-007`, `MAP-012`): a stand-in
//!   workspace recorded under `cases/map/`, or `cases/deny/` for `MAP-006`,
//!   and its finding in `map.rs` or `dependencies.rs`; which crate a section
//!   or a dependency names, in `map/places.rs`; what the stage does around
//!   its judgments, in `map/stage.rs`;
//! - the known findings and the trailers: a scratch repository's branch, in
//!   `cases/known/`, beside a control, replayed by `known.rs` and
//!   `weakened.rs`;
//! - `UPSTREAM-001`: a stand-in `upstream/` in a scratch repository,
//!   recorded under `cases/upstream/` and replayed in `upstream.rs`; what no
//!   recorded run reaches, in `upstream/stage.rs` and `upstream/base.rs`;
//! - what the workflow asks of the tool: a row of the archives that is not
//!   as its pin, planted in `src/ci/archives/tests.rs`; a run's list of
//!   jobs for each way it must not be green, in `ci/verdict.rs`; a base
//!   that gives no plan, in `ci/unasked.rs`; each way
//!   a test goes from the runner's list, recorded on a scratch copy of the
//!   tree under `cases/listed/`, with and without its trailer, replayed in
//!   `ci/listed/recorded.rs`; each way
//!   of weakening the workflow, planted in a copy of it, in `ci/shape.rs`,
//!   `ci/shell.rs`, `ci/secrets.rs` and `ci/cache.rs`; `ci/` holds the
//!   committed table of archives to the same judgment, and the committed
//!   workflow whole to the tables of `ci/table.rs`; the workflows' own
//!   lint: a planted workflow for each fault, beside a control, and what
//!   the pinned program printed of it, recorded under `cases/zizmor/` and
//!   replayed in `ci/hardening/zizmor.rs`; what git printed of a range of
//!   a scratch repository and what the pinned secret scanner reported of
//!   that stream, for a token that a commit adds, that a message holds,
//!   that a file's name is and that a change removes, for a key of several
//!   lines among lines of the base, for a merge that invents a line and
//!   one that takes it from a parent, and for the line that git prints
//!   above a change, recorded under `cases/scanned/` and placed in
//!   `ci/hardening/scanned.rs` and `ci/hardening/scanned_edges.rs`; GitHub's
//!   answers for the rules of `main`, under `cases/drift/`, compared in
//!   `ci/hardening/drift.rs`;
//!   and the second workflow whole, to the tables of
//!   `ci/hardening/rules_table.rs`;
//! - a lint of the sizes, the names and the inheritance (`STRUCT-001`,
//!   `STRUCT-006`, `STRUCT-009`, `NAME-004`, `LINTS-001`) and the time
//!   allowance (`TEST-027`): a stand-in workspace recorded under
//!   `cases/rules/`, and its finding in `rules/`;
//! - a stage of the Python member: a change that real runs judged, recorded
//!   under `cases/python/` and replayed in `python.rs`; a test file kept out
//!   of a run, in `python/hidden.rs`; a tool taken off the member's
//!   configuration or its lock, in `python/pinned.rs`;
//! - a hook: the harness's input and the reply it owes, recorded under
//!   `cases/hook/` and replayed in `hook/`; the shim itself, run under `sh`
//!   with stand-ins for git and for the program, in `hook/shim.rs`;
//! - a lint of the tracked files (`TREE-001`, `TREE-002`): a branch of a
//!   scratch repository, recorded under `cases/rules/` beside a control,
//!   and replayed in `rules/tracked.rs`;
//! - a lint on the hubs (`GUIDE-001` to `GUIDE-003`, `GUIDE-009`): a stand-in
//!   workspace with its hubs and one plant, recorded under `cases/guides/`,
//!   and its finding in `guides/`; what the stage does around its judgments, in
//!   `guides/stage.rs`, and what it reads of the tree, in `guides/tree.rs`.
//!   Every recorded stand-in workspace of this binary holds its hubs too, as
//!   `cargo xtask gen` wrote them there; the hubs of the fake tree are `HUBS`
//!   of `fake.rs`, written by hand in a hub's form;
//! - a lint of the changelog (`CHANGE-001`, `CHANGE-002`) and the census of
//!   the table of surfaces: a change to a copy of this tree in a scratch
//!   repository, recorded under `cases/changelog/` and replayed in
//!   `changelog/recorded.rs`; what no recorded run reaches, in
//!   `changelog/stage.rs` and `changelog/folder.rs`;
//! - a lint on the other guides, on a guide's prose and on a hub's words
//!   (`GUIDE-004`, `GUIDE-005`, `GUIDE-007`, `GUIDE-011`, `WORD-002`,
//!   `WORD-003`, and what `GUIDE-001` and `GUIDE-002` hold of a skill, a
//!   pattern and a rule card): a stand-in workspace with its guides and one
//!   plant, recorded under `cases/guides/`, and its finding in
//!   `guides/every.rs`; `GUIDE-011` in a scratch repository's branch, beside
//!   a control whose commit carries the trailer, in `guides/moved.rs`;
//! - the table of lints itself: `table/census.rs` fails while a row has no
//!   case that must fail, or names a hub that does not state its id, or an
//!   own finding a hub that does not state its word, and `table/explain.rs`
//!   holds the command `explain`;
//! - the command that prepares a release and the lints of a release's data
//!   (`CHANGE-003`, `CHANGE-004`): real runs on one scratch repository,
//!   recorded under `cases/changelog/` as `release-<case>.txt` and replayed
//!   in `changelog/release/cases.rs`;
//! - `cargo xtask semantic`, which is no stage of `verify`: what perch and
//!   the two programs of its install printed in real runs, recorded under
//!   `cases/semantic/`, and each of the command's judgments on a fake far
//!   side, in `semantic/`;
//! - the reader of syntax: what it writes, starts and answers, on the fake
//!   machine in `syntax/`; the parts that read through it hold their lints;
//! - a lint that reads the source's syntax (`TEST-005`, `TEST-017`): two
//!   samples that the real ast-grep read, recorded under `cases/source/`,
//!   and their findings in `source/samples.rs`; what the stage reads and
//!   starts, in `source/stage.rs`;
//! - a lint of the source's own form (`UNSAFE-001`, `LINTS-002`): samples
//!   that the real ast-grep read, recorded in `cases/source/forms.txt`, and
//!   their findings in `source/forms.rs` and `source/spellings.rs`;
//! - `cargo xtask land`, which is no stage of `verify`: what `gh` and git
//!   answered for real pull requests of this repository, recorded under
//!   `cases/land/`, and answers made from them by hand, one changed at a
//!   time, in `land/`;
//! - `OUT-003`: what git, the real generators and `gen` answered and
//!   printed in git for a source of the schema of an output that drops a
//!   property, the generator given `--base`, the copy of the base's folder,
//!   recorded in `cases/gen/break.txt` and replayed in `gen.rs`; what `gen`
//!   gives the generator before the first release and where the clone knows
//!   no base, and the base's schemas that it gives where the newest release
//!   publishes their format, and what the stage `released` reads, starts
//!   and finds as it judges the goldens of the command line's tests against the schemas of
//!   the newest release, on the fake machine with answers made by hand, in
//!   `gen/based.rs` and `gen/released.rs`, and which schemas of the base
//!   the stage `schemas` holds once the newest release publishes their
//!   format, and which it holds to nothing, in `gen/schemas/published.rs`; and what git and the generator
//!   answered the stage `schemas` in real runs of `verify`, of a break
//!   written into the source and the committed schema alike, and of the
//!   schema moved to another file with that break and without it, in
//!   `cases/gen/against.txt`, `renamed.txt` and `renamed-whole.txt`,
//!   replayed in `gen/schemas.rs`, each against a base that holds a release
//!   entry; of the first break against a base that holds none, in
//!   `cases/gen/unreleased.txt`; and what the real git listed for nine
//!   bases that hold something at `releases`, in `cases/gen/bases.txt`,
//!   for two that hold only names that open with a dot there, in
//!   `cases/gen/dot-alone.txt`, and for three that hold such a name
//!   beside another, in `cases/gen/dot-beside.txt`, each read in
//!   `gen/schemas/released.rs`.

mod changelog;
mod changes;
mod ci;
mod contract;
mod dependencies;
mod fake;
mod r#gen;
mod guides;
mod hook;
mod known;
mod land;
mod lints;
mod map;
mod python;
mod rewrite;
mod rules;
mod selection;
mod semantic;
mod source;
mod syntax;
mod table;
mod upstream;
mod weakened;
