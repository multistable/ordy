# Versioning

What a version of ordy promises, and how each change is recorded.

## What the number tracks

The number is the program's, `ordy`. ordy judges an adopter's code by the rules that the adopter declares, and selects the tests that a change owes. So its findings can fail an adopter's CI, and its selection decides which of an adopter's tests run. The policy is therefore one sentence:

**The minor number rises for any change of a stable surface that can turn a passing CI red, hide a test that would have run, or change what a script reads. The patch number rises for everything else.**

The program and the Python package carry that one version. Every other Rust crate is internal: it is numbered `0.0.N`, with one N for all of them, which rises by one with every release that raises the version, and it promises nothing. The two crates that are run or loaded, the program and the extension module of the Python package, take the one version from the workspace. Both lie under `crates/hosts/`, and no crate outside that folder takes it: a release refuses one that does. Cargo treats each `0.0.N` as incompatible with the last, so nobody floats onto a break, and an internal crate needs no exact pin on another.

## What a bump means before 1.0

Until 1.0 a version is `0.MINOR.PATCH`. Cargo's default requirement on `0.2.1`, and Python's compatible-release requirement `~=0.2.1`, each admit `0.2.5` and never `0.3.0`: both read such a number as this page means it.

- A bump of the middle number, as from 0.1.3 to 0.2.0, may break a stable surface.
- A bump of the last number, as from 0.1.0 to 0.1.1, never does.

A patch may hold:

- a fix that makes a stable rule report **fewer** findings;
- a fix that makes the default selection **wider**;
- an addition that changes nothing that exists: an optional key of a document that an adopter writes, an option of a command, a field of an output;
- behaviour in preview;
- a deprecation, with its warning;
- a format's next version, offered behind an option;
- support for a later version of Python.

A minor may also hold:

- a fix that makes a stable rule report **more** findings;
- any change that makes the default selection **narrower**;
- a changed default;
- behaviour in preview made stable;
- the removal of a deprecated thing, once it has kept working through one release at least after the release that first warned;
- a format's next version as the default;
- the end of support for a version of Python that has reached its end of life;
- a system dropped, or its oldest version raised.

So a fix that makes a stable surface stricter is never a patch: an adopter who admits patches alone never sees CI turn red, or a test go unrun, because of such a fix. A surface in preview, as the table below marks it, may become stricter in any release, a patch among them.

## The surfaces and their tiers

The policy covers:

- the commands, their options and their exit classes;
- the JSON output, and each record that ordy writes for a program to read;
- the documents that an adopter writes, with their keys and their defaults;
- the rules that ordy holds with no configuration, what each stable form of rule means, and the default selection;
- the documented interface of the Python package, and the hooks of its plugins.

A surface is a part of what is covered that the tree holds and that a committed file states: a schema, the registry's data, the goldens of a command's JSON output, the file that gives a package's names. Each has a tier:

- **stable**: what this page states holds for it;
- **preview**: it may change or go in any release.

The format of a run's record, of a decision's and of a recording each has a **datasheet**, at the head of [`spec/record.md`](spec/record.md) and of section 6 of [`spec/impact.md`](spec/impact.md): who owns the format, its grain, which is what one record stands for, where its fields are stated, its caveats and its freshness, each naming the statements that it rests on.

A stable surface is promised from the first release that is no alpha on, and a beta or a release candidate is a release for this purpose: whatever is published has readers. An alpha promises less, as "Pre-releases" says. Before a first release, an alpha among them, no reader exists: no change to a surface's file is judged against its base as a break, and the file under `changes/` that records it states `breaks = false`. After it, a format is held from the release that publishes it: one that the newest release does not publish, as a next version beside the one before, has no reader yet, and no change to its schema is judged as a break: the file that records it states `breaks = false`.

| Surface | What it is | Files | Tier |
|---|---|---|---|
| `ordy describe` | the command that describes the command tree, with its arguments and the options that every command takes | `crates/faces/cli/tests/it/goldens/json/*.json` | stable |
| `output.v1` | the one line of JSON that every command prints | `crates/formats/schemas/output.v1.json` | stable |
| `description.v1` | what `ordy describe` returns | `crates/formats/schemas/description.v1.json` | stable |
| `registry.v1` | the registry as data: the exit classes, the codes with the exit class that each sets, and the reasons | `crates/formats/registry.v1.json`, `crates/formats/schemas/registry.v1.json` | stable |
| `record.v1` | the record that a run leaves for a program to read: its rules, each with its verdict, and its findings; what `ordy check` returns in its native reading | `crates/formats/schemas/record.v1.json` | stable |
| `import ordy` | the names that the Python package gives a caller: the graph that it opens read-only, with its files, its digest, its calls not worked out and the questions that it answers, `why`, `reach`, `dependents` and `select`, each answer's fields, and its refusal, as [`spec/python.md`](spec/python.md) states | `python/src/ordy/__init__.py`, `python/src/ordy/graph.py`, `python/src/ordy/questions.py`, `python/src/ordy/refused.py` | preview |
| `ordy.recorder` | the plugin of pytest that records which test used which path of a repository, as [`spec/recorder.md`](spec/recorder.md) states: the module that pytest loads, and its option `--ordy-recording`; the start-up files that the wheel installs, and their variable `ORDY_RECORDER_CHILDREN` | `python/src/ordy/recorder.py`, `python/src/ordy-recorder.pth`, `python/src/ordy-recorder.start` | preview |
| `ordy.selection` | the plugin of pytest that runs, of the test files that a decision chose among, those that it owes, as [`spec/selection.md`](spec/selection.md) states: the module that pytest finds by its entry point `ordy`, its option `--ordy-decision`, and the exit `0` of a run that it leaves with no test | `python/src/ordy/selection.py` | preview |
| `ordy.grimp` | grimp 3.20's graph of a codebase's modules, read-only, under grimp's names, parameters, defaults and exceptions, as section 6 of [`spec/python.md`](spec/python.md) states, with each place where its meaning differs from grimp's | `python/src/ordy/grimp/__init__.py`, `python/src/ordy/grimp/_refusals.py`, `python/src/ordy/grimp/exceptions.py` | preview |
| `profile.v2` | what `ordy profile` returns: the digest of a codebase's graph, how many files of each kind it holds, the roots it was read under and each project with its own roots, what its statements name outside it, its cycles at import, what was not read whole, and the calls whose names it did not work out | `crates/formats/schemas/profile.v2.json` | stable |
| `ordy profile` | the command that profiles the graph of a folder's files: its digest, how many files of each kind it holds, the roots it was read under and each project with its own roots, what its statements name outside it, its cycles at import, what was not read whole, and the calls whose names it did not work out; and, with `--snapshot`, writes the graph to a file | `crates/faces/cli/tests/it/goldens/profile/json/*.json` | preview |
| `chain.v1` | what `ordy why` returns: the witness that one set of files reaches another, hop by hop, or none | `crates/formats/schemas/chain.v1.json` | stable |
| `set.v2` | what `ordy reach`, `ordy dependents` and `ordy query` return: a set's files and external packages, each with its certainty | `crates/formats/schemas/set.v2.json` | stable |
| `ordy why` | the command that answers whether one set of files can load another, and by which chain | `crates/faces/cli/tests/it/goldens/questions/json/why-*.json` | preview |
| `ordy reach` | the command that lists what a set of files can load, each member with its certainty | `crates/faces/cli/tests/it/goldens/questions/json/reach*.json` | preview |
| `ordy dependents` | the command that lists what can load a set of files, each member with its certainty | `crates/faces/cli/tests/it/goldens/questions/json/dependents*.json` | preview |
| `ordy query` | the command that lists the set that one selector names, each member with its certainty | `crates/faces/cli/tests/it/goldens/questions/json/query*.json` | preview |
| `impact.v1` | what `ordy impact` returns: the tests that a change can reach, each with why, what pulls them, the changed files that no test reaches, and the grounds on which every test is to run | `crates/formats/schemas/impact.v1.json` | stable |
| `ordy impact` | the command that says which tests a change can reach, as [`spec/impact.md`](spec/impact.md) states | `crates/faces/cli/tests/it/goldens/impact/json/*.json` | preview |
| `decision.v1` | the record of what a run answers of one change: the test files that it owes, each with why it is owed, or every test | `crates/formats/schemas/decision.v1.json` | stable |
| `recording.v1` | a recording of what one run of a suite was seen to use: for each path, the tests, folders, files of the codebase or the run that opened, loaded, listed or checked it | `crates/formats/schemas/recording.v1.json` | stable |
| `recording.v0` | a recording at version 0, deprecated: version 1's fields, which the reader reads until 0.2.0 removes it, as 6.4 of [`spec/impact.md`](spec/impact.md) states | `crates/formats/schemas/recording.v0.json` | preview |
| `compatible.v0` | what `ordy check --compat` returns: each of import-linter's contracts with its verdict and why, its ignored imports, its warnings, the pairs of modules that break it with their chains, the nominated imports of an `acyclic_siblings` contract, and the undeclared modules of an exhaustive one; the counts of each verdict, the ids given twice, and, from 0.1.3, what import-linter does not see of the root packages for want of an `__init__.py` | `crates/formats/schemas/compatible.v0.json` | preview |
| `ordy check` | the command that checks a change in its native reading, as [`spec/check.md`](spec/check.md) states, and a repository's import-linter contracts in the compatible reading, which its switch `--compat` chooses, as import-linter 2.15 and 2.18 judge them | `crates/faces/cli/tests/it/goldens/check/json/*.json` | preview |
| `migration.v0` | what `ordy rules migrate` returns: the files that it wrote, what each of import-linter's contracts and each ignored import became, and what was left | `crates/formats/schemas/migration.v0.json` | preview |
| `ordy rules migrate` | the command that writes a repository's import-linter contracts as ordy's rules, as [`spec/migrate.md`](spec/migrate.md) states | `crates/faces/cli/tests/it/goldens/migrate/json/*.json` | preview |
| `frozen.v0` | what `ordy rules freeze` returns: the file of import-linter's contracts that it made, how many it holds, and each rule that it left out, widened or narrowed, with why | `crates/formats/schemas/frozen.v0.json` | preview |
| `ordy rules freeze` | the command that writes a repository's rules as one file of import-linter's contracts, as [`spec/migrate.md`](spec/migrate.md) states | `crates/faces/cli/tests/it/goldens/freeze/json/*.json` | preview |
| `draft.v0` | what `ordy init` returns: the configuration that it wrote, each unit that it drafted, and how many grants they hold | `crates/formats/schemas/draft.v0.json` | preview |
| `ordy init` | the command that gives a repository that declares nothing its first units, as [`spec/init.md`](spec/init.md) states | `crates/faces/cli/tests/it/goldens/init/json/*.json` | preview |
| `ordy.toml` | the file in which an adopter declares the rules: the configuration at the top, there or in the table `[tool.ordy]` of `pyproject.toml`, and a local file beneath it; every key of each of their tables, and what it holds, as [`spec/documents.md`](spec/documents.md) states | `crates/formats/schemas/configuration.v1.json`, `crates/formats/schemas/local-file.v1.json` | stable |

A change names the surfaces it touches by the names in the first column. A command's surface is named `ordy` and the command's path, a format's by its name and its version, the file that an adopter writes by the file's name, the Python package's by the statement that brings it, and a plugin of pytest by the module that pytest loads. Every command that `ordy describe` lists has its row. `tools/xtask/surfaces.toml` holds this table as data.

**The tools hold what a file states, and nothing else.** `cargo xtask verify` holds the files of the third column: a change to one of them is recorded, as the last section of this page says. A part of what is covered that no committed file states is held by the tests and by review: the class that a command exits with is one. "Not built yet" lists each.

The options `--human`, `--help` and `--version`, and the variable `ORDY_OUTPUT` with its values `json` and `human`, belong to every command and are stable as names and values.

The variables `ORDY_CACHE_DIR`, the folder that ordy keeps its cache in, and `ORDY_THREADS`, the most threads that list a working tree, read a codebase's files, link them, or check import-linter's contracts, at once, are stable as names and as what they set; neither changes an answer. A value of `ORDY_THREADS` that is not a whole number above zero, in digits alone, is not taken, and ordy reads on as many threads as the machine runs at once. With no `ORDY_CACHE_DIR`, the cache is in `~/Library/Caches/ordy` on macOS and in `~/.cache/ordy` on Linux, or on either in `ordy` in `XDG_CACHE_HOME` where that is set, and in `%LOCALAPPDATA%\ordy\cache` on Windows. It takes about 10 MB for Django and 40 MB for Airflow. The cache's folder is the user's own: a relative path is not taken, and, on Unix, a folder, or one in it, that another user owns or that the group or others may write is not used, as git reads no repository that is not the user's own, and the folders above the cache's folder are not checked, as git does not check those above a repository; ordy then runs with no cache and says nothing of it in its line. On macOS, a folder whose access list lets another user write, which its mode does not show, is used. ordy marks as a cache, and prunes, only a folder that it made. Beside a tree's facts, ordy keeps the graph of its last run, and answers from it only where every entry that the tree lists is as it was, and every file that the graph was read from holds the bytes that it held, or, in a working tree, bytes whose facts the graph reads as it read the facts that the cache still keeps for the bytes that it held (graph 2.89). For a revision of a repository's history (`ordy profile --at`), it keeps the graph of each revision's files under the id under which the history holds them, the 8 graphs read most recently in each repository, and one store of facts that the repository's revisions share, `revisions.pack`, beside the newest of its trees' facts; what no run read for 7 days is pruned, as the rest of the cache is. A file's stamp is trusted only where the file was last changed 2 s or more before the run that kept it began, by the machine's clock against the times that the file system records: on a network file system whose server's clock runs more than 2 s behind the machine's, a file changed again within that lag can keep its stamp, and the cache can give its earlier facts or graph: a tree on such a file system is not covered by the promise that the cache never changes an answer. ordy also keeps what each folder of a tree listed, with the folder's own stamp, and takes a folder's names from it where that stamp is the same and settled: on a file system that keeps no true time of a folder's change, or where the clock is set back while a tool restores a folder's time, a name added to a folder can be missed in the same way. On a system other than Unix no such memory is kept.

Not covered, in any release:

- the rendering for a person, and the wording of any message, fix or description: a program reads the line, and branches on `code`, on `reason` and on the keys of `details`;
- the notes and the logs on standard error, which a program never reads for a value;
- speed;
- what ordy stores for its own use, such as a cache, which any release may invalidate;
- the Rust crates;
- anything in preview.

Section 9 of [`spec/output.md`](spec/output.md) lists what the output itself does not promise. What neither list of this section names promises nothing.

## What a reader of the output owes

[`spec/output.md`](spec/output.md) is the contract of the output, and its section 3 states a reader's duties. Every line that a command prints carries `format_version`, a whole number, and the committed schema of the line carries the same number in its file name, as `output.v1.json` does. A reader:

- ignores a field that it does not know;
- refuses a line whose `format_version` it does not know, and reads no other field of it;
- still has the `code`, the `fix` and the exit class of a refusal whose reason it does not know: the set of reasons may grow, and the codes and the exit classes are closed.

Adding a field never raises the number. It rises only for a change that a reader of the older version would misread: a field removed, renamed or given another type or another meaning. A version that no release has published has no reader, and no change raises it: before the first release none has been, and after it a next version is not until a release publishes it.

**`ordy.toml` is read by ordy and written by an adopter, so that what breaks it is the reverse.** A break is a change by which a file that was read is refused, or says something else: a key, a word or a shape taken no more, a key that a table must now hold, another default. What is taken beside what was, as a new key is, breaks no file. Its `format_version` is the version that the file is written for; `1` is the version that this page promises, and a file of version `0` is read as one of version `1`.

This page adds how such a change arrives: as the format's next version. It is first offered beside the current one, behind an option, in any release. It becomes the default in a minor, and the older version stays available for at least one minor after that.

## Preview

A form of rule that is added, and a change to what a stable thing does, arrive behind the option `--preview` first. A behaviour that first arrives behind preview stays there through one release at least after the release that first carried it, and is made stable only in a minor. So one that arrives in 0.2.3 may be stable in 0.3.0 if 0.2.4 came between, and no sooner than 0.4.0 if the next release is 0.3.0. An addition that changes nothing that exists, such as an option or a field, is no change of behaviour, and neither is a fix: the two lists above say which release may hold each.

A surface that exists only in preview has the tier `preview`, and may change or go in any release.

## Deprecation

A deprecated command, option or field of the JSON keeps working through one release at least after the release that first warned, and is removed only in a minor. An option that first warns in 0.3.2 still works in the next release, whichever that is. If that release is 0.3.3, the option may go in 0.4.0; if it is 0.4.0, the option may go no sooner than 0.5.0.

The warning is given at every use. It names the release that removes the thing, it goes to standard error, and it is never part of the JSON. The changelog records a deprecation as a change of the kind `deprecated`.

## Pre-releases

A pre-release is `-alpha.N`, `-beta.N` or `-rc.N`, and nothing else. Python's index spells the same pre-release in Python's own way: `0.2.0-rc.1` is `0.2.0rc1` there, and `0.1.0-alpha.1` is `0.1.0a1`.

**An alpha promises nothing beyond what its reference pages state, and every surface is in preview in it, whatever its tier in the table.** Its reference pages are the pages of [`spec/`](spec/) at its commit, and what they state binds from the first release, an alpha among them: a format's version, for one, rises from then on for any change that a reader of the older version would misread, as section 3 of [`spec/output.md`](spec/output.md) states. An alpha leads to the release that it names: `0.1.0-alpha.1` is the first alpha of 0.1.0, and comes before it.

An alpha is published as a release is: the distribution `ordy`, and then the Python package's, `ordy-api`, on Python's package index, and the program's archives with their checksums on a GitHub release, marked as a pre-release where a release's is not. `ordy-api` requires `ordy` at its own version, so that `pip install --pre ordy-api` installs both.

## Pinning

An adopter pins ordy by the version that it installs, as `pip install ordy==<version>` does in the job of [`from-import-linter.md`](from-import-linter.md#5-in-ci). So findings and selections change only when the adopter chooses to upgrade. A key of the configuration, `required-version`, by which ordy refuses to run at a version that the key does not admit, is not built yet.

## Support

Only the latest release receives fixes. `SECURITY.md`, at the repository's root, says how to report a vulnerability.

ordy supports every version of CPython that has not reached its end of life. Building it from source needs the Rust compiler that `rust-version` names in the root `Cargo.toml`, or a later one.

Each release is built for these systems:

- Linux, on x86-64 and arm64: glibc 2.17 (`manylinux_2_17`) or musl 1.2 (`musllinux_1_2`), or later;
- macOS: 11.0 or later on arm64, 10.12 or later on x86-64;
- Windows, on x64 and arm64: 10 or later.

The program's archives for Linux are linked statically against musl, and run on either. A system is dropped, or its oldest version raised, only in a minor release. Each build but the musl wheels is tried on a newer version of its system, not on the oldest one listed.

## A bad release

A version number is never used twice. A bad release is fixed forward, by a later patch. It is then yanked on each registry that holds it, with its reason, and never deleted, and the changelog marks it. That mark will be the one alteration that a release entry admits.

A release's tag is made last, with the GitHub release, once everything else is published: a tag cannot be taken back.

## Publishing

`.github/workflows/release.yml` publishes a release, and nothing else does. It is started by hand, and it is a dry run unless its input `publish` asks: it then builds and holds every target, and publishes nothing. On a run from `main` that asks, one job publishes, once every other has passed, in the environment `release`, which waits for the owner's approval. That job alone is granted an identity token. No job reads a stored secret; the run's own token, which GitHub gives each job with that job's grants, is named by that job alone, and only there may it write, where every other job may read the repository's contents and nothing more. Two runs never publish at once, since a second waits for the first. It attests each artefact's provenance; uploads to Python's package index by trusted publishing, with attestations, the distribution `ordy`, its wheels and its source distribution, and then `ordy-api`'s, the wheel for free-threaded CPython 3.15 among them; and then makes the GitHub release, an alpha's marked as a pre-release and a release's not, with the program's archives, the version's release entry as JSON, each schema of `crates/formats/schemas/`, as `record.v1.schema.json` for `record.v1.json`, the registry's data, `registry.v1.json`, their checksums and their attestation, publishing it, and so making its tag, last. The entry is the line that `cargo xtask release` printed, which the job writes again from the committed `releases/<version>.toml` with Python's own reader of TOML, and runs no program that the run built. It publishes a release, `MAJOR.MINOR.PATCH`, or an alpha, `MAJOR.MINOR.PATCH-alpha.N`, from the commit that added its release entry, and refuses any other version, a beta and a release candidate among them, one whose tag stands, a commit that did not add the version's entry, or one where a file of `changes/` still waits. The GitHub release's notes say what it is: an alpha's, that it promises nothing beyond what its reference pages state and that every surface is in preview; a release's, that its stable surfaces are promised as this page says; and each, that `CHANGELOG.md` says what it changed. A start by hand runs on a branch and builds its newest commit, while the entry and `CHANGELOG.md` say what changed up to the commit that added the entry, which holds no waiting file (`CHANGE-004`): so a run is started right after the pull request that prepared the version lands, and where another has landed since, the next is prepared, by `cargo xtask release` after a release and by `cargo xtask release --alpha` after an alpha, and published once it lands.

**A publish that stops half-way.** The index refuses a file that it already holds, and the run keeps its artefacts for one day. So, once the index holds any file of a version, that version is spent: no run can publish it again. Before it uploads, the job keeps with the run, as the artefact `release-github`, every file that the GitHub release attaches: the archives, the entry as JSON, the schemas, the registry, their checksums and the attestation. Where the upload of `ordy` stops before the index holds a file, the job may be run again. Where it stops after, or `ordy`'s passes and `ordy-api`'s then stops, as it does where the index holds no trusted publisher for `ordy-api`, or the GitHub release is not made or not published, the step that failed says what is left, and there are two ways on: within the day, a maintainer finishes the release by hand from that run's artefacts, the files that the index lacks from the jobs that built them, then the GitHub release from `release-github`, publishing the draft where one stands; or it is fixed forward by the next release, or by the next alpha after an alpha, and the spent one is yanked. Where the index holds no trusted publisher for `ordy-api`, its files go up by hand with a token of the owner's account on the index, with no attestation, which makes the project. The index judges the name `ordy-api` as its pending publisher is added, and makes the project from that publisher at a run's first token: where it cannot, it refuses the token, and the upload of `ordy` stops before any file goes up, at each run, until the publisher is removed.

## 1.0

1.0 puts the stable surfaces under the major number: from then on, only a later major version may break one. It comes once each format has stayed at one version for two minors. How releases are numbered from 1.0 on is not settled here yet.

## The changelog

The changelog is data. A pull request that alters what a surface's file states adds one file under `changes/` at the repository's root; the rules below say exactly when one is owed. At a release, the release tool gathers those files into that version's release entry, which stays in the repository as data, and removes them. It then writes `CHANGELOG.md` from every release entry, and gives the version's release entry as JSON, which the release attaches. So the page that a person reads and the data that a program reads cannot disagree.

A change's file is TOML, named for the change in lower-case words joined by `-`, as `changes/describe-command.toml`. It opens with its licence's SPDX line, as the example below shows, and holds these four keys and no other:

| Key | Value |
|---|---|
| `kind` | one of `added`, `changed`, `deprecated`, `removed`, `fixed`, `security` |
| `breaks` | `true` if the change breaks a stable surface or retires a format, whatever its tier, else `false` |
| `surfaces` | the names of the surfaces it touches, as the table of surfaces gives them; one at least, each once |
| `text` | one sentence for a person, ending with a full stop, on one line |

For example, `changes/describe-command.toml`:

```toml
# SPDX-License-Identifier: MIT OR Apache-2.0
kind = "added"
breaks = false
surfaces = ["ordy describe"]
text = "`ordy describe` prints the command tree, or one leaf of it with its template, its parameters, the schema of its result and its refusals, as one line of JSON or, with `--human`, as a rendering for a person."
```

A change of the kind `fixed` that makes a stable rule report more findings, or the default selection narrower, states `breaks = true` from the first release on.

`cargo xtask verify` holds each file under `changes/` to this form (`CHANGE-001`). A name of `surfaces` is a row of the table of surfaces; a file of the kind `removed` alone may name a surface that has left it. A `text` holds no bare address outside a code span, since a renderer of the changelog makes a link of one whatever is escaped around it: an address with a scheme, one that opens `www.` and an e-mail address are each written between backticks.

**What a pull request owes** (`CHANGE-002`) is settled by the files of the table of surfaces, and by nothing else:

- a pull request that alters or removes a file of a surface owes a file under `changes/` that names the surface, and so does one that alters the `files` of a row that stands;
- a file that it adds under a path of a row that stands owes nothing, since nothing that was stated changed: a golden for a case that had none is such a file;
- a row that it adds to the table owes a file of the kind `added` that names the surface, and a row that it removes owes one of the kind `removed`;
- it removes no file from `changes/`, which a release alone empties, but in one case: when it removes the row of a surface whose file of the kind `added` still waits, it removes that file and owes none of the kind `removed`, since nothing was released under that name. A waiting file that also names a surface that stays is rewritten, and not removed.

A file under `changes/` answers when the pull request adds it, or alters what it says: its `kind`, its `breaks`, its `surfaces` or its `text`. So two changes to one surface before a release may share one file, whose text the second rewrites. What a file says is read as a reader reads it: the spacing and the case of its `text` and the order of its `surfaces` alter nothing. So a file that gains a blank line, a space, a capital, another mode or another name, with its words as they were, answers nothing, and neither does a file added that says what another already says.

The file is owed whatever was altered, even wording that this page does not cover: it then states `breaks = false`. A pull request that touches no file of a surface, and not the table, owes nothing, whatever else it changes.

**The table accounts for the folders that it names** (`[surfaces]`). In each folder that holds a stable surface's file, every file with the same ending, directly in that folder, is one that some row names; every path of a row names a file; and no part of the path of a surface's file is a link. So a schema added beside the first, as a format's next version is, is given a row of its own, and with the row its file of the kind `added`; or, where it states the same surface, it joins that surface's row, which then owes a file that names the surface. A folder that held no surface's file, be it under the goldens' or beside them, is review's to see, with the row that it should bring. So are the files beside a surface in preview, which may change or go in any release: its own files are held, and its folder is not.

**A release is prepared by `cargo xtask release`,** which a maintainer runs with the day of the release, as `--day 2026-11-21`. It works out the version. The first release carries the version that the program's manifest states. Each later one is the next minor when a waiting file states `breaks = true`, and else the next patch, counted from the program's version; after an alpha, the next patch is the version that the alpha leads to, and so is the next minor after an alpha of a minor. The option `--minor` makes any release the next minor, to batch what breaks, and nothing lowers a number. The option `--alpha` makes the release an alpha of the version that it would be, numbered one above the newest alpha of that version, or 1: the first alpha of a tree at 0.1.0 with no release entry is `0.1.0-alpha.1`. A release is numbered above every release before it, and is of no earlier day than the newest of them; the same day is allowed.

The command then gathers the waiting files into the version's release entry, `releases/<version>.toml`: the version, the day, and each file's name with its four keys, in the order of the names. It removes the files and writes `CHANGELOG.md` from every release entry. A release whose version is not the one that the tree already states, which is every release but a first one made without `--minor`, raises the two numbers wherever each is stated: the product's version, in the manifest that states it and, in Python's spelling, in the Python package's three places, `VERSION` of `python/src/ordy/version.py` and, in `python/pyproject.toml`, the package's own version and the program's that it requires; and N, in each crate that is not run or loaded and in each requirement of the workspace on a crate of its own. It then brings both lock files in line, `Cargo.lock` and `python/uv.lock`, and ends by asking cargo and uv whether each is: a release that the command prepared leaves a tree that builds. A release must leave more than that, a tree on which the whole `cargo xtask verify` passes, every stage of it: so no test states the version as a literal, and each that needs it reads it from the workspace's manifest. It prints the release entry as one line of JSON. With no waiting file there is no release, unless `--empty` asks for one that gathers none: its release entry holds no change. An alpha gathers the waiting files as a release does, and `CHANGELOG.md` shows it. No beta and no release candidate is prepared.

**A release is begun on a clean tree.** The command refuses to start when a waiting file, a release entry, `CHANGELOG.md`, a file that states a number or a lock file differs from the commit, so that no file is gathered twice. What it reads is held before it writes: a waiting file that has not its form, or that names a surface which neither the table nor a release holds, a release entry that does not read, and a program whose version is not the newest release entry's are each refused with nothing written. A step that fails names every path that the run wrote or removed before it, and the commands that restore the tree.

`CHANGELOG.md` lists the versions newest first, each under the heading `## <version> - <YYYY-MM-DD>`, the day of its release, which the version's release entry records. Under each, the changes are grouped by kind, each kind under its name, in the order that `kind` lists them above. Within a group the changes that break come first, and each part is in the order of the files' names. Each change is one line: its text, then the surfaces it touches in brackets. A change that breaks opens with **Breaks.** An alpha says under its heading, in one line, that it is an alpha and what it promises. A version that gathered no file says that no surface changed. The page shows a text and the text makes nothing of the page: outside a code span in backticks, each character that opens a construct of Markdown is escaped, so that no text gives the page a heading, a link or the mark of a change that breaks.

**`CHANGELOG.md` is what the release entries give, and nobody edits it** (`CHANGE-003`). It is a generated file: `cargo xtask gen` writes it from the release entries, by the writer that the release uses. `cargo xtask verify` holds each release entry to its form and the committed file to what the release entries give, to the byte. With no release entry there is no `CHANGELOG.md`, and one that exists is a finding. A release entry that is a patch above the newest release before it that is no alpha holds no change that states `breaks = true`. With a release entry, the program's version is the newest one's, so that a release which stopped half-way is found. No link is read through: a symbolic link under `changes/` or `releases/`, or in place of `CHANGELOG.md`, is a finding.

**A release entry is history** (`CHANGE-004`). A pull request alters no release entry that its base holds and removes none. It adds one at most, the release entry of its own release, above every one that it leaves. Only that release entry answers for the waiting files that the pull request removes: each file whose name a change of it carries is gathered. And none waits beside it: a file that still waits where a release entry is added landed after the release was prepared, came in with a merge of `main`, and would ship in the release while its release entry and `CHANGELOG.md` leave it out; the release is then prepared again from the current `main`. Each change of that release entry is held as the waiting file that it gathers was (`CHANGE-001`), so that a change written into a release entry by hand says no more than a file could: its text has its form, and each surface that it names is a row of the table or, in a change of the kind `removed`, one that left the table or that an earlier release held.

## What holds this page

| Statement | Held by |
|---|---|
| the table of surfaces: its names, its files and its tiers | `tools/xtask/tests/verify/changelog/table.rs`, against `tools/xtask/surfaces.toml` |
| that every command has its row | `tools/xtask/tests/verify/changelog/table.rs`, against the commands that `crates/faces/cli/tests/it/goldens/json/tree.json` lists |
| that before a first release no change to a surface's file is judged against its base as a break | for a committed schema, `tools/xtask/tests/verify/gen/schemas/released.rs`; that the file under `changes/` then states `breaks = false`, no test: it is the rule for whoever writes one |
| that after it a format is held from the release that publishes it: no change to a committed schema whose format the newest release does not publish is judged as a break | `tools/xtask/tests/verify/gen/schemas/published.rs`, for the stage `schemas`, and `tools/xtask/tests/verify/gen/based.rs`, for `cargo xtask gen`: the newest release is the newest entry under `releases/`, and where its tag does not stand at a commit that holds the entry, as before its release is published, every schema is held; that the file under `changes/` then states `breaks = false`, no test: it is the rule for whoever writes one |
| that from the first release, an alpha among them, a change that a reader of the older version would misread raises a format's version | for a committed schema, `OUT-003` of `cargo xtask gen` and of the stage `schemas` of `cargo xtask verify`, against the base's where the newest release publishes its format (`crates/formats/src/output/tests/breaks.rs`), and, for the schemas of `ordy.toml`, of the stage alone (`crates/formats/src/output/tests/narrowed.rs`); for the output itself, `OUT-003` of the stage `released`, which judges every golden of the command line's tests, each `.json` file of its crate, against the schemas at the newest release's tag, read by the rule of what may grow that `breaks` holds a change to, judges against none a format that the tag does not publish, and finds a crate that holds no golden (`tools/xtask/tests/verify/gen/released.rs`, `crates/formats/src/output/tests/released.rs`) |
| the four keys of a change's file and the six kinds | `tools/xtask/tests/verify/changelog/table.rs`, for the page; the tests under `tools/xtask/src/changelog/form/tests/`, for the lint |
| the form of a change's file, and the surfaces that it may name | `CHANGE-001`: the tests under `tools/xtask/src/changelog/form/tests/`; for the changes of a release entry that a pull request adds, `tools/xtask/src/changelog/release/added/tests.rs` |
| what a pull request owes, and which file answers | `CHANGE-002`: the tests under `tools/xtask/src/changelog/owed/tests/`, and `tools/xtask/tests/verify/changelog/recorded.rs` for whole runs |
| that the table accounts for the folders that it names | `[surfaces]`: `tools/xtask/src/changelog/census/tests.rs`, and `tools/xtask/tests/verify/changelog/recorded.rs` for whole runs |
| the version that a release takes, an alpha's among them, what it gathers and what it writes, and what it refuses | the tests under `tools/xtask/src/changelog/release/`, and `tools/xtask/tests/verify/changelog/release/` for whole runs, a patch, a minor and an alpha among them, each with both lock files found in line |
| the form of `CHANGELOG.md`, that it is what the release entries give, and that no text gives it a construct of Markdown | `CHANGE-003`: `tools/xtask/src/changelog/release/page.rs` and `tools/xtask/src/changelog/release/held/tests.rs`, and `tools/xtask/tests/verify/changelog/release/` for whole runs |
| that a release entry is history | `CHANGE-004`: `tools/xtask/src/changelog/release/history/tests.rs`, and `tools/xtask/tests/verify/changelog/release/` for whole runs |
| that the hosts alone take the workspace's version, that every other crate states one `0.0.N`, and that the Python package states the program's version, in Python's spelling | `tools/xtask/tests/verify/changelog/release/numbers.rs`, over the manifests of the members that the root's manifest lists; `python/tests/test_version.py`, which reads the version from the workspace's manifest |
| that a release leaves a tree on which the whole `cargo xtask verify` passes | no stage: on a copy of the tree, a first release, a patch and a minor, or an alpha, a second alpha and the release they lead to, are each committed and followed by `cargo xtask verify --base` on the commit before, when the command or a test of the version changes |
| that `ordy --version` gives the version that the program's manifest states | `crates/hosts/ordy/tests/it/process.rs`, which reads the manifest as cargo gives it to the build: a version written out in the host that equals today's passes it until a release raises the manifest's |
| the cache's folder on each system | `crates/contexts/engine/infrastructure/cache-disk/tests/it/folder.rs`; its size, no test |
| the floor of each system | no test: each dry run of `.github/workflows/release.yml` holds every wheel to exactly the platform tags of its floor, and runs each wheel but the musl wheels, and each archive, on a runner of its system |
| how a release is published: by hand, from `main`, by one job in the environment `release`, one run at a time, which alone is granted an identity token and names the run's own token, with no stored secret read, each of its steps on its own condition and in its order, no status function but on the step that says how to finish, a release or an alpha alone, an alpha's GitHub release a pre-release and a release's not, from the commit that added its entry, with that entry as the command's line, what the release attaches kept before the upload, and `ordy-api` uploaded after `ordy` | `tools/xtask/tests/verify/ci/release/`: the workflow whole, and its allow-lists, against which each way to publish otherwise is planted; `attached.rs` runs the Python of the step that writes the entry's line, and the step that puts the schemas and the registry beside it, and holds that each is summed and attested, `added.rs` runs the step that refuses another commit, at an alpha and at a release, and `versions.rs` the steps that gather and that make the GitHub release, the latter also with a `gh` that fails at each of its two calls, and the one that says how to finish, with a stand-in `git` and `gh`, at a release, at an alpha and at four versions that are neither; that the environment waits for the owner's approval and admits `main` alone, no test: it is the repository's setting |
| what a reader of the output owes | section 10 of [`spec/output.md`](spec/output.md) |
| the example of a change's file | `tools/xtask/tests/verify/changelog/table.rs`, which holds it to the form |
| every other statement | no test: it is the rule for whoever makes a release |

## Not built yet

Parts of this page describe what the tools do not do yet:

- ordy holds two rules with no configuration, the default rules of 3.1 of [`spec/check.md`](spec/check.md), and the rules that a configuration declares ([`spec/documents.md`](spec/documents.md)), and `ordy check` reports their findings in its record; it narrows a run of a suite only with a fresh recording, or where nothing changed: `ordy impact` lists the tests that a change can reach. Of the documents that an adopter writes, it reads import-linter's contracts with `--compat`, and a configuration at the top, whose keys are a closed set, `impact`, the repository's policy of selection, among them: what this page says of declared rules, of an adopter's documents and keys and of the default selection binds from the release that brings each;
- no keyword of a schema states what a key left out of `ordy.toml` says, so that `OUT-003` passes over another default, which is a break: the column "Left out" of [`spec/documents.md`](spec/documents.md) states it for each key that may be left out but those of `impact`, and for those their meaning in 7.3 of [`spec/impact.md`](spec/impact.md), which the schema repeats; the tests that section 7 of the one page and section 9 of the other name hold it;
- no committed file states the class that a command exits with: the registry's data states the seven classes, and the tests and review hold which one a command gives;
- the Python package holds its version, the graph that it opens read-only and the questions that it answers, of [`spec/python.md`](spec/python.md), under the surface `import ordy`, and two plugins of pytest, the recorder of [`spec/recorder.md`](spec/recorder.md), the surface `ordy.recorder`, and the selection of [`spec/selection.md`](spec/selection.md), the surface `ordy.selection`, and grimp's graph of modules, the surface `ordy.grimp`; the package has no hook: what this page says of its hooks binds from the release that brings them;
- the program takes no `--preview`: no behaviour is in preview, and each of the nineteen surfaces that are, `import ordy`, `ordy.recorder`, `ordy.selection`, `ordy.grimp`, `ordy profile`, `ordy why`, `ordy reach`, `ordy dependents`, `ordy query`, `ordy impact`, `recording.v0`, `compatible.v0`, `ordy check`, `migration.v0`, `ordy rules migrate`, `frozen.v0`, `ordy rules freeze`, `draft.v0` and `ordy init`, is so as a whole;
- `recording.v0` alone is deprecated, by its change of the kind `deprecated`, and `ordy impact` alone writes a warning of removal: where it reads a recording of version 0, whatever its outcome, one note on standard error, which names 0.2.0, the release that removes the version; the published reader of `crates/formats` writes none, and gives the version that a recording states to its caller;
- ordy knows the keys of a configuration's top that section 3 of [`spec/documents.md`](spec/documents.md) lists, `format_version`, `decline`, `forbid`, `acyclic`, `units`, `templates`, `impact`, `exceptions`, `accept` and `roots`, and so no `required-version`;
- each format that ordy writes has one version, and no option offers another; the reader of a recording reads two, version 1 and version 0, and that of `ordy.toml` the same two, as one;
- only the outputs that the command line's tests hold as goldens are held to read under the newest release's schemas: an output that no golden holds is judged against none, and this page promises nothing of it;
- the Python package's tests run on one version of CPython, not on each that is supported;
- the command that prepares a release prepares no beta and no release candidate, and numbers no release from 1.0 on: it refuses a program at 1.0 or later;
- the workflow publishes no beta and no release candidate;
- no release is marked as yanked: nothing alters a release entry, and the mark will be the one alteration admitted.
