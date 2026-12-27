// SPDX-License-Identifier: MIT OR Apache-2.0
//! The question `profile`: an engine's answer, spelled as the published profile or as its refusal.

use formats::{
    Bounded, Cycles, DroppedRoot, External, Imports, LeftLink, Listed, Missing, PROGRAM, Package,
    PassedOver, Possible, Project, RootSource, Roots, Several, StandardLibrary, UsedRoot, echo,
};

use facts::ContentId;
use impact::{Affected, Typical, Unknown};
use ports::Revision;

use crate::engine::{Asked, Engine};
use crate::profile::{Dropped, NotThrough, Profile, Root, Source, UnresolvedCall, Why, counted};
use crate::spell::question::{Of, refused};

use super::refused::Refused;

/// Returns `root` in the published language, with how it was found.
fn used_root(root: &Root) -> UsedRoot {
    UsedRoot {
        folder: root.folder.clone(),
        source: match &root.source {
            Source::Given => RootSource::Given,
            Source::Stated(file) => RootSource::Stated { file: file.clone() },
            Source::Inferred => RootSource::Inferred,
        },
    }
}

/// Returns the root `dropped` in the published language, with the file that states it and the path judged for it where it has one.
fn dropped_root(dropped: &Dropped) -> DroppedRoot {
    DroppedRoot {
        folder: dropped.folder.clone(),
        file: dropped.file.clone(),
        judged: dropped.judged.clone(),
    }
}

/// Returns `why` in the published language, the words of what read the file cut as an output cuts a text, and the path of a file at a path through a link whole.
fn why(why: &Why) -> formats::Why {
    match why {
        Why::Form(detail) => formats::Why::Form {
            detail: echo(detail),
        },
        Why::Invalid(detail) => formats::Why::Invalid {
            detail: echo(detail),
        },
        Why::Link(listed_at) => formats::Why::Link {
            listed_at: listed_at.clone(),
        },
    }
}

/// Returns the links that are left out, each at its written path with why, in the published language.
fn left_links(links: &[(String, NotThrough)]) -> Bounded<LeftLink> {
    let spelled = |(path, why): &(String, NotThrough)| LeftLink {
        path: path.clone(),
        why: match why {
            NotThrough::Outside => formats::NotThrough::Outside,
            NotThrough::Nothing => formats::NotThrough::Nothing,
            NotThrough::Loop => formats::NotThrough::Loop,
            NotThrough::Bound => formats::NotThrough::Bound,
        },
    };
    Bounded::of(links.iter().map(spelled).collect())
}

/// Returns the roots of `profile` in the published language: each root used with how it was found, each stated root dropped with the file that states it, each project passed over with why, and each project with its own roots and those that it dropped, each of its two lists bounded as every list is.
fn roots(profile: &Profile) -> Roots {
    let roots = profile.roots();
    let passed = roots
        .passed()
        .iter()
        .map(|passed| PassedOver {
            file: passed.file.clone(),
            why: why(&passed.why),
        })
        .collect();
    let by_project = roots
        .by_project()
        .iter()
        .map(|project| Project {
            file: project.file.clone(),
            used: Bounded::of(project.used.iter().map(used_root).collect()),
            dropped: Bounded::of(project.dropped.iter().map(dropped_root).collect()),
            why: project.why.as_ref().map(why),
        })
        .collect();
    Roots {
        used: Bounded::of(roots.used().iter().map(used_root).collect()),
        dropped: Bounded::of(roots.dropped().iter().map(dropped_root).collect()),
        passed_over: Bounded::of(passed),
        by_project: Bounded::of(by_project),
    }
}

/// Returns what the statements of `profile` name outside the graph, in the published language.
fn imports(profile: &Profile) -> Imports {
    let imports = profile.imports();
    let packages = imports
        .packages()
        .iter()
        .map(|package| Package {
            name: package.name.clone(),
            statements: package.statements,
            standard_library: package.standard_library,
        })
        .collect();
    Imports {
        external: External {
            statements: imports.external(),
            standard_library: StandardLibrary {
                packages: imports.standard_library_packages(),
                statements: imports.standard_library_statements(),
            },
            packages: Bounded::of(packages),
        },
        missing: Missing {
            statements: imports.missing_statements(),
            names: imports.missing_names(),
        },
        several: Several {
            names: imports.several_names(),
        },
    }
}

/// Returns `profile` in the published language, as the program at `version` wrote it: the program's name and that version, the revision that was read, the counts as they are, the roots and the projects passed over, what its statements name outside the graph, how many cycles it holds with the files of the largest, and the same of those that only possible edges close, each list of files that were not read whole, and each list of what was left out.
pub(super) fn spelled(profile: &Profile, version: &str) -> formats::Profile {
    let unread = profile.unread();
    formats::Profile {
        producer: format!("{PROGRAM} {version}"),
        revision: match profile.revision() {
            Revision::Fixed(id) => formats::Revision::Fixed { id: id.clone() },
            Revision::Working => formats::Revision::Working,
        },
        digest: ContentId::from_digest(*profile.digest()).to_string(),
        files: formats::Files {
            source: profile.files().source,
            test: profile.files().test,
            through_links: profile.files().through_links,
        },
        roots: roots(profile),
        imports: imports(profile),
        cycles: Cycles {
            count: counted(profile.cycles().len()),
            largest: profile
                .cycles()
                .first()
                .map(|largest| Listed::of(largest.files())),
            possible: Possible {
                count: counted(profile.possible().len()),
                largest: profile
                    .possible()
                    .first()
                    .map(|largest| Listed::of(largest.files())),
            },
        },
        unread: formats::Unread {
            not_admitted: Listed::of(unread.not_admitted()),
            capped: Listed::of(unread.capped()),
            left_out: formats::LeftOut {
                links: left_links(unread.left_out().links()),
                nested: Listed::of(unread.left_out().nested()),
                environments: Listed::of(unread.left_out().environments()),
                not_text: Listed::of(unread.left_out().not_text()),
            },
            cut_at_bound: unread.cut_at_bound(),
        },
        unresolved: Bounded::of(profile.unresolved().iter().map(unresolved).collect()),
        impact: profile.impact().map(typical),
        assumed: profile.assumed().map(|assumed| formats::Assumed {
            from: assumed.from.clone(),
            to: assumed.to.clone(),
            imports: assumed.imports,
            impact: typical(&assumed.impact),
        }),
    }
}

/// Returns `impact` as the published profile writes what it says of a typical change.
fn typical(impact: &Typical) -> formats::Typical {
    let affect = match impact.affect {
        Ok(Affected { loaded, at_import }) => formats::Affect::Quartiles {
            lower_quartile: loaded.lower,
            median: loaded.median,
            upper_quartile: loaded.upper,
            sum: Some(loaded.sum),
            at_import: formats::AtImport {
                lower_quartile: at_import.lower,
                median: at_import.median,
                upper_quartile: at_import.upper,
                sum: Some(at_import.sum),
            },
        },
        Err(Unknown::NoTests) => formats::Affect::Unknown(formats::Unknown::NoTests),
        Err(Unknown::Cut) => formats::Affect::Unknown(formats::Unknown::Cut),
        Err(Unknown::Few) => formats::Affect::Unknown(formats::Unknown::Few),
    };
    formats::Typical {
        changes: impact.changes,
        tests: impact.tests,
        affect,
    }
}

/// Returns `call` as the published profile writes a call whose name its file does not work out.
fn unresolved(call: &UnresolvedCall) -> formats::UnresolvedCall {
    formats::UnresolvedCall {
        path: call.path.clone(),
        line: u64::from(call.line.get()),
        called: call.called.clone(),
        tests: call.tests,
    }
}

/// Returns the profile of the graph that `asked` names, as `engine` answers it, in the published language, for the program at `version`, the one that its host gives.
///
/// # Errors
///
/// The refusal of the reason that the engine's answer names:
/// `unknown_folder`, `no_repository`, `inside_repository`,
/// `bare_repository`, `unreadable_folder`, `not_a_tree` or
/// `unbuilt_graph`. Its
/// `folder` is the path as
/// `asked` gives it, never one that the engine answers with, carried as an
/// output carries a caller's text: an engine may know the folder by another
/// path, which the caller never gave. What the engine says beside it, a
/// repository's top, why a folder could not be read, or why no graph was
/// built, stands under a key of its own, cut the same way. With an `inside_repository`, the top is handed as the folder
/// that a next action may name, where the engine gave it resolved, and
/// with every other refusal none is ([`Refused`]). A refusal is handed in a
/// box, since it is larger than an error is carried.
pub fn profile(
    engine: &dyn Engine,
    asked: &Asked,
    version: &str,
) -> Result<formats::Profile, Box<Refused>> {
    match engine.profile(asked) {
        Ok(profile) => Ok(spelled(&profile, version)),
        Err(unasked) => Err(refused(Of::Profile, asked.folder(), unasked)),
    }
}

/// Returns the profile of [`profile`], with the bytes of the snapshot of the graph that it profiles, as `engine` hands them, for the caller to write.
///
/// # Errors
///
/// Those of [`profile`].
pub fn snapshot(
    engine: &dyn Engine,
    asked: &Asked,
    version: &str,
) -> Result<(formats::Profile, Vec<u8>), Box<Refused>> {
    match engine.snapshot(asked) {
        Ok((profile, bytes)) => Ok((spelled(&profile, version), bytes)),
        Err(unasked) => Err(refused(Of::Profile, asked.folder(), unasked)),
    }
}
