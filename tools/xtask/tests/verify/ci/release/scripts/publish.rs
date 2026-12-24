// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the release's workflow that publishes, whole, each under
//! the name of its step: they run in the job `publish` alone. The table of
//! that job (`../table/publish.rs`) names each, and the tests hold the
//! workflow's scripts equal to them, line for line.

/// The script of the step "Gather what is published, and refuse a version that is neither a release nor an alpha, or whose tag stands".
pub(in crate::ci::release) const GATHER_WHAT_IS_PUBLISHED_AND_REFUSE_A_VERSION_THAT_IS_NEITHER_A_RELEASE_NOR_AN_ALPHA_OR_WHOSE_TAG_STANDS: &str = r#"set -euo pipefail
version=$(jq -r '.releases[] | select(.app_name == "ordy") | .app_version' release-in/installers/dist-manifest-global.json)
# In this job, a release and an alpha differ here alone. Each later
# step reads what differs from the file of its name that this step
# writes: the version in Python's spelling, its kind, the command
# that prepares the next, the GitHub release's mark, that mark in
# words, and the release's notes.
if [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  py=$version
  kind=release
  prepare="cargo xtask release"
  mark=--prerelease=false
  marked="no pre-release"
  notes="A release of ordy: its stable surfaces are promised as docs/versioning.md says. CHANGELOG.md says what it changed."
elif [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+-alpha\.[0-9]+$ ]]; then
  py="${version%-alpha.*}a${version##*-alpha.}"
  kind=alpha
  prepare="cargo xtask release --alpha"
  mark=--prerelease
  marked="a pre-release"
  notes="An alpha of ordy: it promises nothing beyond what its reference pages state, and every surface is in preview. CHANGELOG.md says what it changed, and docs/versioning.md what an alpha promises."
else
  echo "::error title=release::the run is at '$version', and this job publishes nothing but a release, MAJOR.MINOR.PATCH, or an alpha, MAJOR.MINOR.PATCH-alpha.N, as docs/versioning.md says"
  exit 1
fi
found=0
git ls-remote --exit-code --tags "https://github.com/$GITHUB_REPOSITORY.git" "refs/tags/v$version" > /dev/null || found=$?
if [ "$found" != 2 ]; then
  echo "::error title=release::the tag v$version stands, or the repository could not be asked (git ls-remote ended with $found): a version number is never used twice"
  exit 1
fi
mkdir -p release-pypi release-api release-github
for system in linux linux-arm macos-arm64 macos-x86_64 windows; do
  find "release-in/$system" -maxdepth 1 -type f \( -name "ordy-$py-py3-none-*.whl" -o -name "ordy-$py.tar.gz" \) -exec cp {} release-pypi/ \;
  find "release-in/$system" -maxdepth 1 -type f \( -name "ordy_api-$py-*.whl" -o -name "ordy_api-$py.tar.gz" \) -exec cp {} release-api/ \;
  find "release-in/$system" -maxdepth 1 -type f \( -name 'ordy-*.tar.xz' -o -name 'ordy-*.zip' \) -exec cp {} release-github/ \;
done
wheels=$(find release-pypi -name '*.whl' | grep -c . || true)
if [ "$wheels" != 8 ] || [ ! -f "release-pypi/ordy-$py.tar.gz" ]; then
  echo "::error title=release::the distribution ordy at $py is $wheels wheels and $(find release-pypi -name '*.tar.gz' | grep -c . || true) source distribution, where it is the eight wheels of its targets and its one"
  exit 1
fi
wheels=$(find release-api -name '*.whl' | grep -c . || true)
if [ "$wheels" != 9 ] || [ ! -f "release-api/ordy_api-$py.tar.gz" ]; then
  echo "::error title=release::the distribution ordy-api at $py is $wheels wheels and $(find release-api -name '*.tar.gz' | grep -c . || true) source distribution, where it is the eight wheels of its targets, the one for free-threaded CPython 3.15, and its one"
  exit 1
fi
archives=$(find release-github -type f | sort)
if [ "$(printf '%s\n' "$archives" | grep -c .)" != 6 ]; then
  echo "::error title=release::the program has $(printf '%s\n' "$archives" | grep -c .) archives, where the six targets owe six"
  exit 1
fi
for archive in $archives; do
  name=$(basename "$archive")
  sum=$(sha256sum "$archive" | cut -d' ' -f1)
  if ! grep -qFx "$sum *$name" release-in/installers/sha256.sum; then
    echo "::error title=release::dist's sha256.sum does not give $name its SHA-256, $sum"
    exit 1
  fi
done
for name in version py kind prepare mark marked notes; do
  printf '%s\n' "${!name}" > "$RUNNER_TEMP/$name"
done
ls -l release-pypi release-api release-github
"#;

/// The script of the step "Refuse a commit that did not add the release entry of its version".
pub(in crate::ci::release) const REFUSE_A_COMMIT_THAT_DID_NOT_ADD_THE_RELEASE_ENTRY_OF_ITS_VERSION: &str = r#"set -euo pipefail
version=$(cat "$RUNNER_TEMP/version")
kind=$(cat "$RUNNER_TEMP/kind")
prepare=$(cat "$RUNNER_TEMP/prepare")
entry="releases/$version.toml"
way="start the release from main right after the pull request that prepared the $kind lands, while that commit is the newest; where another has landed since, prepare the next $kind with $prepare, and publish it once it lands"
if ! git rev-parse --verify --quiet 'HEAD~1^{commit}' > /dev/null; then
  echo "::error title=release::the checkout holds no parent of the run's commit, so it cannot tell whether that commit added $entry: the checkout fetches two commits"
  exit 1
fi
if ! git cat-file -e "HEAD:$entry" 2> /dev/null; then
  echo "::error title=release::the run's commit holds no $entry, which $prepare writes: $way"
  exit 1
fi
if git cat-file -e "HEAD~1:$entry" 2> /dev/null; then
  echo "::error title=release::$entry was added before the run's commit, so the entry and CHANGELOG.md would not say all that the commit holds: $way"
  exit 1
fi
waiting=$(git ls-tree --name-only HEAD changes/ | grep -v '^changes/\.' || true)
if [ -n "$waiting" ]; then
  echo "::error title=release::the run's commit adds $entry while files of changes/ still wait, $(printf '%s\n' "$waiting" | paste -sd ' ' -): they landed after the $kind was prepared, so it would ship their changes while the entry and CHANGELOG.md leave them out; prepare the next $kind from the current main with $prepare, which gathers them, and publish it once it lands"
  exit 1
fi
echo "The run's commit added $entry."
"#;

/// The script of the step "Put the schemas and the registry beside what the release attaches".
pub(in crate::ci::release) const PUT_THE_SCHEMAS_AND_THE_REGISTRY_BESIDE_WHAT_THE_RELEASE_ATTACHES: &str = r#"set -euo pipefail
for schema in crates/formats/schemas/*.json; do
  cp "$schema" "release-github/$(basename "$schema" .json).schema.json"
done
cp crates/formats/registry.v1.json release-github/
ls -l release-github
"#;

/// The script of the step "Write the release entry as JSON, and sum what the release attaches".
pub(in crate::ci::release) const WRITE_THE_RELEASE_ENTRY_AS_JSON_AND_SUM_WHAT_THE_RELEASE_ATTACHES: &str = r#"set -euo pipefail
version=$(cat "$RUNNER_TEMP/version")
entry="releases/$version.toml"
# The line that `cargo xtask release` printed, from the committed
# entry, by Python's own reader of TOML: no program that the run
# built runs here.
python3 -I - "$entry" > "release-github/ordy-$version.release.json" <<'EOF'
import json
import sys
import tomllib

with open(sys.argv[1], "rb") as file:
    entry = tomllib.load(file)
changes = [
    {key: change[key] for key in ("name", "kind", "breaks", "surfaces", "text")}
    for change in entry.get("change", [])
]
line = json.dumps(
    {"format_version": 1, "version": entry["version"], "day": entry["day"], "changes": changes},
    ensure_ascii=False,
    separators=(",", ":"),
)
sys.stdout.write(line.replace("\u2028", "\\u2028").replace("\u2029", "\\u2029"))
EOF
stated=$(jq -r .version "release-github/ordy-$version.release.json")
if [ "$stated" != "$version" ]; then
  echo "::error title=release::$entry states the version '$stated', where the run is at $version"
  exit 1
fi
(cd release-github && sha256sum --binary ordy-* *.schema.json registry.v1.json > sha256.sum)
ls -l release-github
"#;

/// The script of the step "Put the attestation beside what the release attaches".
pub(in crate::ci::release) const PUT_THE_ATTESTATION_BESIDE_WHAT_THE_RELEASE_ATTACHES: &str = r#"set -euo pipefail
version=$(cat "$RUNNER_TEMP/version")
cp "$BUNDLE" "release-github/ordy-$version.attestation.jsonl"
ls -l release-github
"#;

/// The script of the step "Say how to finish an upload that stopped".
pub(in crate::ci::release) const SAY_HOW_TO_FINISH_AN_UPLOAD_THAT_STOPPED: &str = r#"set -euo pipefail
version=$(cat "$RUNNER_TEMP/version")
py=$(cat "$RUNNER_TEMP/py")
kind=$(cat "$RUNNER_TEMP/kind")
marked=$(cat "$RUNNER_TEMP/marked")
way="within a day, while the run keeps its artefacts, finish it by hand, the files that the index lacks from the artefacts of the jobs that built them, then the GitHub release v$version, $marked, from the artefact release-github, which holds every file that it attaches; or fix forward with the next $kind, and yank $py on the index"
if [ "$UPLOADED" = success ]; then
  echo "::error title=release::ordy $py is on Python's package index, and the upload of ordy-api $py after it stopped, as it does where the index holds no trusted publisher for ordy-api: no GitHub release was made. $py is spent, and no run can finish the release, since the index refuses a file that it holds: $way. By hand, ordy-api's files go up with a token of the owner's account on the index, with no attestation, and make the project where it does not stand yet."
else
  echo "::error title=release::the upload of ordy $py to Python's package index stopped, and ordy-api's was not tried. Where the index holds no file of $py, run this job again; where it refused the token, since it could not make the project ordy-api from its pending publisher, as where it refuses the name, each run stops here until that publisher is removed on the index. Where the index holds a file of $py, it is spent, and no run can finish the release, since the index refuses a file that it holds: $way."
fi
exit 1
"#;

/// The script of the step "Make the GitHub release and its tag last".
pub(in crate::ci::release) const MAKE_THE_GITHUB_RELEASE_AND_ITS_TAG_LAST: &str = r###"set -euo pipefail
version=$(cat "$RUNNER_TEMP/version")
py=$(cat "$RUNNER_TEMP/py")
kind=$(cat "$RUNNER_TEMP/kind")
mark=$(cat "$RUNNER_TEMP/mark")
marked=$(cat "$RUNNER_TEMP/marked")
notes=$(cat "$RUNNER_TEMP/notes")
spent() {
  echo "::error title=release::$1 Python's package index holds ordy $py and ordy-api $py, so $py is spent, and no run can finish the release, since the index refuses a file that it holds: within a day, while the run keeps its artefacts, $2; or fix forward with the next $kind, and yank $py on the index."
  exit 1
}
gh release create "v$version" release-github/* --repo "$GITHUB_REPOSITORY" --target "$GITHUB_SHA" --draft "$mark" \
  --title "ordy $version" \
  --notes "$notes" ||
  spent "The draft of the GitHub release v$version was not made whole." "make it whole by hand from the artefact release-github, which holds every file that it attaches, and publish it"
gh release edit "v$version" --repo "$GITHUB_REPOSITORY" --draft=false ||
  spent "The draft of the GitHub release v$version holds every asset, and was not published." "publish it by hand: gh release edit v$version --draft=false"
{
  echo "## ordy $version, published"
  echo
  echo "The distributions ordy and ordy-api went to Python's package index, and the GitHub release v$version, $marked, holds the program's archives, its release entry as JSON, the formats' schemas, the registry, their checksums and their attestation. Its tag, made last, names $GITHUB_SHA."
} >> "$GITHUB_STEP_SUMMARY"
"###;
