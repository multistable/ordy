// SPDX-License-Identifier: MIT OR Apache-2.0
//! The versions that the job `publish` takes: a release, `MAJOR.MINOR.PATCH`,
//! and an alpha, `MAJOR.MINOR.PATCH-alpha.N`, and no other. The step that
//! gathers what is published tells the two apart, and writes what differs
//! for the steps after it; the step that makes the GitHub release makes an
//! alpha's a pre-release, as it always has, and a release's no
//! pre-release. This file runs those steps, and the one that says
//! how to finish an upload that stopped, as the committed workflow holds
//! them, under bash, with a stand-in `git` and `gh` first on the path, over
//! the files that the jobs before would have built.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::whole::script_of_publish;

/// The step that gathers what is published.
const GATHER: &str = "Gather what is published, and refuse a version that is neither a release nor an alpha, or whose tag stands";

/// The step that says how to finish an upload that stopped.
const FINISH: &str = "Say how to finish an upload that stopped";

/// The step that makes the GitHub release.
const MAKE: &str = "Make the GitHub release and its tag last";

/// The repository that a run names.
const REPOSITORY: &str = "example/ordy";

/// The commit that a run builds.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// The notes of an alpha's GitHub release, as they have always been.
const ALPHA_NOTES: &str = "An alpha of ordy: it promises nothing beyond what its reference pages state, and every surface is in preview. CHANGELOG.md says what it changed, and docs/versioning.md what an alpha promises.";

/// The notes of a release's GitHub release, in two sentences.
const RELEASE_NOTES: &str = "A release of ordy: its stable surfaces are promised as docs/versioning.md says. CHANGELOG.md says what it changed.";

/// The SHA-256 of an empty file, which each archive of [`built`] is.
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// The stand-in for `git` and for `gh`: it writes its name and each word
/// that it was given, one to a line, then a blank line, to the file that
/// `CALLED` names; `git` then ends with 2, as `git ls-remote --exit-code`
/// does where no tag matches, and `gh` ends well, but where the word after
/// `release` is the one that `FAIL` names: it then fails, as a call that
/// GitHub refused does.
const STAND_IN: &str = "#!/bin/sh\n{ printf '%s\\n' \"${0##*/}\" \"$@\"; echo; } >> \"$CALLED\"\n[ \"${0##*/}\" = git ] && exit 2\n[ \"$2\" = \"$FAIL\" ] && exit 1\nexit 0\n";

/// The platform tags of the eight wheels of each distribution, each in the
/// folder of the job that builds it.
const WHEELS: [(&str, &str); 8] = [
    ("linux", "manylinux_2_17_x86_64"),
    ("linux", "musllinux_1_2_x86_64"),
    ("linux-arm", "manylinux_2_17_aarch64"),
    ("linux-arm", "musllinux_1_2_aarch64"),
    ("macos-arm64", "macosx_11_0_arm64"),
    ("macos-x86_64", "macosx_10_12_x86_64"),
    ("windows", "win_amd64"),
    ("windows", "win_arm64"),
];

/// The program's six archives, each in the folder of the job that builds
/// it, in the order of their names.
const ARCHIVES: [(&str, &str); 6] = [
    ("macos-arm64", "ordy-aarch64-apple-darwin.tar.xz"),
    ("windows", "ordy-aarch64-pc-windows-msvc.zip"),
    ("linux-arm", "ordy-aarch64-unknown-linux-musl.tar.xz"),
    ("macos-x86_64", "ordy-x86_64-apple-darwin.tar.xz"),
    ("windows", "ordy-x86_64-pc-windows-msvc.zip"),
    ("linux", "ordy-x86_64-unknown-linux-musl.tar.xz"),
];

/// A run's folders: the checkout where each step runs, its `RUNNER_TEMP`,
/// the folder of the stand-ins, the file that they write to and the run's
/// summary.
struct Run {
    work: PathBuf,
    temp: PathBuf,
    bin: PathBuf,
    called: PathBuf,
    summary: PathBuf,
}

/// Makes, under `root`, a run at `version`, whose dist manifest states it,
/// with what the jobs before would have built under the version in
/// Python's spelling, each file empty: both distributions' wheels and
/// source distributions, the free-threaded wheel, and the archives, which
/// dist's `sha256.sum` sums.
fn built(root: &Path, version: &str) -> Run {
    let py = version.replace("-alpha.", "a");
    let folder = root.join(version);
    let run = Run {
        work: folder.join("work"),
        temp: folder.join("temp"),
        bin: folder.join("bin"),
        called: folder.join("called"),
        summary: folder.join("summary.md"),
    };
    let _ = fs::remove_dir_all(&folder);
    let written = |name: &str, text: &str| {
        let file = run.work.join("release-in").join(name);
        file.parent()
            .is_some_and(|parent| fs::create_dir_all(parent).is_ok())
            && fs::write(file, text).is_ok()
    };
    assert!(fs::create_dir_all(&run.temp).is_ok());
    assert!(fs::create_dir_all(&run.bin).is_ok());
    for name in ["git", "gh"] {
        let file = run.bin.join(name);
        assert!(fs::write(&file, STAND_IN).is_ok());
        assert!(fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).is_ok());
    }
    assert!(written(
        "installers/dist-manifest-global.json",
        &format!(r#"{{"releases":[{{"app_name":"ordy","app_version":"{version}"}}]}}"#),
    ));
    for (system, tag) in WHEELS {
        assert!(written(
            &format!("{system}/ordy-{py}-py3-none-{tag}.whl"),
            ""
        ));
        assert!(written(
            &format!("{system}/ordy_api-{py}-cp311-abi3-{tag}.whl"),
            ""
        ));
    }
    assert!(written(
        &format!("linux/ordy_api-{py}-cp315-cp315t-manylinux_2_17_x86_64.whl"),
        ""
    ));
    assert!(written(&format!("linux/ordy-{py}.tar.gz"), ""));
    assert!(written(&format!("linux/ordy_api-{py}.tar.gz"), ""));
    let mut sums = String::new();
    for (system, archive) in ARCHIVES {
        assert!(written(&format!("{system}/{archive}"), ""));
        sums.push_str(&[EMPTY, " *", archive, "\n"].concat());
    }
    assert!(written("installers/sha256.sum", &sums));
    run
}

/// Returns each file that the step that gathers writes in `RUNNER_TEMP`
/// for a run at `version`, a release or an alpha, with what it holds, in
/// the order of their names: what the steps after it read, and what a test
/// of a later step writes in its place.
pub(super) fn written(version: &str) -> Vec<(&'static str, String)> {
    let (kind, prepare, mark, marked, notes) = if version.contains("-alpha.") {
        (
            "alpha",
            "cargo xtask release --alpha",
            "--prerelease",
            "a pre-release",
            ALPHA_NOTES,
        )
    } else {
        (
            "release",
            "cargo xtask release",
            "--prerelease=false",
            "no pre-release",
            RELEASE_NOTES,
        )
    };
    vec![
        ("kind", kind.to_owned()),
        ("mark", mark.to_owned()),
        ("marked", marked.to_owned()),
        ("notes", notes.to_owned()),
        ("prepare", prepare.to_owned()),
        ("py", version.replace("-alpha.", "a")),
        ("version", version.to_owned()),
    ]
}

/// Returns each file of `folder`, with what it holds less its one line's
/// end, in the order of their names.
fn files(folder: &Path) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            let text = fs::read_to_string(entry.path()).unwrap_or_default();
            (
                entry.file_name().to_string_lossy().into_owned(),
                text.strip_suffix('\n').unwrap_or(&text).to_owned(),
            )
        })
        .collect();
    found.sort();
    found
}

/// Returns what [`written`] gives for `version`, in the form of [`files`].
fn owned(version: &str) -> Vec<(String, String)> {
    written(version)
        .into_iter()
        .map(|(name, text)| (name.to_owned(), text))
        .collect()
}

/// Returns how the step named `name` ended, what it printed, and what the
/// stand-ins wrote, run as the workflow runs it, under bash, in the run
/// `run`, with `uploaded` as the outcome of the upload of `ordy`.
fn step(run: &Run, name: &str, uploaded: &str) -> (bool, String, String) {
    ran(run, name, uploaded, "")
}

/// Returns what [`step`] returns of the step that makes the GitHub release,
/// once both uploads passed, with a `gh` that fails at `at`, `create` or
/// `edit`.
fn failing(run: &Run, at: &str) -> (bool, String, String) {
    ran(run, MAKE, "success", at)
}

/// Returns what [`step`] returns, with a `gh` that fails at `failing`, or
/// at no call where it is empty.
fn ran(run: &Run, name: &str, uploaded: &str, failing: &str) -> (bool, String, String) {
    let _ = fs::remove_file(&run.called);
    let path = format!(
        "{}:{}",
        run.bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let ended = Command::new("bash")
        .args(["--noprofile", "--norc", "-eo", "pipefail", "-c"])
        .arg(script_of_publish(name))
        .current_dir(&run.work)
        .env("PATH", path)
        .env("LC_ALL", "C")
        .env("CALLED", &run.called)
        .env("RUNNER_TEMP", &run.temp)
        .env("GITHUB_REPOSITORY", REPOSITORY)
        .env("GITHUB_SHA", COMMIT)
        .env("GITHUB_STEP_SUMMARY", &run.summary)
        .env("UPLOADED", uploaded)
        .env("FAIL", failing)
        .output();
    let called = fs::read_to_string(&run.called).unwrap_or_default();
    ended.map_or_else(
        |_| (false, "bash did not start".to_owned(), called.clone()),
        |output| {
            (
                output.status.success(),
                String::from_utf8_lossy(&output.stdout).into_owned(),
                called.clone(),
            )
        },
    )
}

/// Returns the words that `git` is given where the step that gathers asks
/// whether the tag of `version` stands.
fn asked(version: &str) -> String {
    format!(
        "git\nls-remote\n--exit-code\n--tags\nhttps://github.com/{REPOSITORY}.git\nrefs/tags/v{version}\n\n"
    )
}

/// Returns the words that `gh` is given where the GitHub release of
/// `version` is made with `mark` and `notes`, and then published.
fn made(version: &str, mark: &str, notes: &str) -> String {
    let archives = ARCHIVES
        .iter()
        .map(|(_, archive)| ["release-github/", archive, "\n"].concat())
        .collect::<String>();
    format!(
        "gh\nrelease\ncreate\nv{version}\n{archives}--repo\n{REPOSITORY}\n--target\n{COMMIT}\n--draft\n{mark}\n--title\nordy {version}\n--notes\n{notes}\n\ngh\nrelease\nedit\nv{version}\n--repo\n{REPOSITORY}\n--draft=false\n\n"
    )
}

/// Returns the summary of a run that published `version`, its GitHub
/// release `marked`.
fn summary(version: &str, marked: &str) -> String {
    format!(
        "## ordy {version}, published\n\nThe distributions ordy and ordy-api went to Python's package index, and the GitHub release v{version}, {marked}, holds the program's archives, its release entry as JSON, the formats' schemas, the registry, their checksums and their attestation. Its tag, made last, names {COMMIT}.\n"
    )
}

/// Returns each way that the step that makes the GitHub release of
/// `version`, spelt `py` in Python's spelling, stops once both uploads
/// passed, fixed forward with the next of its `kind`: where `gh` fails at
/// `create`, after one call, and where it fails at `edit`, after two; each
/// with the line that the step prints.
fn stopped(version: &str, py: &str, kind: &str) -> [(&'static str, usize, String); 2] {
    let spent = |first: &str, second: &str| {
        format!(
            "::error title=release::{first} Python's package index holds ordy {py} and ordy-api {py}, so {py} is spent, and no run can finish the release, since the index refuses a file that it holds: within a day, while the run keeps its artefacts, {second}; or fix forward with the next {kind}, and yank {py} on the index.\n"
        )
    };
    [
        (
            "create",
            1,
            spent(
                &format!("The draft of the GitHub release v{version} was not made whole."),
                "make it whole by hand from the artefact release-github, which holds every file that it attaches, and publish it",
            ),
        ),
        (
            "edit",
            2,
            spent(
                &format!(
                    "The draft of the GitHub release v{version} holds every asset, and was not published."
                ),
                &format!("publish it by hand: gh release edit v{version} --draft=false"),
            ),
        ),
    ]
}

/// Returns what the step that says how to finish prints where `ordy`'s
/// upload passed and `ordy-api`'s stopped, at `version`, spelt `py` in
/// Python's spelling, its GitHub release `marked`, fixed forward with the
/// next of its `kind`.
fn finish(version: &str, py: &str, marked: &str, kind: &str) -> String {
    format!(
        "::error title=release::ordy {py} is on Python's package index, and the upload of ordy-api {py} after it stopped, as it does where the index holds no trusted publisher for ordy-api: no GitHub release was made. {py} is spent, and no run can finish the release, since the index refuses a file that it holds: within a day, while the run keeps its artefacts, finish it by hand, the files that the index lacks from the artefacts of the jobs that built them, then the GitHub release v{version}, {marked}, from the artefact release-github, which holds every file that it attaches; or fix forward with the next {kind}, and yank {py} on the index. By hand, ordy-api's files go up with a token of the owner's account on the index, with no attestation, and make the project where it does not stand yet.\n"
    )
}

/// A release is gathered under its own spelling, and made no pre-release.
///
/// Scenario: a run at `0.1.0`, with what the jobs before would have built
/// under `0.1.0`; the step that gathers runs, then the step that says how
/// to finish, as where `ordy-api`'s upload stopped, then the step that
/// makes the GitHub release, first with a `gh` that fails at `create`,
/// then with one that fails at `edit`, and then with one that fails at
/// neither.
///
/// Expected behavior:
/// - the step that gathers passes, and asks `git` whether the tag `v0.1.0`
///   stands;
/// - the step that says how to finish names `0.1.0` in Python's spelling,
///   which is the same, and the GitHub release as no pre-release, to fix
///   forward with the next release;
/// - where `gh` fails at `create`, the step stops after that one call, and
///   says that the draft of `v0.1.0` was not made whole, that `0.1.0` is
///   spent, and to make it whole by hand from the artefact `release-github`
///   and publish it, or to fix forward with the next release; where it
///   fails at `edit`, after both calls, that the draft holds every asset
///   and was not published, and to publish it by hand; neither writes the
///   summary;
/// - with a `gh` that fails at neither, the step passes: it makes the draft
///   `v0.1.0` with the six archives, marked `--prerelease=false`, whose
///   notes say in two sentences that its stable surfaces are promised as
///   `docs/versioning.md` says and that `CHANGELOG.md` says what it
///   changed, then publishes it; the summary calls it no pre-release;
/// - what the step that gathers wrote for the steps after it is the table
///   of [`written`]: `0.1.0`, `release`, `cargo xtask release`,
///   `--prerelease=false`, the mark in words and the notes.
#[test]
fn a_release_is_gathered_under_its_own_spelling_and_made_no_pre_release() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-versions");
    let run = built(&root, "0.1.0");

    let gathered = step(&run, GATHER, "success");
    assert!(gathered.0, "{}", gathered.1);
    assert_eq!(gathered.2, asked("0.1.0"));
    assert_eq!(
        step(&run, FINISH, "success"),
        (
            false,
            finish("0.1.0", "0.1.0", "no pre-release", "release"),
            String::new()
        )
    );
    for (at, calls, said) in stopped("0.1.0", "0.1.0", "release") {
        let (passed, printed, called) = failing(&run, at);
        assert_eq!(
            (passed, printed, called.matches("gh\nrelease\n").count()),
            (false, said, calls),
            "{at}"
        );
    }
    assert!(!run.summary.exists());
    assert_eq!(
        step(&run, MAKE, "success"),
        (
            true,
            String::new(),
            made("0.1.0", "--prerelease=false", RELEASE_NOTES)
        )
    );
    assert_eq!(
        fs::read_to_string(&run.summary).ok(),
        Some(summary("0.1.0", "no pre-release"))
    );
    assert_eq!(files(&run.temp), owned("0.1.0"));
}

/// An alpha is gathered under Python's spelling, and made a pre-release,
/// as it always was.
///
/// Scenario: a run at `0.1.0-alpha.13`, with what the jobs before would
/// have built under `0.1.0a13`; the three steps run as for a release, the
/// last with a `gh` that fails at `create`, then at `edit`, then at neither.
///
/// Expected behavior:
/// - the step that gathers passes, and asks `git` whether the tag
///   `v0.1.0-alpha.13` stands;
/// - the step that says how to finish names `0.1.0a13`, and the GitHub
///   release as a pre-release, to fix forward with the next alpha;
/// - where `gh` fails at `create`, and then at `edit`, the step stops after
///   one call and after two, as for a release, naming `0.1.0a13` and to fix
///   forward with the next alpha; neither writes the summary;
/// - with a `gh` that fails at neither, the step gives `gh` the very words that
///   it gave an alpha before a release could be published: the draft with
///   the six archives, a pre-release, with the alpha's notes, then
///   published; the summary calls it a pre-release;
/// - what the step that gathers wrote for the steps after it is the table
///   of [`written`]: `0.1.0a13`, `alpha`, `cargo xtask release --alpha`,
///   `--prerelease`, the mark in words and the notes.
#[test]
fn an_alpha_is_gathered_under_python_s_spelling_and_made_a_pre_release_as_it_always_was() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-versions");
    let run = built(&root, "0.1.0-alpha.13");

    let gathered = step(&run, GATHER, "success");
    assert!(gathered.0, "{}", gathered.1);
    assert_eq!(gathered.2, asked("0.1.0-alpha.13"));
    assert_eq!(
        step(&run, FINISH, "success"),
        (
            false,
            finish("0.1.0-alpha.13", "0.1.0a13", "a pre-release", "alpha"),
            String::new()
        )
    );
    for (at, calls, said) in stopped("0.1.0-alpha.13", "0.1.0a13", "alpha") {
        let (passed, printed, called) = failing(&run, at);
        assert_eq!(
            (passed, printed, called.matches("gh\nrelease\n").count()),
            (false, said, calls),
            "{at}"
        );
    }
    assert!(!run.summary.exists());
    assert_eq!(
        step(&run, MAKE, "success"),
        (
            true,
            String::new(),
            made("0.1.0-alpha.13", "--prerelease", ALPHA_NOTES)
        )
    );
    assert_eq!(
        fs::read_to_string(&run.summary).ok(),
        Some(summary("0.1.0-alpha.13", "a pre-release"))
    );
    assert_eq!(files(&run.temp), owned("0.1.0-alpha.13"));
}

/// Every version that is neither a release nor an alpha is refused before
/// anything is asked or written.
///
/// Scenario: a run at each of `0.1.0-beta.1`, `0.1.0-rc.1`, `v0.1.0` and
/// `0.1`; the step that gathers runs, then the step that makes the GitHub
/// release, as though the job went on.
///
/// Expected behavior:
/// - the step that gathers is refused: it says that the run is at that
///   version, and that the job publishes nothing but a release or an alpha,
///   each by its form; it asks `git` nothing and writes nothing for the
///   steps after it;
/// - the step that makes the GitHub release stops, finding nothing written,
///   and gives `gh` nothing.
#[test]
fn every_version_that_is_neither_a_release_nor_an_alpha_is_refused_before_anything_is_asked() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-versions");

    for version in ["0.1.0-beta.1", "0.1.0-rc.1", "v0.1.0", "0.1"] {
        let run = built(&root, version);
        assert_eq!(
            step(&run, GATHER, "success"),
            (
                false,
                format!(
                    "::error title=release::the run is at '{version}', and this job publishes nothing but a release, MAJOR.MINOR.PATCH, or an alpha, MAJOR.MINOR.PATCH-alpha.N, as docs/versioning.md says\n"
                ),
                String::new()
            ),
            "{version}"
        );
        assert_eq!(
            fs::read_dir(&run.temp).map(Iterator::count).ok(),
            Some(0),
            "{version}"
        );
        assert_eq!(
            step(&run, MAKE, "success"),
            (false, String::new(), String::new()),
            "{version}"
        );
    }
}
