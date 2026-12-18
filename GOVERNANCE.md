# Governance

ordy has one maintainer today. This file says who decides what, so that you know how a change is reviewed here before you send one.

## What the maintainer approves

- **Each release.**
- **The versioning of the published formats:** what a version number promises, and when a format's own version changes. [`docs/versioning.md`](docs/versioning.md) states the policy.
- **The text of each rule that a model is asked of a change,** before it is measured, as [`.agents/skills/semantic/SKILL.md`](.agents/skills/semantic/SKILL.md) says.
- **The review standard, [`REVIEW.md`](REVIEW.md).**
- **Making the repository public,** with what the last section switches on.

Each is the maintainer's word, given as a decision; none is an approval on GitHub, which no rule asks.

## What waits for one whole read and a read of its head

- **Every change to the files that judge a change:** the workflows under `.github/workflows/`, the tool in `tools/xtask/`, whose manifest holds the table of the archives that CI installs its tools from, the hooks' shim under `.claude/hooks/` and their table `.claude/settings.json`, the map `crates/map.toml`, the dependencies' policy `deny.toml`, the lint, build and dependency settings (`clippy.toml`, `rust-toolchain.toml`, `.cargo/config.toml` and `[workspace.lints]` in the root `Cargo.toml`), and the rules that a model is asked of a change, with their labelled cases (`perch.yaml` and `.perch/rules/`). So are each settings file wherever its program reads it, a pattern that opens with two stars and a slash being that name in any folder: the Rust programs' (`**/clippy.toml`, `**/.clippy.toml`, `**/rustfmt.toml`, `**/.rustfmt.toml`, `**/rust-toolchain.toml`, `**/rust-toolchain`, `**/.cargo/config.toml` and `**/.cargo/config`), the Python member's, with `python/pyproject.toml` whole (`**/pyproject.toml`, `**/ruff.toml`, `**/.ruff.toml`, `**/pyrightconfig.json`, `**/pytest.toml`, `**/.pytest.toml`, `**/pytest.ini`, `**/.pytest.ini`, `**/tox.ini`, `**/setup.cfg` and `**/.importlinter`), the test runner's (`.config/nextest.toml` and `tools/xtask/nextest.toml`) and the coding harness's (`**/.claude/settings.json`, `**/.claude/settings.local.json` and `**/.mcp.json`); the expectation of the rules of the main branch (`.github/rules.toml`), the file of code owners by its name in any folder, which takes in each place that GitHub reads one (`**/CODEOWNERS`), the file of git's attributes by its name in any folder, since it decides which bytes every check reads (`**/.gitattributes`), and this page (`GOVERNANCE.md`). A pull request runs its own version of these, so a change to one can pass itself, and a green `ci-ok` is not enough for it: it waits for one whole read by an agent that did not write it, a `first`, and for no person's approval; its last record line names the head that lands, so that each round of fixes or merge of `main` after the whole read gets a `follow-up` of its own, made as `REVIEW.md` says. A second whole read, a `second` by a reviewer that read none of the change before, follows only a High finding on a real repository. Until the tool is complete, a change to `tools/xtask/` merges as any other does, since those changes are what build it, save the test runner's settings that it holds; a change to a workflow already waits for those reads. `cargo xtask land` lands a change to one of these only once its description's `## Review` holds a `first` or a `second` and a last record line of the head that lands, each of a commit of the pull request, in the form that [`REVIEW.md`](REVIEW.md) gives; it cannot tell who wrote a line, so the record is trusted as the project's own agents write it. The file of code owners, [`.github/CODEOWNERS`](.github/CODEOWNERS), names the maintainer as the owner of each of these, and a test of the tool holds it to the list that `cargo xtask land` reads; no rule asks the code owners' review.

## What merges without a person

Everything else that the project's own agents wrote and reviewed. Such a change merges once `ci-ok` is green and its review, held to [`REVIEW.md`](REVIEW.md), has left its record. Every round of fixes is read before the change merges, by the reviewer that [`REVIEW.md`](REVIEW.md) asks of a `follow-up`; the record names no reviewer, so nothing holds that: it is trusted as the project's own agents write it. A pull request from anyone else is read by the maintainer before it merges: `cargo xtask land` lands only one that the project's bot or the maintainer opened.

The maintainer stops any change by a review that asks for changes. While the latest of the maintainer's reviews of a pull request that approve or ask for changes, at any head, asks for changes, `cargo xtask land` lands nothing of it: the stop lasts until the maintainer approves the pull request or dismisses the request, and a comment lifts none. `land` cannot tell who dismissed a review, so the stop is the maintainer's to lift, and an agent never dismisses a review. A draft holds any change too. GitHub lets no author ask for changes on their own pull request, so on one that the maintainer opened, a draft is the stop. `land` cannot tell who made a draft either: a draft that the maintainer made is the maintainer's to mark ready, and an agent marks ready only a draft that it made itself. `land` reads the maintainer's login from the file of code owners at `main`'s tip.

`ci-ok` has no bypass. When it cannot pass for a reason that no pull request can mend (the service does not report it, or the check itself cannot run), the maintainer alone merges the mend, by switching the rule that requires the check off in the declaration of this repository's rules for that one merge and on again after it; the pull request says that it was merged so and why, and the next run on `main` must be green.

Agents write most changes. [`CONTRIBUTING.md`](CONTRIBUTING.md) says what is asked of a change, whoever writes it.

## What is switched on when the repository is public

The repository is private while it is built. On the day it is made public, each of these is switched on, by the one named:

- **GitHub's own secret scanning, with push protection:** the maintainer, as a setting of the repository. The job `scan` of the workflow looks for a secret in every change before that day and after it.
- **Private reporting of vulnerabilities,** which [`SECURITY.md`](SECURITY.md) sends a reporter to: the maintainer, as a setting of the repository.
- **The reviewers of the `release` environment:** the maintainer, who is its one reviewer, as a setting of the repository.
- **Attestations of what a release builds:** a pull request to the release workflow, which waits for the reads of every change to a workflow.
- **Code scanning, for Rust, Python and the workflows:** the maintainer, as a setting of the repository.
- **The Scorecard:** a pull request that adds its workflow, which waits for the reads of every change to a workflow.
- **macOS and Windows in what a pull request owes:** a pull request that adds their jobs to the workflow and to the plan's table, which waits for the reads of every change to a workflow. Until it merges, a change is judged on Linux alone.
