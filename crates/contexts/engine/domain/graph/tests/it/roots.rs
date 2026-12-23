// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase held equal to the reference model's, on codebases, given roots and projects drawn from seeds.

use fastrand::Rng;
use model::written;
use ordy_graph::{
    Dropped, Found, Passed, Project, Root, Rooted, Source, StatedRoot, States, Unfound, Why, roots,
};

/// The folders that a drawn file stands in, a drawn project is, and a
/// drawn root names: the top, and folders to three deep, `src` among
/// them at each depth.
const FOLDERS: [&str; 12] = [
    ".",
    "src",
    "src/kit",
    "lib",
    "lib/src",
    "lib/src/kit",
    "lib/tests",
    "svc",
    "svc/svc",
    "svc/in",
    "svc/in/src",
    "gone",
];

/// Returns a folder drawn from the twelve.
fn folder(rng: &mut Rng) -> &'static str {
    rng.choice(FOLDERS).unwrap_or(".")
}

/// What a drawn project's file says of its roots.
#[derive(Clone, Debug)]
enum Says {
    /// Nothing that is read.
    Nothing,
    /// An invalid file.
    Invalid,
    /// A form that is not read.
    NotRead,
    /// These roots, each with the path judged for it.
    Roots(Vec<(String, String)>),
}

/// What is drawn for one reading of roots: the codebase's files, the
/// roots given, and each project with what it states.
struct Drawn {
    /// The files' paths.
    files: Vec<String>,
    /// The roots given.
    given: Vec<&'static str>,
    /// The projects: each folder, with what its file says.
    projects: Vec<(&'static str, Says)>,
}

/// Returns a root: four times in five a folder of `holding`, those under
/// which a drawn file stands, where there is one, and else any of the
/// twelve.
fn root(rng: &mut Rng, holding: &[&'static str]) -> &'static str {
    match rng.choice(holding) {
        Some(folder) if rng.usize(0..5) > 0 => folder,
        _ => folder(rng),
    }
}

/// Returns a root that a project states: one time in two a folder of `holding`, where there is one, and else any of the twelve, so that a project often states a root that holds no file beside one that holds a file.
fn stated_root(rng: &mut Rng, holding: &[&'static str]) -> &'static str {
    match rng.choice(holding) {
        Some(folder) if rng.bool() => folder,
        _ => folder(rng),
    }
}

/// Returns what one reading is drawn with: up to 10 files in the first
/// eleven folders; one time in three, 1 to 3 given roots; and up to 4
/// projects, each of a folder of its own, each of which states nothing;
/// four times in twelve states 1 to 3 roots, 3 one time in two, drawn by
/// [`stated_root`]; and one time in twelve each, is invalid or of a form
/// not read.
fn drawn(rng: &mut Rng) -> Drawn {
    let stands: Vec<&'static str> = (0..rng.usize(0..=10))
        .map(|_| FOLDERS.get(rng.usize(0..11)).copied().unwrap_or("."))
        .collect();
    let files = stands
        .iter()
        .enumerate()
        .map(|(at, folder)| {
            if *folder == "." {
                format!("f{at}.py")
            } else {
                format!("{folder}/f{at}.py")
            }
        })
        .collect();
    let holding: Vec<&'static str> = FOLDERS
        .into_iter()
        .filter(|folder| {
            let inside = format!("{folder}/");
            stands
                .iter()
                .any(|stand| stand == folder || stand.starts_with(&inside))
        })
        .collect();
    let given = if rng.usize(0..3) == 0 {
        (0..rng.usize(1..=3)).map(|_| root(rng, &holding)).collect()
    } else {
        Vec::new()
    };
    let mut projects: Vec<(&'static str, Says)> = (0..rng.usize(0..=4))
        .map(|_| {
            let says = match rng.usize(0..12) {
                0 => Says::Invalid,
                1 => Says::NotRead,
                2..=5 => Says::Roots(
                    (0..rng.usize(1..=4).min(3))
                        .map(|_| stated_root(rng, &holding))
                        .map(|root| (root.to_owned(), root.to_owned()))
                        .collect(),
                ),
                _ => Says::Nothing,
            };
            (folder(rng), says)
        })
        .collect();
    let mut seen = Vec::new();
    projects.retain(|(folder, _)| {
        let first = !seen.contains(folder);
        seen.push(*folder);
        first
    });
    Drawn {
        files,
        given,
        projects,
    }
}

/// Returns whether `path` stands under `folder`, a folder of the twelve.
fn inside(folder: &str, path: &str) -> bool {
    folder == "." || path.starts_with(&format!("{folder}/"))
}

/// Returns a path judged for the stated root `root`, drawn: two times in three the root itself; and else, each one time in three, a folder of the twelve under it, the path of one of `files` under it, and a path under it at which nothing stands, the root itself where there is no such folder or file.
fn judged(rng: &mut Rng, root: &str, files: &[String]) -> String {
    if rng.usize(0..3) > 0 {
        return root.to_owned();
    }
    let folders: Vec<&str> = FOLDERS
        .into_iter()
        .filter(|folder| *folder != "." && *folder != root && inside(root, folder))
        .collect();
    let within: Vec<&String> = files.iter().filter(|file| inside(root, file)).collect();
    let drawn = match rng.usize(0..3) {
        0 => rng.choice(folders).map(str::to_owned),
        1 => rng.choice(within).cloned(),
        _ if root == "." => Some("none".to_owned()),
        _ => Some(format!("{root}/none")),
    };
    drawn.unwrap_or_else(|| root.to_owned())
}

/// Gives each stated root of `drawn` a path judged, drawn by [`judged`] from a generator of its own, so that the files, the given roots and the projects are drawn as before; one time in three, a project states one of its roots once more, with another path judged drawn; and one time in fifteen, a project's first root is the path of one of the files, judged by itself.
fn judge(drawn: &mut Drawn, rng: &mut Rng) {
    for (_, says) in &mut drawn.projects {
        let Says::Roots(stated) = says else {
            continue;
        };
        for (root, path) in stated.iter_mut() {
            *path = judged(rng, root, &drawn.files);
        }
        if let Some((root, _)) = rng.choice(stated.iter()).cloned()
            && rng.usize(0..3) == 0
        {
            let again = judged(rng, &root, &drawn.files);
            stated.push((root, again));
        }
        if let (Some(first), Some(file)) = (stated.first_mut(), rng.choice(&drawn.files))
            && rng.usize(0..15) == 0
        {
            *first = (file.clone(), file.clone());
        }
    }
}

/// Returns `stated`, the roots that a drawn project states, as this crate holds a stated root: none where it makes no value of one of them, which no draw gives.
fn stated_here(stated: &[(String, String)]) -> Option<Vec<StatedRoot>> {
    let here = |(root, judged): &(String, String)| StatedRoot::judged_by(root, judged);
    stated.iter().map(here).collect()
}

/// Returns the projects of `drawn`, as the model holds a project.
fn modelled(drawn: &Drawn) -> Vec<written::Project> {
    let project = |(folder, says): &(&str, Says)| written::Project {
        folder: (*folder).to_owned(),
        states: match says {
            Says::Nothing => written::States::Nothing,
            Says::Invalid => written::States::Invalid,
            Says::NotRead => written::States::NotRead,
            Says::Roots(stated) => {
                let modelled = |(root, judged): &(String, String)| {
                    written::StatedRoot::judged_by(root, judged)
                };
                written::States::Roots(stated.iter().filter_map(modelled).collect())
            }
        },
    };
    drawn.projects.iter().map(project).collect()
}

/// Returns the model's root `root`, as this crate holds a root.
fn root_here(root: written::Root) -> Root {
    Root {
        folder: root.folder,
        source: match root.source {
            written::Source::Given => Source::Given,
            written::Source::Stated(file) => Source::Stated(file),
            written::Source::Inferred => Source::Inferred,
        },
    }
}

/// Returns the model's reason `why`, as this crate holds why a project is passed over.
const fn why_here(why: &written::Why) -> Why {
    match why {
        written::Why::NotRead => Why::NotRead,
        written::Why::Invalid => Why::Invalid,
    }
}

/// Returns what the model finds, the roots as given or each project with how it is rooted, as this crate holds it.
fn as_here(found: Result<written::Found, written::Unfound>) -> Result<Found, Unfound> {
    let lost = |dropped: Vec<written::StatedRoot>| -> Vec<StatedRoot> {
        let here =
            |stated: &written::StatedRoot| StatedRoot::judged_by(stated.root(), stated.judged());
        dropped.iter().filter_map(here).collect()
    };
    let here = |(project, rooted): (String, written::Rooted)| {
        let rooted = match rooted {
            written::Rooted::Stated {
                root,
                more,
                dropped,
            } => Rooted::Stated {
                root,
                more,
                dropped: lost(dropped),
            },
            written::Rooted::Inferred { roots, dropped } => Rooted::Inferred {
                roots,
                dropped: lost(dropped),
            },
            written::Rooted::PassedOver { roots, why } => Rooted::PassedOver {
                roots,
                why: why_here(&why),
            },
        };
        (project, rooted)
    };
    match found {
        Ok(written::Found::Given(folders)) => Ok(Found::Given(folders)),
        Ok(written::Found::Projects(projects)) => {
            Ok(Found::Projects(projects.into_iter().map(here).collect()))
        }
        Err(written::Unfound::Given(root)) => Err(Unfound::Given { root }),
    }
}

/// Returns how many roots the projects of `found` are rooted at, a folder counted for each project that gives it; none where roots were given.
fn given_by_projects(found: &Found) -> usize {
    let Found::Projects(projects) = found else {
        return 0;
    };
    let count = |(_, rooted): &(String, Rooted)| match rooted {
        Rooted::Stated { more, .. } => 1 + more.len(),
        Rooted::Inferred { roots, .. } | Rooted::PassedOver { roots, .. } => roots.len(),
    };
    projects.iter().map(count).sum()
}

/// Returns the three lists that the model reads from what it finds, as this crate holds them: the codebase's roots in their order, the stated roots dropped, and the projects passed over.
fn lists_here(found: &written::Found) -> (Vec<Root>, Vec<Dropped>, Vec<Passed>) {
    let dropped = found.dropped().into_iter().map(|dropped| Dropped {
        project: dropped.project,
        root: dropped.root,
        judged: dropped.judged,
    });
    let passed = found.passed().into_iter().map(|passed| Passed {
        project: passed.project,
        why: why_here(&passed.why),
    });
    (
        found.roots().into_iter().map(root_here).collect(),
        dropped.collect(),
        passed.collect(),
    )
}

/// Returns, for one reading whose projects are read, whether it holds each of seven things of the paths judged, as 1 or 0: a stated root whose path judged is not the root itself and holds a file; a root dropped though a file of the codebase stands under it; a path judged that is not its root and is itself a file of the codebase; a project that states one root with two paths judged, of which one holds a file and the other none; a stated root that is the path of a file; a path judged that is a folder under its root, and no file, under which a file stands; and a project that states one root twice with one path judged, and drops it. `dropped` are the roots dropped of the reading.
fn of_the_paths_judged(drawn: &Drawn, dropped: &[Dropped]) -> [usize; 7] {
    let files = &drawn.files;
    let under = |folder: &str| files.iter().any(|file| inside(folder, file));
    let held = |(root, judged): &(String, String)| {
        under(judged) || (root != judged && files.contains(judged))
    };
    let stating = |(folder, says): &(&'static str, Says)| match says {
        Says::Roots(stated) => Some((*folder, stated.clone())),
        Says::Nothing | Says::Invalid | Says::NotRead => None,
    };
    let stated: Vec<(&str, Vec<(String, String)>)> =
        drawn.projects.iter().filter_map(stating).collect();
    let pairs = || stated.iter().flat_map(|(_, stated)| stated);
    let by_another = pairs().any(|pair| pair.0 != pair.1 && held(pair));
    let under_dropped = dropped
        .iter()
        .any(|one| one.judged != one.root && under(&one.root));
    let one_file = pairs().any(|pair| pair.0 != pair.1 && files.contains(&pair.1));
    let any_of_two = stated.iter().any(|(_, stated)| {
        let other = |one: &(String, String)| {
            stated
                .iter()
                .any(|two| two.0 == one.0 && held(two) != held(one))
        };
        stated.iter().any(other)
    });
    let a_file = pairs().any(|pair| files.contains(&pair.0));
    let by_a_folder =
        pairs().any(|pair| pair.0 != pair.1 && !files.contains(&pair.1) && under(&pair.1));
    let twice = stated.iter().any(|(project, stated)| {
        let lost = |one: &(String, String)| {
            stated.iter().filter(|two| *two == one).count() >= 2
                && dropped
                    .iter()
                    .any(|gone| gone.project == *project && gone.root == one.0)
        };
        stated.iter().any(lost)
    });
    [
        by_another,
        under_dropped,
        one_file,
        any_of_two,
        a_file,
        by_a_folder,
        twice,
    ]
    .map(usize::from)
}

/// Returns how many different pairs of a root and its path judged `stated` holds.
fn different(stated: &[(String, String)]) -> usize {
    let first =
        |(at, one): &(usize, &(String, String))| !stated.iter().take(*at).any(|two| two == *one);
    stated.iter().enumerate().filter(first).count()
}

/// The roots of a codebase, the stated roots dropped, the projects passed over, or why it has none, are the reference model's.
///
/// Scenario: 3,000 readings are drawn from the seeds 0 to 2,999 by `drawn`: up to 10 files in eleven folders to three deep, `src` among them at each depth; one time in three, 1 to 3 given roots, four in five of them folders that hold a file; and up to 4 projects, the top among them and each of a folder of its own, each of which states nothing, states 1 to 3 roots, one time in two any of the twelve folders and so often one that holds no file, is invalid, or is of a form not read. Each stated root is then given a path judged by `judge`, from a generator of its own: two times in three the root itself, and else a folder under it, the path of a file under it, or a path at which nothing stands; one project in three states one of its roots once more, with another path judged; and one in fifteen states the path of a file as a root. Each is given to the model and to `roots`.
///
/// Expected behavior:
/// - what is found is the model's: the roots given, in the same order; or the same projects in the same order, each rooted in the same of the three ways, at the same roots in its order, with the same stated roots dropped, each with the same path judged and once for each, or the same why; and a refusal is the model's, with the same root;
/// - the three lists read from what is found are those that the model reads from its own: the codebase's roots, in the same order, each with the same source; the stated roots dropped, each with its project and its path judged; and the projects passed over, each with the same why;
/// - the draws hold at least 500 readings of given roots, 300 with a stated root, 1,000 inferred roots that are a folder `src`, 100 refusals of a given root, 80 readings with a project none of whose stated roots holds a file, 150 with a project passed over for an invalid file, 240 with a stated root dropped, 80 with a project that drops two, 130 with a project passed over for a form not read, 60 with a root dropped beside a project passed over, 40 with two projects passed over or more, and 150 with a project that gives a root that an earlier project gives; and, of the paths judged, each counted among the readings whose projects are read, where the rule judges them and no root is given, 250 readings with a stated root whose path judged is not the root itself and holds a file, 120 with a root dropped though a file stands under it, 190 with a path judged that is itself a file of the codebase, 90 with a project that states one root with two paths judged of which one alone holds a file, 60 with a stated root that is the path of a file, 80 with a path judged that is a folder under its root, and no file, under which a file stands, and 80 with a project that states one root twice with one path judged and drops it.
#[test]
fn the_roots_of_a_codebase_or_why_it_has_none_are_the_model_s() {
    let mut census = [0_usize; 19];
    for seed in 0..3_000 {
        let mut drawn = drawn(&mut Rng::with_seed(seed));
        judge(&mut drawn, &mut Rng::with_seed(seed + 3_000));
        let files: Vec<&str> = drawn.files.iter().map(String::as_str).collect();
        let projects: Vec<Project<'_>> = drawn
            .projects
            .iter()
            .map(|(folder, says)| Project {
                folder,
                states: match says {
                    Says::Nothing => States::Nothing,
                    Says::Invalid => States::Invalid,
                    Says::NotRead => States::NotRead,
                    Says::Roots(stated) => States::Roots(stated_here(stated).unwrap()),
                },
            })
            .collect();
        let given: Vec<String> = drawn.given.iter().map(|root| (*root).to_owned()).collect();

        let found = roots(&files, &drawn.given, &projects);

        let modelled = written::roots(&drawn.files, &given, &modelled(&drawn));
        let read = found
            .as_ref()
            .map(|found| (found.roots(), found.dropped(), found.passed()));
        assert_eq!(
            read.ok(),
            modelled.as_ref().ok().map(lists_here),
            "seed {seed}"
        );
        assert_eq!(found, as_here(modelled), "seed {seed}");
        let listed: Vec<Root> = found.iter().flat_map(Found::roots).collect();
        let passing: Vec<Passed> = found.iter().flat_map(Found::passed).collect();
        let sources =
            |source: fn(&Source) -> bool| listed.iter().filter(|root| source(&root.source)).count();
        census[0] += usize::from(sources(|source| *source == Source::Given) > 0);
        census[1] += usize::from(sources(|source| matches!(source, Source::Stated(_))) > 0);
        census[2] += listed
            .iter()
            .filter(|root| root.source == Source::Inferred && root.folder.ends_with("src"))
            .count();
        census[3] += usize::from(matches!(found, Err(Unfound::Given { .. })));
        let dropped: Vec<Dropped> = found.iter().flat_map(Found::dropped).collect();
        census[4] += usize::from(drawn.projects.iter().any(|(folder, says)| {
            matches!(says, Says::Roots(roots) if dropped.iter().filter(|one| one.project == *folder).count() == different(roots))
        }));
        census[5] += usize::from(passing.iter().any(|passed| passed.why == Why::Invalid));
        census[6] += usize::from(!dropped.is_empty());
        census[7] += usize::from(dropped.iter().any(|one| {
            dropped
                .iter()
                .filter(|other| other.project == one.project)
                .count()
                >= 2
        }));
        census[8] += usize::from(passing.iter().any(|passed| passed.why == Why::NotRead));
        census[9] += usize::from(!dropped.is_empty() && !passing.is_empty());
        census[10] += usize::from(passing.len() >= 2);
        let by_projects = found.as_ref().map_or(0, given_by_projects);
        census[11] += usize::from(by_projects > listed.len());
        if matches!(found, Ok(Found::Projects(_))) {
            for (at, held) in of_the_paths_judged(&drawn, &dropped)
                .into_iter()
                .enumerate()
            {
                census[12 + at] += held;
            }
        }
    }
    let floors = [
        500, 300, 1_000, 100, 80, 150, 240, 80, 130, 60, 40, 150, 250, 120, 190, 90, 60, 80, 80,
    ];
    for (count, floor) in census.iter().zip(floors) {
        assert!(*count >= floor, "{census:?}");
    }
}
