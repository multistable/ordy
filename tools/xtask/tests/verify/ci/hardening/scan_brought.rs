// SPDX-License-Identifier: MIT OR Apache-2.0
//! The last step of the job `scan`, as the tables of the workflow's steps
//! and scripts hold it: a scanner that the change brings is held to the
//! canary that the base's scanner met, once the change is judged.

use super::scan::{CANARY, LAST, TAKE, lines, script};
use crate::ci::table::STEPS;

/// The script of the job's last step, whole.
const HELD: &str = r#"set -euo pipefail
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

/// A scanner that the change brings is held to the same canary, in the
/// job's last step.
///
/// Scenario: the steps of the job `scan`, as the table of the workflow's
/// steps holds them, and the script of the last of them, whole.
///
/// Expected behavior:
/// - the step stands last in the job, after the step that scans the
///   commits, and states no condition and no environment of its own: it
///   runs when every step above it has passed;
/// - its script is exactly the text above. It reads the change's row for
///   the scanner, with the base's toolchain, from the base's worktree; a
///   change with no row is red; where the row is the base's, which the
///   first step kept, it ends there, green; otherwise it installs that row's
///   archive, held to the row's SHA-256, to a folder of its own, and holds
///   the program to the canary's stream both ways, as the canary's step
///   handed it: red unless the program says each time that it read every
///   byte that it was handed, ends 7 on the stream with the empty lines
///   and reports the three rules, with the token 201 times, and ends 7 on
///   the plain stream and reports the scanner's own rule of a key twice;
///   and red unless that program's plain scan finds the token fewer times
///   than its scan with the empty lines, which `scan_canary.rs` holds;
/// - the function that reads a row is the first step's, line for line;
/// - the function that starts the scanner that the change brings, and its
///   first scan, are the canary's, word for word, but for the program's
///   folder and the folder of its report and of what it says: the same
///   configuration, the same file on its standard input, the same empty
///   folder;
/// - the script adds no folder to the path, and starts the program by its
///   whole path alone.
#[test]
fn a_scanner_that_the_change_brings_is_held_to_the_same_canary_in_the_job_s_last_step() {
    let steps: Vec<_> = STEPS.iter().filter(|step| step.job == "scan").collect();
    let last = script(LAST);
    let row = |script: &'static str| {
        script
            .split_once("row() {\n")
            .and_then(|(_, after)| after.split_once("}\n"))
            .map_or("", |(body, _)| body)
    };
    let brought: Vec<String> = lines(last, "cd \"$RUNNER_TEMP/scan/none\"")
        .iter()
        .map(|line| line.replace("scan/brought/", "scan/"))
        .collect();

    assert_eq!(
        steps.last().map(|step| (step.name, step.keys.len())),
        Some((LAST, 0))
    );
    assert_eq!(last, HELD);
    assert_eq!(row(last), row(script(TAKE)));
    assert_eq!(row(last).matches("cargo metadata").count(), 1);
    assert_eq!(
        brought,
        lines(script(CANARY), "cd \"$RUNNER_TEMP/scan/none\"")
    );
    assert_eq!(last.matches("GITHUB_PATH").count(), 0);
    assert_eq!(last.matches("/gitleaks").count(), 2);
    assert_eq!(
        last.matches("\"$RUNNER_TEMP/scan/brought/bin/gitleaks\"")
            .count(),
        2
    );
}
