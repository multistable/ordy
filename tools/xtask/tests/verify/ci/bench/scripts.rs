// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the committed workflow of the benchmark, whole, each
//! under the name of its step. The table of the steps (`table.rs`) names
//! each, and the tests hold the workflow's scripts equal to them, line for
//! line.

/// The script of the step "Install the pinned Rust toolchain".
pub(super) const INSTALL_THE_PINNED_RUST_TOOLCHAIN: &str = r"set -euo pipefail
rustup toolchain install
";

/// The script of the step "Install uv from its release's archive".
pub(super) const INSTALL_UV_FROM_ITS_RELEASE_S_ARCHIVE: &str = r#"set -euo pipefail
row=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "xtask") | .metadata.archives.uv
      | [.address, .sha256, .kind] | @tsv')
IFS=$'\t' read -r address sha256 kind <<< "$row"
test "$kind" = tar.gz
mkdir -p "$RUNNER_TEMP/uv" "$RUNNER_TEMP/bin"
curl --fail --silent --show-error --location --retry 3 --output "$RUNNER_TEMP/uv.tar.gz" "$address"
echo "$sha256  $RUNNER_TEMP/uv.tar.gz" | sha256sum --check --strict --quiet
tar -xzf "$RUNNER_TEMP/uv.tar.gz" -C "$RUNNER_TEMP/uv"
install -m 0755 "$(find "$RUNNER_TEMP/uv" -type f -name uv | head -n 1)" "$RUNNER_TEMP/bin/uv"
"#;

/// The script of the step that installs Python 3.15.2 and copies its
/// standard library.
pub(super) const INSTALL_CPYTHON_3_15_2_AND_COPY_ITS_STANDARD_LIBRARY: &str = r#"set -euo pipefail
UV_PYTHON_INSTALL_DIR="$RUNNER_TEMP/python" "$RUNNER_TEMP/bin/uv" python install 3.15.2
python=$(UV_PYTHON_INSTALL_DIR="$RUNNER_TEMP/python" "$RUNNER_TEMP/bin/uv" python find 3.15.2)
stdlib=$("$python" -I -c 'import sysconfig; print(sysconfig.get_path("stdlib"))')
cp -R "$stdlib" "$RUNNER_TEMP/stdlib"
rm -rf "$RUNNER_TEMP/stdlib/site-packages"
echo "$python" > "$RUNNER_TEMP/python.txt"
"#;

/// The script of the step "Build the benchmark".
pub(super) const BUILD_THE_BENCHMARK: &str = r"set -euo pipefail
cargo bench --locked --package ordy-parse-ruff --bench parse --no-run
";

/// The script of the step "Run the benchmark".
pub(super) const RUN_THE_BENCHMARK: &str = r#"set -euo pipefail
mkdir -p bench-reports
{ uname -srm; nproc; grep -m 1 'model name' /proc/cpuinfo; } > bench-reports/machine.txt
cargo bench --locked --quiet --package ordy-parse-ruff --bench parse -- \
  benches/sample --faults > bench-reports/sample.tsv
cargo bench --locked --quiet --package ordy-parse-ruff --bench parse -- \
  "$RUNNER_TEMP/stdlib" --faults > bench-reports/stdlib-3.15.2.tsv
program=$(cargo bench --locked --package ordy-parse-ruff --bench parse --no-run --message-format=json \
  | jq -r 'select(.reason == "compiler-artifact" and .target.kind == ["bench"]) | .executable')
test -x "$program"
count=$(find "$RUNNER_TEMP/stdlib" -type f -name '*.py' | wc -l)
median=$(find "$RUNNER_TEMP/stdlib" -type f -name '*.py' -printf '%s\t%p\n' | sort -n \
  | sed -n "$(( (count + 1) / 2 ))p" | cut -f 2)
slowest=$(awk -F '\t' '$1 == "file-max-path" { print $2 }' bench-reports/stdlib-3.15.2.tsv)
"$(cat "$RUNNER_TEMP/python.txt")" -I -c '
import statistics, subprocess, sys, time
for path in sys.argv[2:]:
    times = []
    for _ in range(40):
        start = time.perf_counter_ns()
        subprocess.run([sys.argv[1], "--named", path], stdout=subprocess.DEVNULL, check=True)
        times.append((time.perf_counter_ns() - start) / 1e6)
    times.sort()
    print(f"{path}\t{times[0]:.2f}\t{statistics.median(times):.2f}\t{times[35]:.2f}")
' "$program" /dev/null crates/contexts/engine/infrastructure/parse-ruff/benches/sample/grammar.py \
  "$median" "$slowest" > bench-reports/named.tsv
grep -v -E '^(fault|message)' bench-reports/stdlib-3.15.2.tsv >> "$GITHUB_STEP_SUMMARY"
"#;

/// The script of the step "Compare ordy with import-linter, grimp and Tach".
pub(super) const COMPARE_ORDY_WITH_IMPORT_LINTER_GRIMP_AND_TACH: &str = r#"set -euo pipefail
code=0
timeout 85m python3 -I tools/compare/compare.py "$RUNNER_TEMP/compare" || code=$?
cp -R "$RUNNER_TEMP/compare/results" compare-results
cat compare-results/table.md >> "$GITHUB_STEP_SUMMARY"
exit "$code"
"#;
