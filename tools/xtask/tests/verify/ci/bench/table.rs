// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the benchmark, whole, as two tables, in the
//! form of the first workflow's (`../table.rs`): every step of its two jobs, with
//! its script and each key it states, and every other key and value. The
//! tests hold the workflow equal to them.

use super::scripts::{
    BUILD_THE_BENCHMARK, COMPARE_ORDY_WITH_IMPORT_LINTER_GRIMP_AND_TACH,
    INSTALL_CPYTHON_3_15_2_AND_COPY_ITS_STANDARD_LIBRARY, INSTALL_THE_PINNED_RUST_TOOLCHAIN,
    INSTALL_UV_FROM_ITS_RELEASE_S_ARCHIVE, RUN_THE_BENCHMARK,
};
use crate::ci::table::Step;

/// Every step of the workflow, in the workflow's order.
pub(super) const STEPS: [Step; 10] = [
    Step {
        job: "parse",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.persist-credentials", "false"),
        ],
        run: None,
    },
    Step {
        job: "parse",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "parse",
        name: "Install uv from its release's archive",
        keys: &[],
        run: Some(INSTALL_UV_FROM_ITS_RELEASE_S_ARCHIVE),
    },
    Step {
        job: "parse",
        name: "Install CPython 3.15.2 and copy its standard library",
        keys: &[],
        run: Some(INSTALL_CPYTHON_3_15_2_AND_COPY_ITS_STANDARD_LIBRARY),
    },
    Step {
        job: "parse",
        name: "Build the benchmark",
        keys: &[],
        run: Some(BUILD_THE_BENCHMARK),
    },
    Step {
        job: "parse",
        name: "Run the benchmark",
        keys: &[],
        run: Some(RUN_THE_BENCHMARK),
    },
    Step {
        job: "parse",
        name: "Keep the reports",
        keys: &[
            (
                "uses",
                "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            ),
            ("with.if-no-files-found", "error"),
            ("with.name", "bench-reports"),
            ("with.path", "bench-reports"),
            ("with.retention-days", "1"),
        ],
        run: None,
    },
    Step {
        job: "compare",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.persist-credentials", "false"),
        ],
        run: None,
    },
    Step {
        job: "compare",
        name: "Compare ordy with import-linter, grimp and Tach",
        keys: &[],
        run: Some(COMPARE_ORDY_WITH_IMPORT_LINTER_GRIMP_AND_TACH),
    },
    Step {
        job: "compare",
        name: "Keep the results",
        keys: &[
            ("if", "${{ always() }}"),
            (
                "uses",
                "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            ),
            ("with.if-no-files-found", "error"),
            ("with.name", "compare-results"),
            ("with.path", "compare-results"),
            ("with.retention-days", "1"),
        ],
        run: None,
    },
];

/// Every key of the workflow outside its jobs' steps, with its value, by key.
pub(super) const REST: [(&str, &str); 11] = [
    ("env.CARGO_INCREMENTAL", "0"),
    ("env.CARGO_TERM_COLOR", "never"),
    ("jobs.compare.permissions.contents", "read"),
    ("jobs.compare.runs-on", "ubuntu-24.04"),
    ("jobs.compare.timeout-minutes", "90"),
    ("jobs.parse.permissions.contents", "read"),
    ("jobs.parse.runs-on", "ubuntu-24.04"),
    ("jobs.parse.timeout-minutes", "30"),
    ("name", "bench"),
    ("on.workflow_dispatch", "null"),
    ("permissions", "{}"),
];
