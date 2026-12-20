// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the committed workflow, whole, each under the name of
//! its step. The table of the steps (`table.rs`) names each, and the tests
//! hold the workflow's scripts equal to them, line for line.

/// The script of the step "Install the pinned Rust toolchain".
pub(super) const INSTALL_THE_PINNED_RUST_TOOLCHAIN: &str = r"set -euo pipefail
rustup toolchain install
";

/// The script of the step "Make every tracked file newer than the restored build".
pub(super) const MAKE_EVERY_TRACKED_FILE_NEWER_THAN_THE_RESTORED_BUILD: &str = r"set -euo pipefail
git ls-files -z | xargs -0 touch -h --
";

/// The script of the step "Ask the planner of the base".
pub(super) const ASK_THE_PLANNER_OF_THE_BASE: &str = r#"set -euo pipefail
answer="$RUNNER_TEMP/planner-of-the-base.txt"
: > "$answer"
if [ "$EVENT" = pull_request ]; then
  git worktree add --quiet --detach "$RUNNER_TEMP/base" "$BASE"
  cd "$RUNNER_TEMP/base"
  if ! rustup toolchain install; then
    echo "The base's toolchain could not be installed on the runner." > "$answer"
  elif cargo build --locked --quiet --package xtask --target-dir "$RUNNER_TEMP/base-target"; then
    "$RUNNER_TEMP/base-target/debug/xtask" plan --stage pr --base "$BASE" --head "$CHANGE" > "$answer" 2>&1 || true
  else
    echo "The base's tool did not build on the runner." > "$answer"
  fi
  cd "$GITHUB_WORKSPACE"
  git worktree remove --force "$RUNNER_TEMP/base"
fi
echo "The planner of the base answered:"
cat "$answer"
"#;

/// The script of the step "Plan what the run is due".
pub(super) const PLAN_WHAT_THE_RUN_IS_DUE: &str = r#"set -euo pipefail
cargo build --locked --quiet --package xtask
if [ "$EVENT" = pull_request ]; then
  mains=$(cat "$RUNNER_TEMP/planner-of-the-base.txt")
  target/debug/xtask plan --stage pr --base "$BASE" --main "$mains" --summary "$GITHUB_STEP_SUMMARY" | tee -a "$GITHUB_OUTPUT"
else
  target/debug/xtask plan --stage main | tee -a "$GITHUB_OUTPUT"
fi
"#;

/// The script of the step "Take the tool's SHA-256".
pub(super) const TAKE_THE_TOOL_S_SHA_256: &str = r#"set -euo pipefail
echo "sha256=$(sha256sum target/debug/xtask | cut -d' ' -f1)" >> "$GITHUB_OUTPUT"
"#;

/// The script of the step "Keep the tools outside the checkout".
pub(super) const KEEP_THE_TOOLS_OUTSIDE_THE_CHECKOUT: &str = r#"set -euo pipefail
mkdir -p "$RUNNER_TEMP/bin"
echo "$RUNNER_TEMP/bin" >> "$GITHUB_PATH"
"#;

/// The script of the step "Install each pinned tool from its release's archive".
pub(super) const INSTALL_EACH_PINNED_TOOL_FROM_ITS_RELEASE_S_ARCHIVE: &str = r#"set -euo pipefail
rows="$RUNNER_TEMP/archives.tsv"
cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "xtask") | .metadata.archives
      | to_entries | sort_by(.key)[]
      | [.key, .value.address, .value.sha256, .value.kind, (.value.programs | join(" "))]
      | @tsv' > "$rows"
test -s "$rows"
while IFS=$'\t' read -r -u 3 name address sha256 kind programs; do
  folder="$RUNNER_TEMP/tools/$name"
  archive="$folder.$kind"
  mkdir -p "$folder"
  curl --fail --silent --show-error --location --retry 3 --retry-all-errors --output "$archive" "$address"
  echo "$sha256  $archive" | sha256sum --check --strict --quiet
  case "$kind" in
    tar.gz) tar -xzf "$archive" -C "$folder" ;;
    zip) unzip -q "$archive" -d "$folder" ;;
    *)
      echo "::error::the archive of $name is of the kind $kind, and the workflow unpacks tar.gz and zip"
      exit 1
      ;;
  esac
  for program in $programs; do
    found=$(find "$folder" -type f -name "$program" | head -n 1)
    test -n "$found"
    install -m 0755 "$found" "$RUNNER_TEMP/bin/$program"
  done
  echo "installed $name: $programs"
done 3< "$rows"
"#;

/// The script of the step "Download what the lockfile names".
pub(super) const DOWNLOAD_WHAT_THE_LOCKFILE_NAMES: &str = r"set -euo pipefail
cargo fetch --locked
";

/// The script of the step "Hold every tool to its pin".
pub(super) const HOLD_EVERY_TOOL_TO_ITS_PIN: &str = r"set -euo pipefail
cargo xtask doctor
";

/// The script of the step "Install zsh, the second shell of the cases".
pub(super) const INSTALL_ZSH_THE_SECOND_SHELL_OF_THE_CASES: &str = r"set -euo pipefail
sudo apt-get update --quiet
sudo apt-get install --yes --no-install-recommends zsh=5.9-8ubuntu3
dpkg-query --show zsh
zsh --version
";

/// The script of the step "Install the Pythons that the member's tests run as children".
pub(super) const INSTALL_THE_PYTHONS_THAT_THE_MEMBER_S_TESTS_RUN_AS_CHILDREN: &str = r"set -euo pipefail
uv python install 3.11 3.15
";

/// The script of the step "Judge every stage, a change against its base".
pub(super) const JUDGE_EVERY_STAGE_A_CHANGE_AGAINST_ITS_BASE: &str = r#"set -euo pipefail
cargo xtask verify --all --base "$AGAINST"
"#;

/// The script of the step "Clear what the stages wrote".
pub(super) const CLEAR_WHAT_THE_STAGES_WROTE: &str = r"set -euo pipefail
if [ -d target/xtask ]; then
  find target/xtask -mindepth 1 -maxdepth 1 ! -name maturin ! -name program -exec rm -rf -- {} +
fi
rm -rf target/nextest target/doc target/tmp
";

/// The script of the step "Clean the workspace's crates from the build".
pub(super) const CLEAN_THE_WORKSPACE_S_CRATES_FROM_THE_BUILD: &str = r"set -euo pipefail
cargo clean --locked --workspace
cargo clean --locked --workspace --target-dir target/xtask/program
";

/// The script of the step "List the tests that the runner runs at the base".
pub(super) const LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_AT_THE_BASE: &str = r#"set -euo pipefail
git worktree add --quiet --detach "$RUNNER_TEMP/base" "$AGAINST"
if [ -d target ]; then
  mkdir "$RUNNER_TEMP/base-target"
  find target -mindepth 1 -maxdepth 1 ! -name tmp -exec cp -a -t "$RUNNER_TEMP/base-target" -- {} +
fi
cd "$RUNNER_TEMP/base"
rustup toolchain install
cargo nextest list --workspace --locked --profile verify \
  --tool-config-file "xtask:$PWD/tools/xtask/nextest.toml" --user-config-file none \
  --config profile.test.package.ordy-model.opt-level=0 \
  --config profile.test.package.ordy-declarations.opt-level=0 \
  --config profile.test.package.ordy-graph.opt-level=0 \
  --config profile.test.package.ordy-rules.opt-level=0 \
  --target-dir "$RUNNER_TEMP/base-target" --message-format json > "$RUNNER_TEMP/before.json"
"#;

/// The script of the step "List the tests that the runner runs in the change".
pub(super) const LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_IN_THE_CHANGE: &str = r#"set -euo pipefail
cargo nextest list --workspace --locked --profile verify \
  --tool-config-file "xtask:$PWD/tools/xtask/nextest.toml" --user-config-file none \
  --config profile.test.package.ordy-model.opt-level=0 \
  --config profile.test.package.ordy-declarations.opt-level=0 \
  --config profile.test.package.ordy-graph.opt-level=0 \
  --config profile.test.package.ordy-rules.opt-level=0 \
  --message-format json > "$RUNNER_TEMP/after.json"
"#;

/// The script of the step "Hold every test that the base runs".
pub(super) const HOLD_EVERY_TEST_THAT_THE_BASE_RUNS: &str = r#"set -euo pipefail
cargo xtask listed --base "$AGAINST" --base-tree "$RUNNER_TEMP/base" \
  --before "$RUNNER_TEMP/before.json" --after "$RUNNER_TEMP/after.json"
"#;

/// The script of the step "Take the scanner from the base's table".
pub(super) const TAKE_THE_SCANNER_FROM_THE_BASE_S_TABLE: &str = r#"set -euo pipefail
if [ "$EVENT" = pull_request ]; then
  from="$BASE"
else
  from="$BEFORE"
fi
if ! git rev-parse --verify --quiet --end-of-options "$from^{commit}" > /dev/null; then
  echo "::error title=scan::git knows no commit '$from' to scan from, so nothing was scanned: a scan of nothing is never clean"
  exit 1
fi
mkdir -p "$RUNNER_TEMP/scan/bin" "$RUNNER_TEMP/scan/none" "$RUNNER_TEMP/scan/unpacked"
echo "$from" > "$RUNNER_TEMP/scan/from"
git worktree add --quiet --detach "$RUNNER_TEMP/scan/base" "$from"
cd "$RUNNER_TEMP/scan/base"
rustup toolchain install
row() {
  cargo metadata --no-deps --format-version 1 --locked "$@" \
    | jq -r '.packages[] | select(.name == "xtask") | .metadata.archives.gitleaks // empty
        | [.address, .sha256, .kind] | @tsv'
}
found=$(row --manifest-path "$RUNNER_TEMP/scan/base/Cargo.toml")
if [ -z "$found" ]; then
  echo "::error title=scan::the table of archives of the base, the commit $from, holds no row for the scanner, so nothing was scanned and nothing of the change was run: the base is older than the scanner's row. Bring the branch that the change is to merge into up to main, whose table holds the row"
  exit 1
fi
echo "$found" > "$RUNNER_TEMP/scan/row"
IFS=$'\t' read -r address sha256 kind <<< "$found"
archive="$RUNNER_TEMP/scan/scanner.$kind"
curl --fail --silent --show-error --location --retry 3 --retry-all-errors --output "$archive" "$address"
echo "$sha256  $archive" | sha256sum --check --strict --quiet
case "$kind" in
  tar.gz) tar -xzf "$archive" -C "$RUNNER_TEMP/scan/unpacked" ;;
  zip) unzip -q "$archive" -d "$RUNNER_TEMP/scan/unpacked" ;;
  *)
    echo "::error title=scan::the archive of the scanner is of the kind $kind, and the workflow unpacks tar.gz and zip"
    exit 1
    ;;
esac
program=$(find "$RUNNER_TEMP/scan/unpacked" -type f -name gitleaks | head -n 1)
test -n "$program"
install -m 0755 "$program" "$RUNNER_TEMP/scan/bin/gitleaks"
"#;

/// The script of the step "Hold the scanner to its canary".
pub(super) const HOLD_THE_SCANNER_TO_ITS_CANARY: &str = r#"set -euo pipefail
cat > "$RUNNER_TEMP/scan/rules.toml" <<'RULES'
[extend]
useDefault = true

[[rules]]
id = "private-key-opening-line"
description = "The line that opens a private key in the PEM form."
regex = '''(?i)-----BEGIN[ A-Z0-9_-]{0,100}PRIVATE KEY(?: BLOCK)?-----'''
keywords = ["-----begin"]
RULES
git init --quiet "$RUNNER_TEMP/scan/canary"
cd "$RUNNER_TEMP/scan/canary"
opening="$(printf '%s%s%s' '-----BEGIN ' 'PRIVATE' ' KEY-----')"
closing="$(printf '%s%s%s' '-----END ' 'PRIVATE' ' KEY-----')"
printf 'token.txt binary\n' > .gitattributes
{ echo "$opening"; seq 1 10; echo 'a placeholder'; echo "$closing"; } > key.txt
{ echo "$opening"; echo 'a placeholder'; echo "$closing"; } > under.txt
git add .gitattributes key.txt under.txt
git -c user.name=canary -c user.email=canary@example.invalid commit --quiet --message base
{ echo "$opening"; seq 1 10; printf 'a made-up body %064d\n' 0; echo "$closing"; } > key.txt
printf '%s%s\n' 'ghp_' 'x7Kq2mVn9Rt4Lw8Zb3Yc6Jd1Hf5Ga0Se2Pu9' > token.txt
seq -f 'row %04.0f of the canary, which holds nothing that a scanner finds' 1 1819 > rows.txt
for _ in $(seq 1 200); do
  printf '%s%s\n' 'ghp_' 'x7Kq2mVn9Rt4Lw8Zb3Yc6Jd1Hf5Ga0Se2Pu9'
done >> rows.txt
{ echo "$opening"; seq -f 'a made-up body %064.0f' 1 90; echo "$closing"; } > under.txt
git add key.txt rows.txt token.txt under.txt
git -c user.name=canary -c user.email=canary@example.invalid commit --quiet --message canary
git log -p --text -m --unified=2147483647 --end-of-options HEAD~1..HEAD > "$RUNNER_TEMP/scan/canary.stream"
LC_ALL=C sed G "$RUNNER_TEMP/scan/canary.stream" > "$RUNNER_TEMP/scan/canary.handed"
handed=$(( $(wc -c < "$RUNNER_TEMP/scan/canary.handed") ))
plain=$(( $(wc -c < "$RUNNER_TEMP/scan/canary.stream") ))
if [ "$handed" != "$(( plain + $(wc -l < "$RUNNER_TEMP/scan/canary.stream") ))" ]; then
  echo "::error title=scan::the canary's stream was not handed whole: with an empty line after each of its lines it does not hold $handed bytes"
  exit 1
fi
cd "$RUNNER_TEMP/scan/none"
scanner() {
  "$RUNNER_TEMP/scan/bin/gitleaks" stdin --config "$RUNNER_TEMP/scan/rules.toml" \
    --gitleaks-ignore-path "$RUNNER_TEMP/scan/none" --ignore-gitleaks-allow \
    --no-banner --no-color --redact --exit-code 7 \
    --report-format json --report-path "$2" < "$1" 2> "$3"
}
ended=0
scanner "$RUNNER_TEMP/scan/canary.handed" "$RUNNER_TEMP/scan/canary.json" "$RUNNER_TEMP/scan/canary.said" || ended=$?
ended_plain=0
scanner "$RUNNER_TEMP/scan/canary.stream" "$RUNNER_TEMP/scan/canary.plain.json" "$RUNNER_TEMP/scan/canary.plain.said" || ended_plain=$?
cat "$RUNNER_TEMP/scan/canary.said" "$RUNNER_TEMP/scan/canary.plain.said"
if ! grep -q "scanned ~$handed bytes " "$RUNNER_TEMP/scan/canary.said" || ! grep -q "scanned ~$plain bytes " "$RUNNER_TEMP/scan/canary.plain.said"; then
  echo "::error title=scan::the scanner did not say that it read the $handed bytes of the canary's stream with the empty lines, and the $plain bytes of that stream plain: a stream that is cut short is not scanned"
  exit 1
fi
found=$(jq -r '([.[].RuleID] | unique | join(" ")) + ", the token " + ([.[] | select(.RuleID == "github-pat")] | length | tostring) + " times"' "$RUNNER_TEMP/scan/canary.json" || true)
if [ "$ended" != 7 ] || [ "$found" != "github-pat private-key private-key-opening-line, the token 201 times" ]; then
  echo "::error title=scan::handed the canary's stream with the empty lines, the scanner ended $ended and reported '$found'; finding it is 7 with three rules, github-pat for the token, private-key for the key whose opening line stands ten lines above its body, and private-key-opening-line for a key's opening line, and the token 201 times, once in a file that git calls binary and once on each of the 200 lines that lie across byte 125,000 of the stream: a clean scan would say nothing"
  exit 1
fi
keys=$(jq -r '[.[] | select(.RuleID == "private-key")] | length' "$RUNNER_TEMP/scan/canary.plain.json" || true)
if [ "$ended_plain" != 7 ] || [ "$keys" != 2 ]; then
  echo "::error title=scan::handed the canary's stream plain, the scanner ended $ended_plain and reported its rule private-key $keys times; finding it is 7 with that rule twice, for the key whose opening line stands ten lines above its body and for the key of 92 lines at the stream's end, which the stream with the empty lines reaches the scanner in pieces too short to hold: a clean scan would say nothing"
  exit 1
fi
tokens=$(jq -r '[.[] | select(.RuleID == "github-pat")] | length' "$RUNNER_TEMP/scan/canary.json" || true)
tokens_plain=$(jq -r '[.[] | select(.RuleID == "github-pat")] | length' "$RUNNER_TEMP/scan/canary.plain.json" || true)
if ! [ "$tokens_plain" -lt "$tokens" ]; then
  echo "::error title=scan::the canary's run of token lines no longer lies across the end of one of the scanner's pieces: handed the stream with the empty lines the scanner found the token $tokens times, and handed it plain $tokens_plain times, where it must find it fewer times. A canary that the plain scan finds whole does not tell a stream handed with the empty lines from one handed plain. Move the run, by the number of rows above it, until the plain scan loses a token of it"
  exit 1
fi
echo "The canary's run of token lines lies across the end of one of the scanner's pieces: handed the stream with the empty lines the scanner found the token $tokens times, and handed it plain $tokens_plain times."
"#;

/// The script of the step "Scan the commits that the run judges".
pub(super) const SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES: &str = r#"set -euo pipefail
from=$(cat "$RUNNER_TEMP/scan/from")
if [ "$(git rev-list --count --end-of-options "$from..$CHANGE")" = 0 ]; then
  echo "::error title=scan::no commit lies between $from and $CHANGE, so nothing was scanned: a scan of nothing is never clean"
  exit 1
fi
git log -p --text -m --unified=2147483647 --end-of-options "$from..$CHANGE" > "$RUNNER_TEMP/scan/stream"
LC_ALL=C sed G "$RUNNER_TEMP/scan/stream" > "$RUNNER_TEMP/scan/stream.handed"
handed=$(( $(wc -c < "$RUNNER_TEMP/scan/stream.handed") ))
plain=$(( $(wc -c < "$RUNNER_TEMP/scan/stream") ))
if [ "$handed" != "$(( plain + $(wc -l < "$RUNNER_TEMP/scan/stream") ))" ]; then
  echo "::error title=scan::the stream was not handed whole: with an empty line after each of its lines it does not hold $handed bytes"
  exit 1
fi
cd "$RUNNER_TEMP/scan/none"
scanner() {
  "$RUNNER_TEMP/scan/bin/gitleaks" stdin --config "$RUNNER_TEMP/scan/rules.toml" \
    --gitleaks-ignore-path "$RUNNER_TEMP/scan/none" --ignore-gitleaks-allow \
    --no-banner --no-color --redact --exit-code 7 \
    --report-format json --report-path "$2" < "$1" 2> "$3"
}
ended=0
scanner "$RUNNER_TEMP/scan/stream.handed" "$RUNNER_TEMP/scan/found.json" "$RUNNER_TEMP/scan/said" || ended=$?
ended_plain=0
scanner "$RUNNER_TEMP/scan/stream" "$RUNNER_TEMP/scan/found.plain.json" "$RUNNER_TEMP/scan/said.plain" || ended_plain=$?
cat "$RUNNER_TEMP/scan/said" "$RUNNER_TEMP/scan/said.plain"
if ! grep -q "scanned ~$handed bytes " "$RUNNER_TEMP/scan/said" || ! grep -q "scanned ~$plain bytes " "$RUNNER_TEMP/scan/said.plain"; then
  echo "::error title=scan::the scanner did not say that it read the $handed bytes of the stream with the empty lines, and the $plain bytes of the stream plain: a stream that is cut short is not scanned"
  exit 1
fi
for end in "$ended" "$ended_plain"; do
  if [ "$end" != 0 ] && [ "$end" != 7 ]; then
    echo "::error title=scan::a scan ended $end, which is neither clean nor a match: the scanner failed, so nothing was scanned"
    exit 1
  fi
done
LC_ALL=C tr -c '\11\12\40-\176' '?' < "$RUNNER_TEMP/scan/stream" > "$RUNNER_TEMP/scan/stream.txt"
long=$(LC_ALL=C awk 'length($0) > 25000 { count++ } END { print count + 0 }' "$RUNNER_TEMP/scan/stream.txt")
if [ "$ended" = 7 ] || [ "$ended_plain" = 7 ] || [ "$long" != 0 ]; then
  asked=(--stream "$RUNNER_TEMP/scan/stream.txt" --summary "$GITHUB_STEP_SUMMARY")
  if [ "$ended" = 7 ]; then
    asked+=(--report "$RUNNER_TEMP/scan/found.json")
  fi
  if [ "$ended_plain" = 7 ]; then
    asked+=(--plain "$RUNNER_TEMP/scan/found.plain.json")
  fi
  cd "$RUNNER_TEMP/scan/base"
  if ! cargo build --locked --quiet --package xtask --target-dir "$RUNNER_TEMP/scan/base-target"; then
    echo "::error title=scan::the tool of the base did not build on the runner, and only that tool may say that the change adds no match that the scanner found, and which files hold a line longer than 25,000 bytes: the scans ended $ended and $ended_plain, where 7 is a match, and the stream holds $long such line(s), so the run is red"
    exit 1
  fi
  if ! "$RUNNER_TEMP/scan/base-target/debug/xtask" scanned "${asked[@]}"; then
    echo "::error title=scan::the tool of the base did not end clean, so the run is red: the scans ended $ended and $ended_plain, where 7 is a match, and the stream holds $long line(s) longer than 25,000 bytes; what that tool said is above, and a base whose tool knows no command scanned says so there"
    exit 1
  fi
fi
"#;

/// The script of the step "Hold a scanner that the change brings to the same canary".
pub(super) const HOLD_A_SCANNER_THAT_THE_CHANGE_BRINGS_TO_THE_SAME_CANARY: &str = r#"set -euo pipefail
cd "$RUNNER_TEMP/scan/base"
row() {
  cargo metadata --no-deps --format-version 1 --locked "$@" \
    | jq -r '.packages[] | select(.name == "xtask") | .metadata.archives.gitleaks // empty
        | [.address, .sha256, .kind] | @tsv'
}
brought=$(row --manifest-path "$GITHUB_WORKSPACE/Cargo.toml")
if [ -z "$brought" ]; then
  echo "::error title=scan::the change's table of archives holds no row for the scanner: once it is on main, no run could take a scanner"
  exit 1
fi
if [ "$brought" = "$(cat "$RUNNER_TEMP/scan/row")" ]; then
  echo "The change's row for the scanner is the base's, and that scanner met the canary above."
  exit 0
fi
IFS=$'\t' read -r address sha256 kind <<< "$brought"
mkdir -p "$RUNNER_TEMP/scan/brought/bin" "$RUNNER_TEMP/scan/brought/unpacked"
archive="$RUNNER_TEMP/scan/brought/scanner.$kind"
curl --fail --silent --show-error --location --retry 3 --retry-all-errors --output "$archive" "$address"
echo "$sha256  $archive" | sha256sum --check --strict --quiet
case "$kind" in
  tar.gz) tar -xzf "$archive" -C "$RUNNER_TEMP/scan/brought/unpacked" ;;
  zip) unzip -q "$archive" -d "$RUNNER_TEMP/scan/brought/unpacked" ;;
  *)
    echo "::error title=scan::the archive of the scanner that the change brings is of the kind $kind, and the workflow unpacks tar.gz and zip"
    exit 1
    ;;
esac
program=$(find "$RUNNER_TEMP/scan/brought/unpacked" -type f -name gitleaks | head -n 1)
test -n "$program"
install -m 0755 "$program" "$RUNNER_TEMP/scan/brought/bin/gitleaks"
cd "$RUNNER_TEMP/scan/none"
scanner() {
  "$RUNNER_TEMP/scan/brought/bin/gitleaks" stdin --config "$RUNNER_TEMP/scan/rules.toml" \
    --gitleaks-ignore-path "$RUNNER_TEMP/scan/none" --ignore-gitleaks-allow \
    --no-banner --no-color --redact --exit-code 7 \
    --report-format json --report-path "$2" < "$1" 2> "$3"
}
ended=0
scanner "$RUNNER_TEMP/scan/canary.handed" "$RUNNER_TEMP/scan/brought/canary.json" "$RUNNER_TEMP/scan/brought/canary.said" || ended=$?
ended_plain=0
scanner "$RUNNER_TEMP/scan/canary.stream" "$RUNNER_TEMP/scan/brought/canary.plain.json" "$RUNNER_TEMP/scan/brought/canary.plain.said" || ended_plain=$?
cat "$RUNNER_TEMP/scan/brought/canary.said" "$RUNNER_TEMP/scan/brought/canary.plain.said"
handed=$(( $(wc -c < "$RUNNER_TEMP/scan/canary.handed") ))
plain=$(( $(wc -c < "$RUNNER_TEMP/scan/canary.stream") ))
if ! grep -q "scanned ~$handed bytes " "$RUNNER_TEMP/scan/brought/canary.said" || ! grep -q "scanned ~$plain bytes " "$RUNNER_TEMP/scan/brought/canary.plain.said"; then
  echo "::error title=scan::the scanner that the change brings did not say that it read the $handed bytes of the canary's stream with the empty lines, and the $plain bytes of that stream plain: on main, every run would be red at its canary"
  exit 1
fi
found=$(jq -r '([.[].RuleID] | unique | join(" ")) + ", the token " + ([.[] | select(.RuleID == "github-pat")] | length | tostring) + " times"' "$RUNNER_TEMP/scan/brought/canary.json" || true)
keys=$(jq -r '[.[] | select(.RuleID == "private-key")] | length' "$RUNNER_TEMP/scan/brought/canary.plain.json" || true)
if [ "$ended" != 7 ] || [ "$found" != "github-pat private-key private-key-opening-line, the token 201 times" ] || [ "$ended_plain" != 7 ] || [ "$keys" != 2 ]; then
  echo "::error title=scan::the scanner that the change brings ended $ended on the canary's stream with the empty lines and reported '$found', and ended $ended_plain on that stream plain and reported its rule private-key $keys times; finding the canary is 7 with three rules, github-pat, private-key and private-key-opening-line, and the token 201 times, and 7 with the rule private-key twice: on main, every run would be red at its canary"
  exit 1
fi
tokens=$(jq -r '[.[] | select(.RuleID == "github-pat")] | length' "$RUNNER_TEMP/scan/brought/canary.json" || true)
tokens_plain=$(jq -r '[.[] | select(.RuleID == "github-pat")] | length' "$RUNNER_TEMP/scan/brought/canary.plain.json" || true)
if ! [ "$tokens_plain" -lt "$tokens" ]; then
  echo "::error title=scan::the canary's run of token lines does not lie across the end of one of the pieces of the scanner that the change brings: handed the stream with the empty lines that scanner found the token $tokens times, and handed it plain $tokens_plain times, where it must find it fewer times. The canary covers none of that scanner's cuts, so on main it would not tell a stream handed with the empty lines from one handed plain. Move the canary's run in this same change, by the number of rows above it, until that scanner's plain scan loses a token of it"
  exit 1
fi
echo "The canary's run of token lines lies across the end of one of the pieces of the scanner that the change brings: handed the stream with the empty lines it found the token $tokens times, and handed it plain $tokens_plain times."
"#;

/// The script of the step "The plan answered".
pub(super) const THE_PLAN_ANSWERED: &str = r#"set -euo pipefail
if [ "$PLAN" != success ]; then
  echo "::error title=ci-ok::the job plan ended ${PLAN:-with nothing}: with no plan nothing is known to be due, so nothing has passed"
  exit 1
fi
"#;

/// The script of the step "Check the tool against the hash that plan took".
pub(super) const CHECK_THE_TOOL_AGAINST_THE_HASH_THAT_PLAN_TOOK: &str = r#"set -euo pipefail
found=$(find "$RUNNER_TEMP/fetched" -type f -name xtask)
test "$(printf '%s\n' "$found" | grep -c .)" = 1
echo "$SHA256  $found" | sha256sum --check --strict --quiet
install -m 0755 "$found" "$RUNNER_TEMP/judge"
"#;

/// The script of the step "Read this attempt's jobs".
pub(super) const READ_THIS_ATTEMPT_S_JOBS: &str = r#"set -euo pipefail
gh api --paginate \
  "repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/attempts/$GITHUB_RUN_ATTEMPT/jobs?per_page=100" \
  --jq '.jobs[] | {name, conclusion}' | jq --slurp '{jobs: .}' > "$RUNNER_TEMP/jobs.json"
"#;

/// The script of the step "Judge the run".
pub(super) const JUDGE_THE_RUN: &str = r#"set -euo pipefail
"$RUNNER_TEMP/judge" verdict --due "$DUE" --jobs "$RUNNER_TEMP/jobs.json"
"#;
