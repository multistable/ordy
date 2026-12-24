// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every step of the job `publish` of the release's workflow, in its
//! order: its name, or its action where it has no name; each key it
//! states beside its name and its script; and its script.

use crate::ci::release::scripts::publish::{
    GATHER_WHAT_IS_PUBLISHED_AND_REFUSE_A_VERSION_THAT_IS_NEITHER_A_RELEASE_NOR_AN_ALPHA_OR_WHOSE_TAG_STANDS,
    MAKE_THE_GITHUB_RELEASE_AND_ITS_TAG_LAST, PUT_THE_ATTESTATION_BESIDE_WHAT_THE_RELEASE_ATTACHES,
    PUT_THE_SCHEMAS_AND_THE_REGISTRY_BESIDE_WHAT_THE_RELEASE_ATTACHES,
    REFUSE_A_COMMIT_THAT_DID_NOT_ADD_THE_RELEASE_ENTRY_OF_ITS_VERSION,
    SAY_HOW_TO_FINISH_AN_UPLOAD_THAT_STOPPED,
    WRITE_THE_RELEASE_ENTRY_AS_JSON_AND_SUM_WHAT_THE_RELEASE_ATTACHES,
};
use crate::ci::table::Step;

/// Every step of the job `publish`, in the workflow's order.
pub(super) const STEPS: [Step; 18] = [
    Step {
        job: "publish",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.fetch-depth", "2"),
            ("with.persist-credentials", "false"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Fetch what the job linux built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            ("with.artifact-ids", "${{ needs.linux.outputs.artifact }}"),
            ("with.path", "release-in/linux"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Fetch what the job linux-arm built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            (
                "with.artifact-ids",
                "${{ needs.linux-arm.outputs.artifact }}",
            ),
            ("with.path", "release-in/linux-arm"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Fetch what the job macos-arm64 built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            (
                "with.artifact-ids",
                "${{ needs.macos-arm64.outputs.artifact }}",
            ),
            ("with.path", "release-in/macos-arm64"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Fetch what the job macos-x86_64 built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            (
                "with.artifact-ids",
                "${{ needs.macos-x86_64.outputs.artifact }}",
            ),
            ("with.path", "release-in/macos-x86_64"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Fetch what the job windows built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            ("with.artifact-ids", "${{ needs.windows.outputs.artifact }}"),
            ("with.path", "release-in/windows"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Fetch what the job installers built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            (
                "with.artifact-ids",
                "${{ needs.installers.outputs.artifact }}",
            ),
            ("with.path", "release-in/installers"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Gather what is published, and refuse a version that is neither a release nor an alpha, or whose tag stands",
        keys: &[],
        run: Some(
            GATHER_WHAT_IS_PUBLISHED_AND_REFUSE_A_VERSION_THAT_IS_NEITHER_A_RELEASE_NOR_AN_ALPHA_OR_WHOSE_TAG_STANDS,
        ),
    },
    Step {
        job: "publish",
        name: "Refuse a commit that did not add the release entry of its version",
        keys: &[],
        run: Some(REFUSE_A_COMMIT_THAT_DID_NOT_ADD_THE_RELEASE_ENTRY_OF_ITS_VERSION),
    },
    Step {
        job: "publish",
        name: "Put the schemas and the registry beside what the release attaches",
        keys: &[],
        run: Some(PUT_THE_SCHEMAS_AND_THE_REGISTRY_BESIDE_WHAT_THE_RELEASE_ATTACHES),
    },
    Step {
        job: "publish",
        name: "Write the release entry as JSON, and sum what the release attaches",
        keys: &[],
        run: Some(WRITE_THE_RELEASE_ENTRY_AS_JSON_AND_SUM_WHAT_THE_RELEASE_ATTACHES),
    },
    Step {
        job: "publish",
        name: "Attest each artefact's provenance",
        keys: &[
            ("id", "attest"),
            (
                "uses",
                "actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8",
            ),
            (
                "with.subject-path",
                "release-pypi/*\nrelease-api/*\nrelease-github/ordy-*.tar.xz\nrelease-github/ordy-*.zip\nrelease-github/ordy-*.release.json\nrelease-github/*.schema.json\nrelease-github/registry.v1.json\n",
            ),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Put the attestation beside what the release attaches",
        keys: &[("env.BUNDLE", "${{ steps.attest.outputs.bundle-path }}")],
        run: Some(PUT_THE_ATTESTATION_BESIDE_WHAT_THE_RELEASE_ATTACHES),
    },
    Step {
        job: "publish",
        name: "Keep what the GitHub release attaches with the run",
        keys: &[
            (
                "uses",
                "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            ),
            ("with.if-no-files-found", "error"),
            ("with.name", "release-github"),
            ("with.overwrite", "true"),
            ("with.path", "release-github/"),
            ("with.retention-days", "1"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Upload the distribution ordy to Python's package index, by trusted publishing",
        keys: &[
            ("id", "upload"),
            (
                "uses",
                "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086",
            ),
            ("with.attestations", "true"),
            ("with.packages-dir", "release-pypi/"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Upload the distribution ordy-api to Python's package index, by trusted publishing",
        keys: &[
            ("id", "upload-api"),
            (
                "uses",
                "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086",
            ),
            ("with.attestations", "true"),
            ("with.packages-dir", "release-api/"),
        ],
        run: None,
    },
    Step {
        job: "publish",
        name: "Say how to finish an upload that stopped",
        keys: &[
            ("env.UPLOADED", "${{ steps.upload.outcome }}"),
            (
                "if",
                "${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}",
            ),
        ],
        run: Some(SAY_HOW_TO_FINISH_AN_UPLOAD_THAT_STOPPED),
    },
    Step {
        job: "publish",
        name: "Make the GitHub release and its tag last",
        keys: &[("env.GH_TOKEN", "${{ github.token }}")],
        run: Some(MAKE_THE_GITHUB_RELEASE_AND_ITS_TAG_LAST),
    },
];
