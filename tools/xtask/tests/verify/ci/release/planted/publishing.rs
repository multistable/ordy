// SPDX-License-Identifier: MIT OR Apache-2.0
//! The ways to publish but the one job's, that `planted.rs` plants in a
//! copy of the release's workflow: each a text of the committed workflow,
//! what it is replaced by, and the sentences that the planted workflow
//! gives.

use super::faults::{Planted, TOKEN};

/// The condition that the job `publish` runs on, as committed.
const CONDITION: &str = "    if: ${{ inputs.publish && github.ref == 'refs/heads/main' }}\n";

/// The environment that the job `publish` runs in, as committed.
const ENVIRONMENT: &str = "    environment: release\n";

/// The head of the job `installers`, up to its permissions.
const INSTALLERS_HEAD: &str = "  installers:\n    needs: [ref, notices, linux, linux-arm, macos-arm64, macos-x86_64, windows, windows-arm]\n    runs-on: ubuntu-26.04\n    timeout-minutes: 30\n    permissions:\n      contents: read\n";

/// The last permission of the job `publish`, and the line after it.
const PUBLISH_GRANTS_END: &str = "      attestations: write # to keep the attestation of each artefact with the repository\n    steps:\n";

/// The `with` of the step that uploads to Python's package index.
const UPLOAD_WITH: &str = "          packages-dir: release-pypi/\n          attestations: true\n";

/// The `env` of the step of `installers` that holds every artefact free of
/// each runner's paths.
const INSTALLERS_ENV: &str = "        env:\n          UV_PYTHON_PREFERENCE: only-managed\n";

/// The concurrency of the job `publish`, as committed.
const CONCURRENCY: &str =
    "    concurrency:\n      group: release-publish\n      cancel-in-progress: false\n";

/// The last line of the `with` of the step that attests.
const ATTEST_WITH_END: &str = "            release-github/registry.v1.json\n";

/// The `with` of the checkout of the job `publish`: the commit and its parent.
const PUBLISH_CHECKOUT: &str =
    "        with:\n          fetch-depth: 2\n          persist-credentials: false\n";

/// The checkout of the job `windows-arm`, after the last line of its `env`.
const WINDOWS_ARM_CHECKOUT: &str = "      WHEELS: release-in/windows\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n";

/// The step that keeps what the GitHub release attaches, and the step after it, which uploads to Python's package index.
const KEEP_THEN_UPLOAD: &str = "      - name: Keep what the GitHub release attaches with the run\n        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2\n        with:\n          name: release-github\n          path: release-github/\n          retention-days: 1\n          if-no-files-found: error\n          # A run attempt again meets the artefact of the attempt before.\n          overwrite: true\n\n      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n";

/// The path that the job `publish` keeps with the run.
const KEPT_PATH: &str = "          path: release-github/\n";

/// The `with` of the step that uploads `ordy-api` to Python's package index.
const UPLOAD_API_WITH: &str =
    "          packages-dir: release-api/\n          attestations: true\n";

/// The two steps that upload to Python's package index, `ordy`'s and then
/// `ordy-api`'s.
const UPLOADS_IN_ORDER: &str = "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n\n      # `ordy-api` requires `ordy` at its own version, so it goes second, once\n      # the index holds the whole of `ordy`.\n      - name: Upload the distribution ordy-api to Python's package index, by trusted publishing\n        id: upload-api\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-api/\n          attestations: true\n";

/// The name of the step that uploads to Python's package index.
const UPLOAD_NAME: &str =
    "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n";

/// The name of the step that makes the GitHub release.
const RELEASE_NAME: &str =
    "      - name: Make the GitHub release, a pre-release, and its tag last\n";

/// The name of the step that attests.
const ATTEST_NAME: &str = "      - name: Attest each artefact's provenance\n";

/// The name and the condition of the step that says how to finish an upload
/// that stopped.
const STOPPED: &str = "      - name: Say how to finish an upload that stopped\n        if: ${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}\n";

/// The step that refuses another commit, and the steps after it up to the
/// upload's `with`.
const REFUSE_TO_UPLOAD: &str = "      - name: Refuse a commit that did not add the release entry of its version\n        run: |\n          set -euo pipefail\n          version=$(cat \"$RUNNER_TEMP/version\")\n          entry=\"releases/$version.toml\"\n          way=\"start the release from main right after the pull request that prepared the alpha lands, while that commit is the newest; where another has landed since, prepare the next alpha with cargo xtask release --alpha, and publish it once it lands\"\n          if ! git rev-parse --verify --quiet 'HEAD~1^{commit}' > /dev/null; then\n            echo \"::error title=release::the checkout holds no parent of the run's commit, so it cannot tell whether that commit added $entry: the checkout fetches two commits\"\n            exit 1\n          fi\n          if ! git cat-file -e \"HEAD:$entry\" 2> /dev/null; then\n            echo \"::error title=release::the run's commit holds no $entry, which cargo xtask release --alpha writes: $way\"\n            exit 1\n          fi\n          if git cat-file -e \"HEAD~1:$entry\" 2> /dev/null; then\n            echo \"::error title=release::$entry was added before the run's commit, so the entry and CHANGELOG.md would not say all that the commit holds: $way\"\n            exit 1\n          fi\n          waiting=$(git ls-tree --name-only HEAD changes/ | grep -v '^changes/\\.' || true)\n          if [ -n \"$waiting\" ]; then\n            echo \"::error title=release::the run's commit adds $entry while files of changes/ still wait, $(printf '%s\\n' \"$waiting\" | paste -sd ' ' -): they landed after the alpha was prepared, so it would ship their changes while the entry and CHANGELOG.md leave them out; prepare the next alpha from the current main with cargo xtask release --alpha, which gathers them, and publish it once it lands\"\n            exit 1\n          fi\n          echo \"The run's commit added $entry.\"\n\n      # As this commit holds them. A schema's name says that it is one: the\n      # registry is data, and its file has the name of its own schema's.\n      - name: Put the schemas and the registry beside what the release attaches\n        run: |\n          set -euo pipefail\n          for schema in crates/formats/schemas/*.json; do\n            cp \"$schema\" \"release-github/$(basename \"$schema\" .json).schema.json\"\n          done\n          cp crates/formats/registry.v1.json release-github/\n          ls -l release-github\n\n      - name: Write the release entry as JSON, and sum what the release attaches\n        run: |\n          set -euo pipefail\n          version=$(cat \"$RUNNER_TEMP/version\")\n          entry=\"releases/$version.toml\"\n          # The line that `cargo xtask release` printed, from the committed\n          # entry, by Python's own reader of TOML: no program that the run\n          # built runs here.\n          python3 -I - \"$entry\" > \"release-github/ordy-$version.release.json\" <<'EOF'\n          import json\n          import sys\n          import tomllib\n\n          with open(sys.argv[1], \"rb\") as file:\n              entry = tomllib.load(file)\n          changes = [\n              {key: change[key] for key in (\"name\", \"kind\", \"breaks\", \"surfaces\", \"text\")}\n              for change in entry.get(\"change\", [])\n          ]\n          line = json.dumps(\n              {\"format_version\": 1, \"version\": entry[\"version\"], \"day\": entry[\"day\"], \"changes\": changes},\n              ensure_ascii=False,\n              separators=(\",\", \":\"),\n          )\n          sys.stdout.write(line.replace(\"\\u2028\", \"\\\\u2028\").replace(\"\\u2029\", \"\\\\u2029\"))\n          EOF\n          stated=$(jq -r .version \"release-github/ordy-$version.release.json\")\n          if [ \"$stated\" != \"$version\" ]; then\n            echo \"::error title=release::$entry states the version '$stated', where the run is at $version\"\n            exit 1\n          fi\n          (cd release-github && sha256sum --binary ordy-* *.schema.json registry.v1.json > sha256.sum)\n          ls -l release-github\n\n      - name: Attest each artefact's provenance\n        id: attest\n        uses: actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8 # v4.2.2\n        with:\n          subject-path: |\n            release-pypi/*\n            release-api/*\n            release-github/ordy-*.tar.xz\n            release-github/ordy-*.zip\n            release-github/ordy-*.release.json\n            release-github/*.schema.json\n            release-github/registry.v1.json\n\n      - name: Put the attestation beside what the release attaches\n        env:\n          BUNDLE: ${{ steps.attest.outputs.bundle-path }}\n        run: |\n          set -euo pipefail\n          version=$(cat \"$RUNNER_TEMP/version\")\n          cp \"$BUNDLE\" \"release-github/ordy-$version.attestation.jsonl\"\n          ls -l release-github\n\n      # Before anything is published: once the index holds a file of the\n      # version, a person finishes the release by hand from this artefact,\n      # which holds every file that the GitHub release attaches.\n      - name: Keep what the GitHub release attaches with the run\n        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2\n        with:\n          name: release-github\n          path: release-github/\n          retention-days: 1\n          if-no-files-found: error\n          # A run attempt again meets the artefact of the attempt before.\n          overwrite: true\n\n      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n";

/// The `with` of the step of `linux` that keeps what it built.
const LINUX_KEEP: &str = "          name: linux\n          path: release-out\n          retention-days: 1\n          if-no-files-found: error\n";

/// The end of the `with` of the step that keeps what the GitHub release
/// attaches.
const KEEP_OVERWRITES: &str = "          if-no-files-found: error\n          # A run attempt again meets the artefact of the attempt before.\n          overwrite: true\n";

/// The four ways to publish that the job `publish` is held against: from
/// another ref, without its environment, with an identity token granted to
/// another job, and with a secret read; and the run's token, or the upload,
/// outside that job.
pub(super) const PUBLISHING: [Planted; 16] = [
    (
        CONDITION,
        "    if: ${{ inputs.publish }}\n",
        &[
            "the job `publish` runs on the condition \"${{ inputs.publish }}\", where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
            "the workflow holds the expression `${{ inputs.publish }}`, which is none of the list",
        ],
    ),
    (
        CONDITION,
        "    if: ${{ inputs.publish && github.ref == 'refs/heads/alpha' }}\n",
        &[
            "the job `publish` runs on the condition \"${{ inputs.publish && github.ref == 'refs/heads/alpha' }}\", where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
            "the workflow holds the expression `${{ inputs.publish && github.ref == 'refs/heads/alpha' }}`, which is none of the list",
        ],
    ),
    (
        CONDITION,
        "    if: ${{ inputs.publish || github.ref == 'refs/heads/main' }}\n",
        &[
            "the job `publish` runs on the condition \"${{ inputs.publish || github.ref == 'refs/heads/main' }}\", where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
            "the workflow holds the expression `${{ inputs.publish || github.ref == 'refs/heads/main' }}`, which is none of the list",
        ],
    ),
    (
        CONDITION,
        "",
        &[
            "the job `publish` runs on the condition null, where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
        ],
    ),
    (
        CONDITION,
        "    if: ${{ always() }}\n",
        &[
            "the job `publish` runs on the condition \"${{ always() }}\", where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
        ],
    ),
    (
        ENVIRONMENT,
        "",
        &["the job `publish` runs in the environment null, where it runs in `release` alone"],
    ),
    (
        ENVIRONMENT,
        "    environment: pypi\n",
        &["the job `publish` runs in the environment \"pypi\", where it runs in `release` alone"],
    ),
    (
        ENVIRONMENT,
        "    environment:\n      name: release\n",
        &[
            "the job `publish` runs in the environment {\"name\":\"release\"}, where it runs in `release` alone",
        ],
    ),
    (
        INSTALLERS_HEAD,
        "  installers:\n    needs: [ref, notices, linux, linux-arm, macos-arm64, macos-x86_64, windows, windows-arm]\n    runs-on: ubuntu-26.04\n    timeout-minutes: 30\n    permissions:\n      contents: read\n      id-token: write\n",
        &[
            "the job `installers` is granted {\"contents\":\"read\",\"id-token\":\"write\"}, where it is granted `contents: read` alone",
        ],
    ),
    (
        "permissions: {}\n",
        "permissions:\n  id-token: write\n",
        &["the workflow grants {\"id-token\":\"write\"} at its top, where it grants nothing"],
    ),
    (
        INSTALLERS_HEAD,
        "  installers:\n    needs: [ref, notices, linux, linux-arm, macos-arm64, macos-x86_64, windows, windows-arm]\n    runs-on: ubuntu-26.04\n    timeout-minutes: 30\n    environment: release\n    permissions:\n      contents: read\n",
        &["the job `installers` states `environment`"],
    ),
    (
        UPLOAD_WITH,
        "          packages-dir: release-pypi/\n          attestations: true\n          password: ${{ secrets.PYPI_API_TOKEN }}\n",
        &[
            "a step of `publish` gives its action {\"packages-dir\":\"release-pypi/\",\"attestations\":true,\"password\":\"${{ secrets.PYPI_API_TOKEN }}\"}, which is not the form of `with` that the list gives it",
            "the workflow holds the expression `${{ secrets.PYPI_API_TOKEN }}`, which is none of the list",
        ],
    ),
    (
        TOKEN,
        "          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n",
        &[
            "the workflow holds the expression `${{ secrets.GITHUB_TOKEN }}`, which is none of the list",
        ],
    ),
    (
        PUBLISH_GRANTS_END,
        "      attestations: write # to keep the attestation of each artefact with the repository\n    env:\n      KEY: ${{ secrets.KEY }}\n    steps:\n",
        &[
            "the job `publish` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        INSTALLERS_ENV,
        "        env:\n          UV_PYTHON_PREFERENCE: only-managed\n          GH_TOKEN: ${{ github.token }}\n",
        &[
            "a step of `installers` sets `GH_TOKEN` in its `env`",
            "the workflow holds the expression `${{ github.token }}` outside the job `publish`, the one job that may hold it",
        ],
    ),
    (
        INSTALLERS_ENV,
        "        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086\n        with:\n          packages-dir: release-out/\n          attestations: true\n        env:\n          UV_PYTHON_PREFERENCE: only-managed\n",
        &[
            "a step of `installers` uses \"pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086\", which is no action of the list",
        ],
    ),
];

/// What the job `publish` alone holds beside its grants, each changed or
/// held elsewhere: its concurrency, the condition of its step that says how
/// to finish an upload that stopped, and the one form of `with` of each of
/// its two actions, on either upload.
pub(super) const ITS_OWN: [Planted; 8] = [
    (
        CONCURRENCY,
        "",
        &[
            "the job `publish` waits in the concurrency null, where it waits in `{\"group\":\"release-publish\",\"cancel-in-progress\":false}` alone",
        ],
    ),
    (
        CONCURRENCY,
        "    concurrency:\n      group: release-publish\n      cancel-in-progress: true\n",
        &[
            "the job `publish` waits in the concurrency {\"group\":\"release-publish\",\"cancel-in-progress\":true}, where it waits in `{\"group\":\"release-publish\",\"cancel-in-progress\":false}` alone",
        ],
    ),
    (
        INSTALLERS_HEAD,
        "  installers:\n    needs: [ref, notices, linux, linux-arm, macos-arm64, macos-x86_64, windows, windows-arm]\n    runs-on: ubuntu-26.04\n    timeout-minutes: 30\n    concurrency:\n      group: release-publish\n    permissions:\n      contents: read\n",
        &["the job `installers` states `concurrency`"],
    ),
    (
        INSTALLERS_ENV,
        "        if: ${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}\n        env:\n          UV_PYTHON_PREFERENCE: only-managed\n",
        &[
            "a step of `installers` runs on the condition \"${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}\", which is none of the list",
            "the workflow holds the expression `${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}` outside the job `publish`, the one job that may hold it",
        ],
    ),
    (
        ATTEST_WITH_END,
        "            release-github/registry.v1.json\n          push-to-registry: true\n",
        &[
            "a step of `publish` gives its action {\"subject-path\":\"release-pypi/*\\nrelease-api/*\\nrelease-github/ordy-*.tar.xz\\nrelease-github/ordy-*.zip\\nrelease-github/ordy-*.release.json\\nrelease-github/*.schema.json\\nrelease-github/registry.v1.json\\n\",\"push-to-registry\":true}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        UPLOAD_WITH,
        "          packages-dir: release-pypi/\n          attestations: false\n",
        &[
            "a step of `publish` gives its action {\"packages-dir\":\"release-pypi/\",\"attestations\":false}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        UPLOAD_WITH,
        "          packages-dir: release-pypi/\n          attestations: true\n          skip-existing: true\n",
        &[
            "a step of `publish` gives its action {\"packages-dir\":\"release-pypi/\",\"attestations\":true,\"skip-existing\":true}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        UPLOAD_API_WITH,
        "          packages-dir: release-api/\n          attestations: true\n          skip-existing: true\n",
        &[
            "a step of `publish` gives its action {\"packages-dir\":\"release-api/\",\"attestations\":true,\"skip-existing\":true}, which is not the form of `with` that the list gives it",
        ],
    ),
];

/// How each step of the job `publish` runs, each changed or moved: the
/// checkout of the commit alone, of its whole history, and of two commits
/// in another job; what the GitHub release attaches not kept, kept after
/// the upload, and another path kept; a step on `always()`, one on
/// `!cancelled()`, and the job's condition and the condition of the step
/// that says how to finish an upload, each on the step that makes the
/// GitHub release, and the condition of that step taken away; the step that
/// makes the release named as the step that says how to finish, with its
/// condition; the step that refuses another commit moved after the upload;
/// `ordy-api`'s upload moved before `ordy`'s; and the keeping of an artefact that overwrites one, in another job, and
/// not in this one.
pub(super) const ITS_STEPS: [Planted; 16] = [
    (
        PUBLISH_CHECKOUT,
        "        with:\n          persist-credentials: false\n",
        &[
            "a step of `publish` gives its action {\"persist-credentials\":false}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        PUBLISH_CHECKOUT,
        "        with:\n          fetch-depth: 0\n          persist-credentials: false\n",
        &[
            "a step of `publish` gives its action {\"fetch-depth\":0,\"persist-credentials\":false}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        WINDOWS_ARM_CHECKOUT,
        "      WHEELS: release-in/windows\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          fetch-depth: 2\n          persist-credentials: false\n",
        &[
            "a step of `windows-arm` gives its action {\"fetch-depth\":2,\"persist-credentials\":false}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        KEEP_THEN_UPLOAD,
        "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n",
        &[
            "the job `publish` does not run the step \"Keep what the GitHub release attaches with the run\" before the step \"Upload the distribution ordy to Python's package index, by trusted publishing\", as its list orders them",
            "the job `publish` does not run the step \"Put the attestation beside what the release attaches\" before the step \"Keep what the GitHub release attaches with the run\", as its list orders them",
            "the job `publish` keeps no `release-github/` with the run between its step that attests and its step that uploads to Python's package index, where a person finishes a release that stopped from it",
        ],
    ),
    (
        KEEP_THEN_UPLOAD,
        "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n\n      - name: Keep what the GitHub release attaches with the run\n        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2\n        with:\n          name: release-github\n          path: release-github/\n          retention-days: 1\n          if-no-files-found: error\n          # A run attempt again meets the artefact of the attempt before.\n          overwrite: true\n",
        &[
            "the job `publish` does not run the step \"Keep what the GitHub release attaches with the run\" before the step \"Upload the distribution ordy to Python's package index, by trusted publishing\", as its list orders them",
            "the job `publish` keeps no `release-github/` with the run between its step that attests and its step that uploads to Python's package index, where a person finishes a release that stopped from it",
        ],
    ),
    (
        KEPT_PATH,
        "          path: release-pypi/\n",
        &[
            "a step of `publish` gives its action {\"name\":\"release-github\",\"path\":\"release-pypi/\",\"retention-days\":1,\"if-no-files-found\":\"error\",\"overwrite\":true}, which is not the form of `with` that the list gives it",
            "the job `publish` keeps no `release-github/` with the run between its step that attests and its step that uploads to Python's package index, where a person finishes a release that stopped from it",
        ],
    ),
    (
        UPLOAD_NAME,
        "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        if: ${{ always() }}\n",
        &[
            "the step \"Upload the distribution ordy to Python's package index, by trusted publishing\" of `publish` runs on `${{ always() }}`, which calls a status function, as the step \"Say how to finish an upload that stopped\" alone may, on `${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}`",
            "the step \"Upload the distribution ordy to Python's package index, by trusted publishing\" of `publish` runs on the condition \"${{ always() }}\", where it runs on none, and so only where every step before it passed",
        ],
    ),
    (
        ATTEST_NAME,
        "      - name: Attest each artefact's provenance\n        if: ${{ !cancelled() }}\n",
        &[
            "the step \"Attest each artefact's provenance\" of `publish` runs on `${{ !cancelled() }}`, which calls a status function, as the step \"Say how to finish an upload that stopped\" alone may, on `${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}`",
            "the step \"Attest each artefact's provenance\" of `publish` runs on the condition \"${{ !cancelled() }}\", where it runs on none, and so only where every step before it passed",
            "the workflow holds the expression `${{ !cancelled() }}`, which is none of the list",
        ],
    ),
    (
        RELEASE_NAME,
        "      - name: Make the GitHub release, a pre-release, and its tag last\n        if: ${{ inputs.publish && github.ref == 'refs/heads/main' }}\n",
        &[
            "the step \"Make the GitHub release, a pre-release, and its tag last\" of `publish` runs on the condition \"${{ inputs.publish && github.ref == 'refs/heads/main' }}\", where it runs on none, and so only where every step before it passed",
        ],
    ),
    (
        RELEASE_NAME,
        "      - name: Make the GitHub release, a pre-release, and its tag last\n        if: ${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}\n",
        &[
            "the step \"Make the GitHub release, a pre-release, and its tag last\" of `publish` runs on `${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}`, which calls a status function, as the step \"Say how to finish an upload that stopped\" alone may, on `${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}`",
            "the step \"Make the GitHub release, a pre-release, and its tag last\" of `publish` runs on the condition \"${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}\", where it runs on none, and so only where every step before it passed",
        ],
    ),
    (
        STOPPED,
        "      - name: Say how to finish an upload that stopped\n",
        &[
            "the step \"Say how to finish an upload that stopped\" of `publish` runs on the condition null, where it runs on \"${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}\" alone",
        ],
    ),
    (
        RELEASE_NAME,
        "      - name: Say how to finish an upload that stopped\n        if: ${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}\n",
        &[
            "the job `publish` does not run the step \"Say how to finish an upload that stopped\" before the step \"Make the GitHub release, a pre-release, and its tag last\", as its list orders them",
            "the job `publish` names two steps \"Say how to finish an upload that stopped\", where a list knows each step by its own name",
        ],
    ),
    (
        REFUSE_TO_UPLOAD,
        "      # As this commit holds them. A schema's name says that it is one: the\n      # registry is data, and its file has the name of its own schema's.\n      - name: Put the schemas and the registry beside what the release attaches\n        run: |\n          set -euo pipefail\n          for schema in crates/formats/schemas/*.json; do\n            cp \"$schema\" \"release-github/$(basename \"$schema\" .json).schema.json\"\n          done\n          cp crates/formats/registry.v1.json release-github/\n          ls -l release-github\n\n      - name: Write the release entry as JSON, and sum what the release attaches\n        run: |\n          set -euo pipefail\n          version=$(cat \"$RUNNER_TEMP/version\")\n          entry=\"releases/$version.toml\"\n          # The line that `cargo xtask release` printed, from the committed\n          # entry, by Python's own reader of TOML: no program that the run\n          # built runs here.\n          python3 -I - \"$entry\" > \"release-github/ordy-$version.release.json\" <<'EOF'\n          import json\n          import sys\n          import tomllib\n\n          with open(sys.argv[1], \"rb\") as file:\n              entry = tomllib.load(file)\n          changes = [\n              {key: change[key] for key in (\"name\", \"kind\", \"breaks\", \"surfaces\", \"text\")}\n              for change in entry.get(\"change\", [])\n          ]\n          line = json.dumps(\n              {\"format_version\": 1, \"version\": entry[\"version\"], \"day\": entry[\"day\"], \"changes\": changes},\n              ensure_ascii=False,\n              separators=(\",\", \":\"),\n          )\n          sys.stdout.write(line.replace(\"\\u2028\", \"\\\\u2028\").replace(\"\\u2029\", \"\\\\u2029\"))\n          EOF\n          stated=$(jq -r .version \"release-github/ordy-$version.release.json\")\n          if [ \"$stated\" != \"$version\" ]; then\n            echo \"::error title=release::$entry states the version '$stated', where the run is at $version\"\n            exit 1\n          fi\n          (cd release-github && sha256sum --binary ordy-* *.schema.json registry.v1.json > sha256.sum)\n          ls -l release-github\n\n      - name: Attest each artefact's provenance\n        id: attest\n        uses: actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8 # v4.2.2\n        with:\n          subject-path: |\n            release-pypi/*\n            release-api/*\n            release-github/ordy-*.tar.xz\n            release-github/ordy-*.zip\n            release-github/ordy-*.release.json\n            release-github/*.schema.json\n            release-github/registry.v1.json\n\n      - name: Put the attestation beside what the release attaches\n        env:\n          BUNDLE: ${{ steps.attest.outputs.bundle-path }}\n        run: |\n          set -euo pipefail\n          version=$(cat \"$RUNNER_TEMP/version\")\n          cp \"$BUNDLE\" \"release-github/ordy-$version.attestation.jsonl\"\n          ls -l release-github\n\n      # Before anything is published: once the index holds a file of the\n      # version, a person finishes the release by hand from this artefact,\n      # which holds every file that the GitHub release attaches.\n      - name: Keep what the GitHub release attaches with the run\n        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2\n        with:\n          name: release-github\n          path: release-github/\n          retention-days: 1\n          if-no-files-found: error\n          # A run attempt again meets the artefact of the attempt before.\n          overwrite: true\n\n      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n\n      - name: Refuse a commit that did not add the release entry of its version\n        run: |\n          set -euo pipefail\n          version=$(cat \"$RUNNER_TEMP/version\")\n          entry=\"releases/$version.toml\"\n          way=\"start the release from main right after the pull request that prepared the alpha lands, while that commit is the newest; where another has landed since, prepare the next alpha with cargo xtask release --alpha, and publish it once it lands\"\n          if ! git rev-parse --verify --quiet 'HEAD~1^{commit}' > /dev/null; then\n            echo \"::error title=release::the checkout holds no parent of the run's commit, so it cannot tell whether that commit added $entry: the checkout fetches two commits\"\n            exit 1\n          fi\n          if ! git cat-file -e \"HEAD:$entry\" 2> /dev/null; then\n            echo \"::error title=release::the run's commit holds no $entry, which cargo xtask release --alpha writes: $way\"\n            exit 1\n          fi\n          if git cat-file -e \"HEAD~1:$entry\" 2> /dev/null; then\n            echo \"::error title=release::$entry was added before the run's commit, so the entry and CHANGELOG.md would not say all that the commit holds: $way\"\n            exit 1\n          fi\n          waiting=$(git ls-tree --name-only HEAD changes/ | grep -v '^changes/\\.' || true)\n          if [ -n \"$waiting\" ]; then\n            echo \"::error title=release::the run's commit adds $entry while files of changes/ still wait, $(printf '%s\\n' \"$waiting\" | paste -sd ' ' -): they landed after the alpha was prepared, so it would ship their changes while the entry and CHANGELOG.md leave them out; prepare the next alpha from the current main with cargo xtask release --alpha, which gathers them, and publish it once it lands\"\n            exit 1\n          fi\n          echo \"The run's commit added $entry.\"\n",
        &[
            "the job `publish` does not run the step \"Refuse a commit that did not add the release entry of its version\" before the step \"Put the schemas and the registry beside what the release attaches\", as its list orders them",
        ],
    ),
    (
        LINUX_KEEP,
        "          name: linux\n          path: release-out\n          retention-days: 1\n          if-no-files-found: error\n          overwrite: true\n",
        &[
            "a step of `linux` gives its action {\"name\":\"linux\",\"path\":\"release-out\",\"retention-days\":1,\"if-no-files-found\":\"error\",\"overwrite\":true}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        KEEP_OVERWRITES,
        "          if-no-files-found: error\n",
        &[
            "a step of `publish` gives its action {\"name\":\"release-github\",\"path\":\"release-github/\",\"retention-days\":1,\"if-no-files-found\":\"error\"}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        UPLOADS_IN_ORDER,
        "      - name: Upload the distribution ordy-api to Python's package index, by trusted publishing\n        id: upload-api\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-api/\n          attestations: true\n\n      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n",
        &[
            "the job `publish` does not run the step \"Upload the distribution ordy to Python's package index, by trusted publishing\" before the step \"Upload the distribution ordy-api to Python's package index, by trusted publishing\", as its list orders them",
        ],
    ),
];

/// A fault planted in the workflow, with the conditions that the list
/// gives the steps of the job `publish` edited beside it, and the sentences
/// that the planted workflow gives.
pub(super) type Edited = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
    &'static [&'static str],
);

/// A status function on a step of the job `publish`, each with its list
/// edited to give it that condition: `Always()` in capitals on the upload,
/// and `success() || failure()` on the step that makes the GitHub release.
pub(super) const EDITED: [Edited; 2] = [
    (
        UPLOAD_NAME,
        "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        if: ${{ Always() }}\n",
        &[
            (
                "Say how to finish an upload that stopped",
                "${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}",
            ),
            (
                "Upload the distribution ordy to Python's package index, by trusted publishing",
                "${{ Always() }}",
            ),
        ],
        &[
            "the step \"Upload the distribution ordy to Python's package index, by trusted publishing\" of `publish` runs on `${{ Always() }}`, which calls a status function, as the step \"Say how to finish an upload that stopped\" alone may, on `${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}`",
        ],
    ),
    (
        RELEASE_NAME,
        "      - name: Make the GitHub release, a pre-release, and its tag last\n        if: ${{ success() || failure() }}\n",
        &[
            (
                "Say how to finish an upload that stopped",
                "${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}",
            ),
            (
                "Make the GitHub release, a pre-release, and its tag last",
                "${{ success() || failure() }}",
            ),
        ],
        &[
            "the step \"Make the GitHub release, a pre-release, and its tag last\" of `publish` runs on `${{ success() || failure() }}`, which calls a status function, as the step \"Say how to finish an upload that stopped\" alone may, on `${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}`",
        ],
    ),
];
