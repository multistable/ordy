// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profiles that the rendering's tests make: one of a few files, what was not read whole, a package, two roots with a root dropped and a project passed over, and a profile with one of each part.

/// Returns a profile that `ordy 1.2.3` wrote of the files as they stand: `source` source files and `test` test files, read under the top, inferred, with no project passed over and no statement naming anything outside the graph, with `cycles` cycles whose largest holds `largest` and none that only possible edges close, what is `unread`, and no call whose name its file does not work out.
pub(super) fn profile(
    (source, test): (u64, u64),
    cycles: u64,
    largest: &[String],
    unread: formats::Unread,
) -> formats::Profile {
    formats::Profile {
        producer: "ordy 1.2.3".to_owned(),
        revision: formats::Revision::Working,
        digest: "0".repeat(64),
        files: formats::Files {
            source,
            test,
            through_links: 0,
        },
        roots: formats::Roots {
            used: formats::Bounded::of(vec![top()]),
            dropped: formats::Bounded::of(Vec::new()),
            passed_over: formats::Bounded::of(Vec::new()),
            by_project: formats::Bounded::of(vec![project(None, vec![top()], Vec::new(), None)]),
        },
        imports: formats::Imports {
            external: formats::External {
                statements: 0,
                standard_library: none_of_the_library(),
                packages: formats::Bounded::of(Vec::new()),
            },
            missing: formats::Missing {
                statements: 0,
                names: 0,
            },
            several: formats::Several { names: 0 },
        },
        cycles: formats::Cycles {
            count: cycles,
            largest: (cycles > 0).then(|| formats::Listed::of(largest)),
            possible: formats::Possible {
                count: 0,
                largest: None,
            },
        },
        unread,
        unresolved: formats::Bounded::of(Vec::new()),
        impact: None,
        assumed: None,
    }
}

/// Returns the top as a root inferred.
pub(super) fn top() -> formats::UsedRoot {
    formats::UsedRoot {
        folder: ".".to_owned(),
        source: formats::RootSource::Inferred,
    }
}

/// Returns the project of the list by project whose file is `file`, none for the top that holds none, whose own roots are `used`, which dropped `dropped` and was passed over for `why`.
pub(super) fn project(
    file: Option<&str>,
    used: Vec<formats::UsedRoot>,
    dropped: Vec<formats::DroppedRoot>,
    why: Option<formats::Why>,
) -> formats::Project {
    formats::Project {
        file: file.map(str::to_owned),
        used: formats::Bounded::of(used),
        dropped: formats::Bounded::of(dropped),
        why,
    }
}

/// Returns `profile`, rooted at the top, inferred, with `dropped` as its roots dropped, each stated by the top's `pyproject.toml`, whose project the list by project names with them.
pub(super) fn dropping(
    mut profile: formats::Profile,
    dropped: Vec<formats::DroppedRoot>,
) -> formats::Profile {
    profile.roots.by_project = formats::Bounded::of(vec![project(
        Some("pyproject.toml"),
        vec![top()],
        dropped.clone(),
        None,
    )]);
    profile.roots.dropped = formats::Bounded::of(dropped);
    profile
}

/// Returns the two totals of the standard library where no package is of it.
pub(super) const fn none_of_the_library() -> formats::StandardLibrary {
    formats::StandardLibrary {
        packages: 0,
        statements: 0,
    }
}

/// Returns the links at `paths` as links left out, each as leading outside the tree.
pub(super) fn outside(paths: &[String]) -> formats::Bounded<formats::LeftLink> {
    let left = |path: &String| formats::LeftLink {
        path: path.clone(),
        why: formats::NotThrough::Outside,
    };
    formats::Bounded::of(paths.iter().map(left).collect())
}

/// Returns what was not read whole: the files at `not_admitted` and at `capped`; nothing left out, and the reading of the tree's links not cut at the bound.
pub(super) fn unread(not_admitted: &[String], capped: &[String]) -> formats::Unread {
    formats::Unread {
        not_admitted: formats::Listed::of(not_admitted),
        capped: formats::Listed::of(capped),
        left_out: formats::LeftOut {
            links: formats::Bounded::of(Vec::new()),
            nested: formats::Listed::of(&[]),
            environments: formats::Listed::of(&[]),
            not_text: formats::Listed::of(&[]),
        },
        cut_at_bound: false,
    }
}

/// Returns the package `name`, named by `statements` statements, which is not of the standard library.
pub(super) fn package(name: &str, statements: u64) -> formats::Package {
    formats::Package {
        name: name.to_owned(),
        statements,
        standard_library: false,
    }
}

/// Returns the roots `src`, stated by `pyproject.toml`, and `lib`, inferred, with `plugins`, stated by `pyproject.toml`, dropped, and `lib/pyproject.toml` passed over for its invalid file, `no TOML`.
pub(super) fn two_roots() -> formats::Roots {
    let src = formats::UsedRoot {
        folder: "src".to_owned(),
        source: formats::RootSource::Stated {
            file: "pyproject.toml".to_owned(),
        },
    };
    let lib = formats::UsedRoot {
        folder: "lib".to_owned(),
        source: formats::RootSource::Inferred,
    };
    let plugins = formats::DroppedRoot {
        folder: "plugins".to_owned(),
        file: "pyproject.toml".to_owned(),
        judged: None,
    };
    let invalid = formats::Why::Invalid {
        detail: "no TOML".to_owned(),
    };
    formats::Roots {
        used: formats::Bounded::of(vec![src.clone(), lib.clone()]),
        dropped: formats::Bounded::of(vec![plugins.clone()]),
        passed_over: formats::Bounded::of(vec![formats::PassedOver {
            file: "lib/pyproject.toml".to_owned(),
            why: invalid.clone(),
        }]),
        by_project: formats::Bounded::of(vec![
            project(Some("pyproject.toml"), vec![src], vec![plugins], None),
            project(
                Some("lib/pyproject.toml"),
                vec![lib],
                Vec::new(),
                Some(invalid),
            ),
        ]),
    }
}

/// Returns `profile` with its top's project passed over for a form that is not read, one statement into the one package `requests`, and one statement writing one missing import.
pub(super) fn singular(mut profile: formats::Profile) -> formats::Profile {
    let form = formats::Why::Form {
        detail: "`setup.py` stands beside the file".to_owned(),
    };
    profile.roots.passed_over = formats::Bounded::of(vec![formats::PassedOver {
        file: "pyproject.toml".to_owned(),
        why: form.clone(),
    }]);
    profile.roots.by_project = formats::Bounded::of(vec![project(
        Some("pyproject.toml"),
        vec![top()],
        Vec::new(),
        Some(form),
    )]);
    profile.imports = formats::Imports {
        external: formats::External {
            statements: 1,
            standard_library: none_of_the_library(),
            packages: formats::Bounded::of(vec![package("requests", 1)]),
        },
        missing: formats::Missing {
            statements: 1,
            names: 1,
        },
        several: formats::Several { names: 0 },
    };
    profile
}
