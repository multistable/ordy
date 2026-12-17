# The map

What a crate's folder says of it, and what may depend on what. Open this before you add a crate or a dependency of one crate on another, and when a `MAP-` finding names your change.

The facts are in [`crates/map.toml`](../../../../crates/map.toml): read them there. This page says how to read that file, and what holds each part of it.

## A crate's place

**A crate's folder is its place, and its name is its folder's,** so that a path says where a crate stands and what it may know.

- **The folder** takes one of three forms: `crates/<row>/<crate>`; `crates/<row>` for a row that is one crate; `crates/contexts/<context>/<layer>/<crate>`. A tool is `tools/<name>`.
- **The name** that a crate's manifest states is `ordy-<word>`, where the word is the crate's last folder. The program alone is `ordy`, and a tool is named for its folder, alone or after `ordy-`.
- **The root `Cargo.toml`** names each crate once in `members`, by its folder, and keys each crate that another depends on by its word, under `[workspace.dependencies]`.
- **In the map** a crate is spelled by its place: `<context>.<layer>.<crate>`, `<row>.<crate>`, or the row alone for a row that is one crate. So `engine.domain.facts`, `mechanisms.fold` and `formats`.

Exemplar: [`crates/faces/cli/Cargo.toml`](../../../../crates/faces/cli/Cargo.toml) is `ordy-cli`, in the row `faces`; the root [`Cargo.toml`](../../../../Cargo.toml) names it `crates/faces/cli` and keys it `cli`.

Held by MAP-002.

## The direction

**Dependencies run downward only,** so that a crate lower down never learns a word of one above it.

- **Rows.** `rows` lists them top to bottom, and each row's `may_depend_on` names the rows below that its crates reach. A row whose list is empty depends on no crate of the workspace.
- **Layers.** `layers` lists the four layers of a context top to bottom, and each layer's `may_depend_on` names layers below it, of its own context, and rows. A layer never names itself: a crate depends on a crate of its own layer only where its own section says so.
- **Contexts.** A context's `may_depend_on` names layers of the other context, and `engine` names none.
- **A crate's own section** says what the crate holds, in a `says` that holds a word, and every crate that the map names has one, as every tool's section says what the tool holds: a section with no `says`, and a crate that a list names with no section, are each a `[map]` finding. A row that is one crate is said by its row, and its section states no `says`. A section also holds the crate more strictly than its place does, or gives it an exception. The comment above each key of the map says what the key means.

So a crate's place comes first: the domain's one order, a face on an application alone, only a host on `infrastructure`, a suite in tests alone, a supplier through the crates that its line of `deny.toml` names as its wrappers.

Every row holds a crate: `hosts`, `faces`, `contexts`, `formats`, `mechanisms` and `utils`.

Held by the stage `map`. [`tools/xtask/src/map/mod.rs`](../../../../tools/xtask/src/map/mod.rs) states each id, `MAP-001` to `MAP-005`, `MAP-007` and `MAP-012`, and what it holds. Each id has a stand-in workspace that must fail, under [`tools/xtask/tests/verify/cases/map/`](../../../../tools/xtask/tests/verify/cases/map/map-001.txt). The tests of [`tools/xtask/tests/verify/map.rs`](../../../../tools/xtask/tests/verify/map.rs) replay them, each named for the id that it proves, and `the_clean_stand_in_with_every_exception_gives_no_finding` is their control.

## Reading a `MAP-` finding

The lint judges a crate by its folder and by the dependencies its manifest declares, never by its source. A finding about a dependency stands at the manifest's line that declares it. It names the two crates, each by its word and its place, and the list of the map that refused the dependency.

The fix is the finding's own: remove the dependency, or move what the crate needs into a crate that it may depend on. Never add a line to the map so that a finding goes away: [`placing.md`](placing.md#when-no-place-fits) says what to do when the map itself is wrong.

A map with a fault is a `[map]` finding, and no crate is judged by it.

## A supplier's crate

**A supplier's crate enters through the crates that its line of `deny.toml` names as its wrappers,** so that a foreign language is translated where the line says, and nowhere else.

A supplier is a third-party crate that carries a foreign language, such as a parser or a git library. Each is one line of `[bans] deny` in [`deny.toml`](../../../../deny.toml), which names its wrappers. A direct dependency on it from any other crate is the finding.

Held by MAP-006, in the stage `deny`, with its cases under [`tools/xtask/tests/verify/cases/deny/`](../../../../tools/xtask/tests/verify/cases/deny/deny-supplier.txt): `a_second_crate_that_depends_on_a_supplier_s_crate_is_map_006_and_its_wrapper_is_not`, in [`tools/xtask/tests/verify/dependencies.rs`](../../../../tools/xtask/tests/verify/dependencies.rs).

## A face and a host

**A face adapts, and never decides; a host composes, and holds no logic.** So every behaviour is tested as a value in the crate that owns it, and one place touches the process.

| | A face | A host |
|---|---|---|
| reads the process's arguments and variables | never: each arrives as a value | alone |
| writes to standard output and standard error | never: it returns the text, and names the stream | alone, in `main` |
| decides what the answer is | never: it turns a caller's words into a call, and returns the answer in the published language | never: it returns what the crates below return |
| makes a refusal | by its reason's constructor in `formats` | never |
| depends on a context | on its `application` alone | on any layer, `infrastructure` among them |
| is tested | as values: a command line and a setting in, an output out | as the built program: its two streams and its exit status |

A leaf that asks nothing of a context lives whole in the face, as `describe` does in [`crates/faces/cli/src/describe/`](../../../../crates/faces/cli/src/describe/run.rs).

Exemplar: `answer` in [`crates/faces/cli/src/answer/run.rs`](../../../../crates/faces/cli/src/answer/run.rs) takes the tree, the words and the setting, and returns an `Answered`: the output, the text to write, the stream and the exit status. `main` in [`crates/hosts/ordy/src/main.rs`](../../../../crates/hosts/ordy/src/main.rs) reads the words and the variable, calls `answer`, writes the text to the stream that the answer names, and exits with its status.

Held by:

- `print_stdout`, `print_stderr` and `disallowed_methods`, for the writing (OUT-001): a host's `main` lifts the last with `#[expect]` and its reason;
- MAP-003 and MAP-007, for what each may depend on;
- `LAYER-API`, a rule of the semantic tier, as advice, for a face that never decides: [`semantic`](../../semantic/SKILL.md) says how its findings are answered;
- nothing yet, for the reading of the process and for a host that holds logic.

The rows' own hubs state the rest: [`crates/faces/AGENTS.md`](../../../../crates/faces/AGENTS.md) and [`crates/hosts/AGENTS.md`](../../../../crates/hosts/AGENTS.md). The long form is [`decide-apart-from-apply.md`](../../../patterns/decide-apart-from-apply.md).

## A tool

**A tool stands outside the rows,** so that no change to the product rebuilds what judges it.

A tool is a member in `tools/<name>`. It states `publish = false`, and depends on a crate of the workspace only where its section of the map lists it; `xtask` is given none. Nothing depends on a tool, save in tests on one whose section says so; a tool's own list names such a tool by its place, `tools.<name>`.

Exemplar: [`tools/xtask/Cargo.toml`](../../../../tools/xtask/Cargo.toml). Held by MAP-002: `map_002_the_tools_depend_only_on_what_the_map_lists_and_nothing_depends_on_them`, in [`tools/xtask/tests/verify/map.rs`](../../../../tools/xtask/tests/verify/map.rs).

## The Python member

**A module of the Python package imports only the modules below it,** in the one order that its contract lists, so that the package's layering is a fact too.

The member stands outside the workspace, and the map says nothing of it. Its order is the contract of [`python/pyproject.toml`](../../../../python/pyproject.toml), and [`python/AGENTS.md`](../../../../python/AGENTS.md) states its rules, in Python's own words: a package, a module, an import.

Held by the stage `import-linter`: `an_import_that_the_contract_forbids_is_a_finding_at_the_import_s_line` and `a_module_with_no_layer_in_the_contract_is_a_finding_at_the_module`, in [`tools/xtask/tests/verify/python.rs`](../../../../tools/xtask/tests/verify/python.rs).
