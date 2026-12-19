// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the release's workflow that builds, whole, each under
//! the name of its step. The tables of the jobs (`../table/`) name
//! each, and the tests hold the workflow's scripts equal to them, line
//! for line.

/// The script of the step "Build a wheel from each source distribution".
pub(in crate::ci::release) const BUILD_A_WHEEL_FROM_EACH_SOURCE_DISTRIBUTION: &str = r#"set -euo pipefail
work=$(cygpath -u "$RUNNER_TEMP" 2>/dev/null || printf '%s' "$RUNNER_TEMP")
pin=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "xtask") | .metadata.pins.maturin // empty')
test -n "$pin"
RUSTUP_TOOLCHAIN=$(rustup show active-toolchain | cut -d' ' -f1)
test -n "$RUSTUP_TOOLCHAIN"
export RUSTUP_TOOLCHAIN
again="$work/from-sdist"
rm -rf "$again"
mkdir -p "$again/wheels"
count=0
for sdist in release-out/*.tar.gz; do
  name=$(basename "$sdist" .tar.gz)
  mkdir "$again/$name"
  tar -xzf "$sdist" -C "$again/$name"
  (cd "$again/$name/$name" && uvx --from "maturin==$pin" maturin build --offline --zig --compatibility manylinux_2_17 \
    --target x86_64-unknown-linux-gnu --out "$again/wheels/$name")
  built=$(find "$again/wheels/$name" -name '*.whl')
  shipped="release-out/$(basename "$built")"
  if [ ! -f "$shipped" ]; then
    echo "::error title=release::the source distribution $name builds $(basename "$built"), which is no wheel that the build made"
    exit 1
  fi
  if ! cmp -s <(python3 -I -c 'import sys, zipfile; wheel = zipfile.ZipFile(sys.argv[1]); [metadata] = [name for name in wheel.namelist() if name.endswith(".dist-info/METADATA")]; sys.stdout.buffer.write(wheel.read(metadata))' "$built") <(python3 -I -c 'import sys, zipfile; wheel = zipfile.ZipFile(sys.argv[1]); [metadata] = [name for name in wheel.namelist() if name.endswith(".dist-info/METADATA")]; sys.stdout.buffer.write(wheel.read(metadata))' "$shipped"); then
    echo "::error title=release::the wheel built from $name states other metadata than $(basename "$shipped"):"
    diff <(python3 -I -c 'import sys, zipfile; wheel = zipfile.ZipFile(sys.argv[1]); [metadata] = [name for name in wheel.namelist() if name.endswith(".dist-info/METADATA")]; sys.stdout.buffer.write(wheel.read(metadata))' "$built") <(python3 -I -c 'import sys, zipfile; wheel = zipfile.ZipFile(sys.argv[1]); [metadata] = [name for name in wheel.namelist() if name.endswith(".dist-info/METADATA")]; sys.stdout.buffer.write(wheel.read(metadata))' "$shipped") || true
    exit 1
  fi
  count=$((count + 1))
done
test "$count" = 2
echo "The wheel built from each of the $count source distributions states what the built wheel states."
"#;

/// The script of the step "Build the archives with dist".
pub(in crate::ci::release) const BUILD_THE_ARCHIVES_WITH_DIST: &str = r#"set -euo pipefail
work=$(cygpath -u "$RUNNER_TEMP" 2>/dev/null || printf '%s' "$RUNNER_TEMP")
home=${USERPROFILE:-$HOME}
export RUSTFLAGS="--remap-path-prefix=$home=~ --remap-path-prefix=$GITHUB_WORKSPACE=."
mkdir -p release-out
for target in $(cat "$work/archives"); do
  dist build --artifacts=local --no-local-paths --target "$target" --output-format=json > "release-out/$target-dist-manifest.json"
done
find target/distrib -maxdepth 1 -type f \( -name 'ordy-*.tar.xz' -o -name 'ordy-*.zip' -o -name 'ordy-*.sha256' \) \
  -exec cp {} release-out/ \;
ls -l release-out
"#;

/// The script of the step "Build the installers, the formula and the checksums with dist".
pub(in crate::ci::release) const BUILD_THE_INSTALLERS_THE_FORMULA_AND_THE_CHECKSUMS_WITH_DIST:
    &str = r#"set -euo pipefail
mkdir -p target/distrib release-out
find release-in -type f \( -name 'ordy-*.tar.xz' -o -name 'ordy-*.zip' -o -name 'ordy-*.sha256' -o -name '*-dist-manifest.json' \) \
  -exec cp {} target/distrib/ \;
dist build --artifacts=global --no-local-paths --output-format=json > release-out/dist-manifest-global.json
archives=$(find target/distrib -maxdepth 1 -type f \( -name 'ordy-*.tar.xz' -o -name 'ordy-*.zip' \) | sort)
if [ "$(printf '%s\n' "$archives" | grep -c .)" != 6 ]; then
  echo "::error title=release::dist's global build found $(printf '%s\n' "$archives" | grep -c .) archives, where the six targets owe six"
  exit 1
fi
for archive in $archives; do
  name=$(basename "$archive")
  sum=$(sha256sum "$archive" | cut -d' ' -f1)
  if ! grep -qFx "$sum *$name" target/distrib/sha256.sum; then
    echo "::error title=release::dist's sha256.sum does not give $name its SHA-256, $sum"
    exit 1
  fi
done
if [ "$(grep -c 'sha256 "' target/distrib/ordy.rb)" != 4 ]; then
  echo "::error title=release::the formula does not give each of its four archives a SHA-256"
  exit 1
fi
for file in ordy-installer.sh ordy-installer.ps1 ordy.rb sha256.sum source.tar.gz source.tar.gz.sha256; do
  cp "target/distrib/$file" release-out/
done
ls -l release-out
"#;

/// The script of the step "Build the wheels and the source distributions".
pub(in crate::ci::release) const BUILD_THE_WHEELS_AND_THE_SOURCE_DISTRIBUTIONS: &str = r#"set -euo pipefail
work=$(cygpath -u "$RUNNER_TEMP" 2>/dev/null || printf '%s' "$RUNNER_TEMP")
pin=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "xtask") | .metadata.pins.maturin // empty')
test -n "$pin"
if command -v uvx > /dev/null; then
  maturin() { uvx --from "maturin==$pin" maturin "$@"; }
else
  maturin() { pipx run --spec "maturin==$pin" maturin "$@"; }
fi
home=${USERPROFILE:-$HOME}
export RUSTFLAGS="--remap-path-prefix=$home=~ --remap-path-prefix=$GITHUB_WORKSPACE=."
out="$(pwd)/release-out"
mkdir -p "$out" "$work/ft"
for target in $(cat "$work/wheels"); do
  case "$target" in
    *-linux-musl) floor="--zig --compatibility musllinux_1_2" ;;
    *-linux-gnu) floor="--zig --compatibility manylinux_2_17" ;;
    *) floor="" ;;
  esac
  maturin build --locked $floor --target "$target" --out "$out"
  (cd python && maturin build --locked --release $floor --target "$target" --out "$out")
done
if [ "$SYSTEM" = linux ]; then
  maturin sdist --out "$out"
  (cd python && maturin sdist --out "$out")
  ft=$(uv python find 3.15t)
  if (cd python && maturin build --locked --release --zig --compatibility manylinux_2_17 \
      --interpreter "$ft" --features pyo3/abi3t-py315 --out "$work/ft"); then
    echo "The free-threaded wheel is on the stable ABI for free-threading, abi3t." > "$out/free-threaded.txt"
  else
    rm -rf "$work/ft"
    (cd python && maturin build --locked --release --zig --compatibility manylinux_2_17 \
      --interpreter "$ft" --out "$work/ft")
    echo "The free-threaded wheel is for CPython 3.15t alone, cp315t: abi3t did not build." > "$out/free-threaded.txt"
  fi
  cp "$work"/ft/*.whl "$out/"
fi
ls -l "$out"
"#;

/// The script of the step "Install the free-threaded Python".
pub(in crate::ci::release) const INSTALL_THE_FREE_THREADED_PYTHON: &str = r"set -euo pipefail
uv python install 3.15t
uv python find 3.15t
";

/// The script of the step "Install the pinned Rust toolchain".
pub(in crate::ci::release) const INSTALL_THE_PINNED_RUST_TOOLCHAIN: &str = r"set -euo pipefail
rustup toolchain install
";

/// The script of the step "Install the release's tools from their rows".
pub(in crate::ci::release) const INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS: &str = r#"set -euo pipefail
work=$(cygpath -u "$RUNNER_TEMP" 2>/dev/null || printf '%s' "$RUNNER_TEMP")
mkdir -p "$work/tools"
for tool in $TOOLS; do
  row=$(cargo metadata --no-deps --format-version 1 --locked \
    | jq -r --arg tool "$tool" --arg triple "$TRIPLE" '.packages[] | select(.name == "xtask")
        | .metadata["release-archives"][$tool] // {}
        | [(.[$triple] // {} | .address, .sha256, .kind), ((.programs // []) | join(" "))] | @tsv')
  IFS=$'\t' read -r address sha256 kind programs <<< "$row"
  if [ -z "$address" ] || [ -z "$programs" ]; then
    echo "::error title=release::the release's table holds no archive of $tool for $TRIPLE"
    exit 1
  fi
  archive="$work/tools/$tool.$kind"
  mkdir -p "$work/tools/$tool"
  curl --fail --silent --show-error --location --retry 3 --retry-all-errors --output "$archive" "$address"
  if command -v sha256sum > /dev/null; then
    sum=$(sha256sum "$archive")
  else
    sum=$(shasum -a 256 "$archive")
  fi
  if [ "${sum%% *}" != "$sha256" ]; then
    echo "::error title=release::the archive of $tool for $TRIPLE does not match the SHA-256 of its row"
    exit 1
  fi
  case "$kind" in
    tar.gz) tar -xzf "$archive" -C "$work/tools/$tool" ;;
    tar.xz) tar -xJf "$archive" -C "$work/tools/$tool" ;;
    zip) python3 -I -m zipfile -e "$archive" "$work/tools/$tool" ;;
    *)
      echo "::error title=release::the archive of $tool is of the kind $kind, which the release does not unpack"
      exit 1
      ;;
  esac
  for program in $programs; do
    found=$(find "$work/tools/$tool" -type f \( -name "$program" -o -name "$program.exe" \) | head -n 1)
    test -n "$found"
    chmod +x "$found"
    folder=$(dirname "$found")
    if command -v cygpath > /dev/null; then
      folder=$(cygpath -w "$folder")
    fi
    echo "$folder" >> "$GITHUB_PATH"
  done
  echo "installed $tool for $TRIPLE: $programs"
done
"#;

/// The script of the step "Install uv from its row of the table".
pub(in crate::ci::release) const INSTALL_UV_FROM_ITS_ROW_OF_THE_TABLE: &str = r#"set -euo pipefail
mkdir -p "$RUNNER_TEMP/bin" "$RUNNER_TEMP/uv"
row=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "xtask") | .metadata.archives.uv
      | [.address, .sha256, .kind] | @tsv')
test -n "$row"
IFS=$'\t' read -r address sha256 kind <<< "$row"
test "$kind" = tar.gz
curl --fail --silent --show-error --location --retry 3 --retry-all-errors --output "$RUNNER_TEMP/uv.tar.gz" "$address"
echo "$sha256  $RUNNER_TEMP/uv.tar.gz" | sha256sum --check --strict --quiet
tar -xzf "$RUNNER_TEMP/uv.tar.gz" -C "$RUNNER_TEMP/uv"
for program in uv uvx; do
  found=$(find "$RUNNER_TEMP/uv" -type f -name "$program" | head -n 1)
  test -n "$found"
  install -m 0755 "$found" "$RUNNER_TEMP/bin/$program"
done
echo "$RUNNER_TEMP/bin" >> "$GITHUB_PATH"
"#;

/// The script of the step "Name the targets that this system builds".
pub(in crate::ci::release) const NAME_THE_TARGETS_THAT_THIS_SYSTEM_BUILDS: &str = r#"set -euo pipefail
work=$(cygpath -u "$RUNNER_TEMP" 2>/dev/null || printf '%s' "$RUNNER_TEMP")
case "$SYSTEM" in
  linux)
    wheels="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-unknown-linux-musl"
    archives="x86_64-unknown-linux-musl"
    native="x86_64-unknown-linux-musl"
    ;;
  linux-arm) wheels="" archives="aarch64-unknown-linux-musl" native="aarch64-unknown-linux-musl" ;;
  macos-arm64) wheels="aarch64-apple-darwin" archives="aarch64-apple-darwin" native="aarch64-apple-darwin" ;;
  macos-x86_64) wheels="x86_64-apple-darwin" archives="x86_64-apple-darwin" native="x86_64-apple-darwin" ;;
  windows)
    wheels="x86_64-pc-windows-msvc aarch64-pc-windows-msvc"
    archives="x86_64-pc-windows-msvc aarch64-pc-windows-msvc"
    native="x86_64-pc-windows-msvc"
    ;;
  windows-arm) wheels="" archives="" native="aarch64-pc-windows-msvc" ;;
  installers) wheels="" archives="" native="" ;;
  *)
    echo "::error title=release::$SYSTEM is no system that the release builds on"
    exit 1
    ;;
esac
printf '%s\n' "$wheels" > "$work/wheels"
printf '%s\n' "$archives" > "$work/archives"
printf '%s\n' "$native" > "$work/native"
targets=$(printf '%s %s\n' "$wheels" "$archives" | tr ' ' '\n' | grep . | sort -u | tr '\n' ' ' || true)
if [ -n "$targets" ]; then
  rustup target add $targets
fi
echo "This system builds wheels for '$wheels', archives for '$archives', and runs '$native'."
"#;

/// The script of the step "Put the notices beside each project".
pub(in crate::ci::release) const PUT_THE_NOTICES_BESIDE_EACH_PROJECT: &str = r#"set -euo pipefail
for host in program module; do
  found=$(find release-in/notices -type f -path "*/$host/THIRD-PARTY-NOTICES.txt")
  if [ "$(printf '%s\n' "$found" | grep -c .)" != 1 ]; then
    echo "::error title=release::the notices of the $host were not fetched whole: '$found'"
    exit 1
  fi
done
cp release-in/notices/program/THIRD-PARTY-NOTICES.txt THIRD-PARTY-NOTICES.txt
cp release-in/notices/module/THIRD-PARTY-NOTICES.txt python/THIRD-PARTY-NOTICES.txt
"#;

/// The script of the step "Write the notices of the crates that each host links".
pub(in crate::ci::release) const WRITE_THE_NOTICES_OF_THE_CRATES_THAT_EACH_HOST_LINKS: &str = r"set -euo pipefail
mkdir -p release-out/program release-out/module
cargo fetch --locked
cargo-about generate --config about.toml --manifest-path crates/hosts/ordy/Cargo.toml \
  --frozen --fail --output-file release-out/program/THIRD-PARTY-NOTICES.txt about.hbs
cargo-about generate --config about.toml --manifest-path crates/hosts/pymodule/Cargo.toml \
  --frozen --fail --output-file release-out/module/THIRD-PARTY-NOTICES.txt about.hbs
grep -c . release-out/program/THIRD-PARTY-NOTICES.txt release-out/module/THIRD-PARTY-NOTICES.txt
";
