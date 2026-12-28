// SPDX-License-Identifier: MIT OR Apache-2.0
//! What runs every test whatever the graph says, as data: the default inputs in their four groups, and the `setup.py` that is a module and no build file; the ceiling; and how long a recording stays fresh (3.2, 3.6 and 6.6 of `docs/spec/impact.md`).

use graph::{Graph, Role};

/// The share of the suite that a narrowed selection may owe, as a fraction:
/// one half. A selection that owes more is everything.
pub const CEILING: (usize, usize) = (1, 2);

/// How long after a recording's commit a base's commit may be made for the
/// recording to be fresh for it, in seconds: 72 hours.
pub const FRESH_FOR: i64 = 72 * 60 * 60;

/// A group of the default inputs, the paths that every test may depend on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// The lock files of Python's packaging tools.
    Lock,
    /// The files that state a project, its build and its toolchain.
    Toolchain,
    /// The files that state how the tests run.
    Tests,
    /// The files of a continuous integration service.
    Ci,
}

impl Group {
    /// Every group, in the order of the page.
    pub const ALL: [Self; 4] = [Self::Lock, Self::Toolchain, Self::Tests, Self::Ci];

    /// Returns the group whose word is `name`, or none where no group's is.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|group| group.name() == name)
    }

    /// Returns the group's word.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lock => "lock",
            Self::Toolchain => "toolchain",
            Self::Tests => "tests",
            Self::Ci => "ci",
        }
    }
}

/// The default inputs, group by group: a file's name, in any folder, where
/// `*` stands for any text; or, ending with `/`, every path beneath a run of
/// folders of those names, in any folder.
const INPUTS: [(Group, &[&str]); 4] = [
    (
        Group::Lock,
        &[
            "uv.lock",
            "poetry.lock",
            "pdm.lock",
            "Pipfile.lock",
            "pylock.toml",
            "pylock.*.toml",
            "requirements*.txt",
            "constraints*.txt",
        ],
    ),
    (
        Group::Toolchain,
        &[
            "pyproject.toml",
            "setup.py",
            "setup.cfg",
            "Pipfile",
            "uv.toml",
            ".python-version",
            ".tool-versions",
            "mise.toml",
        ],
    ),
    (
        Group::Tests,
        &[
            "pytest.ini",
            ".pytest.ini",
            "pytest.toml",
            ".pytest.toml",
            "tox.ini",
            "noxfile.py",
        ],
    ),
    (
        Group::Ci,
        &[
            ".github/workflows/",
            ".github/actions/",
            ".gitlab-ci.yml",
            ".circleci/",
            "azure-pipelines.yml",
            ".buildkite/",
            "Jenkinsfile",
        ],
    ),
];

/// Returns the group of the default inputs that `path`, a path from the
/// repository's top, is in; none where it is in none.
#[must_use]
pub fn group(path: &str) -> Option<Group> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let within = format!("/{path}");
    INPUTS.iter().find_map(|(group, entries)| {
        let held = entries.iter().any(|entry| match entry.strip_suffix('/') {
            Some(folders) => within.contains(&format!("/{folders}/")),
            None => named(name, entry),
        });
        held.then_some(*group)
    })
}

/// The packages whose import makes a file named `setup.py` a build file:
/// `numpy` for its `distutils`, since the graph names a package outside the
/// codebase by its import root alone.
const BUILDERS: [&str; 4] = ["setuptools", "distutils", "skbuild", "numpy"];

/// Returns whether `graph` holds `path` as a module that only shares a
/// build file's name: a file named `setup.py` below the repository's top,
/// beside an `__init__.py`, with no edge into `setuptools`, `distutils`,
/// `skbuild` or `numpy`, a package outside the codebase or a file of it, of any hop
/// word (3.6 of `docs/spec/impact.md`).
#[must_use]
pub fn module<R: Role>(graph: &Graph<'_, R>, path: &str) -> bool {
    let (Some(folder), Some(file)) = (path.strip_suffix("setup.py"), graph.file(path)) else {
        return false;
    };
    let builds = |name: Option<&str>| {
        name.and_then(|name| name.split('.').next())
            .is_some_and(|root| BUILDERS.contains(&root))
    };
    folder.ends_with('/')
        && graph.file(&format!("{folder}__init__.py")).is_some()
        && !graph
            .externals_from(file)
            .any(|edge| builds(graph.import_root(edge.package)))
        && !graph
            .edges_from(file)
            .any(|edge| builds(graph.module(edge.to)))
}

/// Returns whether `name` is what `entry` writes, its one `*` standing for
/// any text.
fn named(name: &str, entry: &str) -> bool {
    match entry.split_once('*') {
        Some((before, after)) => {
            name.len() >= before.len() + after.len()
                && name.starts_with(before)
                && name.ends_with(after)
        }
        None => name == entry,
    }
}

/// Returns whether a selection that owes `owed` tests of a suite of `suite`
/// passes the ceiling's share of it, `ceiling` as a fraction: [`CEILING`]
/// where the repository states none.
#[must_use]
pub const fn passes(owed: usize, suite: usize, ceiling: (usize, usize)) -> bool {
    owed.saturating_mul(ceiling.1) > suite.saturating_mul(ceiling.0)
}

/// Returns whether a recording whose commit was made at `recorded` is fresh
/// for a base whose commit was made at `base`, both in seconds as the
/// history records them: the base was made at most `bound` seconds after
/// it, [`FRESH_FOR`] where the repository states none.
#[must_use]
pub const fn fresh(recorded: i64, base: i64, bound: i64) -> bool {
    base.saturating_sub(recorded) <= bound
}
