// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a profile: the few lines that a person reads, made from the output alone.

use std::fmt::Write as _;

use formats::{
    Affect, Assumed, Bounded, Listed, NotThrough, Outcome, Output, Profile, Project, Revision,
    RootSource, Typical, Unknown, Why, plain,
};

/// How many files of one list the rendering shows, at most.
const SHOWN: usize = 10;

/// Returns `number` with a comma between each three of its digits, counted from the right.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut written = String::with_capacity(digits.len() + digits.len() / 3);
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            written.push(',');
        }
        written.push(digit);
    }
    written
}

/// Returns `number` and what it counts: `one` for 1, and `many` for any other number.
fn counted(number: u64, one: &str, many: &str) -> String {
    let what = if number == 1 { one } else { many };
    format!("{} {what}", grouped(number))
}

/// Returns how much less than `real` `cut` is, in whole percent of `real`, the nearest: 1 where a fall above 0 would read 0, 99 where one short of the whole would read 100, and 0 where `real` is 0 (13.11 of `docs/spec/profile.md`).
fn fewer(real: u64, cut: u64) -> u64 {
    let fall = real.saturating_sub(cut);
    (fall * 200 + real)
        .checked_div(real * 2)
        .map_or(0, |share| {
            share.clamp(u64::from(fall > 0), 100 - u64::from(cut > 0))
        })
}

/// Returns the line that says what a typical change would be without what the cut takes, or that it takes away no imports; none where the typical change is not known (13.8 of `docs/spec/profile.md`).
fn without(impact: &Typical, cut: &Assumed) -> Option<String> {
    let Affect::Quartiles {
        sum: Some(real),
        at_import: soon,
        ..
    } = &impact.affect
    else {
        return None;
    };
    let Affect::Quartiles {
        median,
        sum: Some(less),
        at_import,
        ..
    } = &cut.impact.affect
    else {
        return None;
    };
    let (from, to) = (plain(&cut.from), plain(&cut.to));
    let these = match cut.imports {
        1 => "this import".to_owned(),
        many => format!("these {} imports", grouped(many)),
    };
    Some(if cut.imports == 0 {
        format!("  this cut takes away no imports from {from} to {to}, so nothing changes\n")
    } else {
        format!(
            "  without {these}, at least {} of {}, {} of them as soon as they load (on average up to {}% and {}% fewer)\n",
            grouped(*median),
            grouped(cut.impact.tests),
            grouped(at_import.median),
            fewer(*real, *less),
            fewer(soon.sum?, at_import.sum?),
        )
    })
}

/// Returns the line that says at least how many tests a typical change can affect, and how many of them as soon as they load, or why that is not known.
fn typical(impact: &Typical) -> String {
    let (merged, needed) = (
        counted(impact.changes, "merged change", "merged changes"),
        run::NEEDED,
    );
    match &impact.affect {
        Affect::Quartiles {
            median, at_import, ..
        } => format!(
            "  a typical change can affect at least {} of {}, {} of them as soon as they load (last {merged})\n",
            grouped(*median),
            counted(impact.tests, "test module", "test modules"),
            grouped(at_import.median),
        ),
        Affect::Unknown(Unknown::Cut) => format!(
            "  a typical change: not known, the history here is cut after {merged} to source files, and {needed} are needed\n"
        ),
        Affect::Unknown(Unknown::Few) => format!(
            "  a typical change: not known, {merged} to source files {} found, and {needed} are needed\n",
            if impact.changes == 1 { "was" } else { "were" },
        ),
        Affect::Unknown(Unknown::NoTests) => {
            "  a typical change: not known, there is no test module\n".to_owned()
        }
        Affect::Unknown(Unknown::Other(_)) => "  a typical change: not known\n".to_owned(),
    }
}

/// Writes the paths of `listed` to `text`, each on a line of its own after `margin`, the first [`SHOWN`] at most, and then how many more the list counts.
fn list(text: &mut String, margin: &str, listed: &Listed) {
    let mut shown = 0_u64;
    for path in listed.files().iter().take(SHOWN) {
        text.push_str(margin);
        text.push_str(&plain(path));
        text.push('\n');
        shown += 1;
    }
    let more = listed.total().saturating_sub(shown);
    if more > 0 {
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(text, "{margin}… and {} more", grouped(more));
    }
}

/// Writes the items of `bounded` to `text`, each as `item` writes it on a line of its own after `margin`, the first [`SHOWN`] at most, and then how many more the list counts.
fn items<T>(text: &mut String, margin: &str, bounded: &Bounded<T>, item: impl Fn(&T) -> String) {
    let mut shown = 0_u64;
    for each in bounded.items().iter().take(SHOWN) {
        text.push_str(margin);
        text.push_str(&item(each));
        text.push('\n');
        shown += 1;
    }
    let more = bounded.total().saturating_sub(shown);
    if more > 0 {
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(text, "{margin}… and {} more", grouped(more));
    }
}

/// Writes the roots that `profile` was read under, each with how it was found; the stated roots dropped, each with the file that states it, the path judged for it where that is not the root itself, and why; the projects passed over, each with why; and each project with its own roots, on a line of its own.
fn roots(text: &mut String, profile: &Profile) {
    let roots = &profile.roots;
    if roots.used.total() == 0 {
        text.push_str("  roots: none\n");
    } else {
        text.push_str("  roots:\n");
    }
    items(text, "    ", &roots.used, |root| {
        let source = match &root.source {
            RootSource::Given => "given".to_owned(),
            RootSource::Stated { file } => format!("stated by {}", plain(file)),
            RootSource::Inferred => "inferred".to_owned(),
        };
        format!("{}, {source}", plain(&root.folder))
    });
    if roots.dropped.total() > 0 {
        text.push_str("  dropped:\n");
        items(text, "    ", &roots.dropped, |dropped| {
            let (folder, file) = (plain(&dropped.folder), plain(&dropped.file));
            match &dropped.judged {
                None => format!("{folder}, stated by {file}, holds no file of the codebase"),
                Some(judged) => format!(
                    "{folder}, stated by {file} through {}, which holds no file of the codebase",
                    plain(judged)
                ),
            }
        });
    }
    if roots.passed_over.total() > 0 {
        text.push_str("  passed over:\n");
        items(text, "    ", &roots.passed_over, |passed| {
            format!("{}, {}", plain(&passed.file), why(&passed.why))
        });
    }
    if roots.by_project.total() > 0 {
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(text, "  projects: {}", grouped(roots.by_project.total()));
        items(text, "    ", &roots.by_project, project);
    }
}

/// Returns why a `pyproject.toml` was passed over, as a line says it: the word, and the words of what read its file, or, for one at a path through a link, the path at which the tree lists the file.
fn why(why: &Why) -> String {
    match why {
        Why::Form { detail } => format!("a form that is not read: {}", plain(detail)),
        Why::Invalid { detail } => format!("invalid: {}", plain(detail)),
        Why::Link { listed_at } => format!(
            "at a path through a link: the tree lists the file at {}",
            plain(listed_at)
        ),
    }
}

/// Returns why a link is left out at a path, as a line says it.
const fn left(why: NotThrough) -> &'static str {
    match why {
        NotThrough::Outside => "leads outside the tree",
        NotThrough::Nothing => "leads to nothing",
        NotThrough::Loop => "a loop",
        NotThrough::Bound => "past the bound",
    }
}

/// Returns the items of `bounded`, each as `item` writes it, one after the other with a comma between them, the first [`SHOWN`] at most, and then how many more the list counts.
fn joined<T>(bounded: &Bounded<T>, item: impl Fn(&T) -> String) -> String {
    let shown: Vec<String> = bounded.items().iter().take(SHOWN).map(item).collect();
    let more = bounded
        .total()
        .saturating_sub(u64::try_from(shown.len()).unwrap_or(u64::MAX));
    let mut written = shown.join(", ");
    if more > 0 {
        // A `String` takes every write, so this cannot fail.
        let _ = write!(written, " … and {} more", grouped(more));
    }
    written
}

/// Returns the line of `project`: its file, or that it is the top with none; its own roots, and whether they are stated or inferred, or, for a file at a path through a link, that it founds no project; the roots that it dropped, each with the path judged for it where it has one; and why it was passed over.
fn project(project: &Project) -> String {
    let file = project
        .file
        .as_deref()
        .map_or_else(|| "(the top, no pyproject.toml)".to_owned(), plain);
    let stated = project
        .used
        .items()
        .iter()
        .any(|root| matches!(root.source, RootSource::Stated { .. }));
    let source = if stated { "stated" } else { "inferred" };
    let mut line = if project.used.total() == 0 {
        format!("{file}: founds no project")
    } else {
        format!(
            "{file}: {}, {source}",
            joined(&project.used, |root| plain(&root.folder))
        )
    };
    if project.dropped.total() > 0 {
        let dropped = joined(&project.dropped, |dropped| match &dropped.judged {
            None => plain(&dropped.folder),
            Some(judged) => format!("{} through {}", plain(&dropped.folder), plain(judged)),
        });
        // A `String` takes every write, so this cannot fail.
        let _ = write!(line, "; dropped {dropped}");
    }
    if let Some(passed) = &project.why {
        // A `String` takes every write, so this cannot fail.
        let _ = write!(line, "; passed over, {}", why(passed));
    }
    line
}

/// Writes what the statements of `profile` name outside the graph: the external packages, with how many of them are of the standard library and how many statements name one, the most named first, each that the profile marks said to be of the standard library, the missing imports, and how many module names several files bear.
fn imports(text: &mut String, profile: &Profile) {
    let imports = &profile.imports;
    // A `String` takes every write, so this cannot fail.
    let _ = writeln!(
        text,
        "  imports: {} into {}, {} of the standard library named by {}, {} writing {}, {} that several files bear",
        counted(imports.external.statements, "statement", "statements"),
        counted(
            imports.external.packages.total(),
            "external package",
            "external packages"
        ),
        grouped(imports.external.standard_library.packages),
        counted(
            imports.external.standard_library.statements,
            "statement",
            "statements"
        ),
        counted(imports.missing.statements, "statement", "statements"),
        counted(imports.missing.names, "missing import", "missing imports"),
        counted(imports.several.names, "module name", "module names"),
    );
    if imports.external.packages.total() > 0 {
        text.push_str("  external packages:\n");
        items(text, "    ", &imports.external.packages, |package| {
            let library = if package.standard_library {
                ", standard library"
            } else {
                ""
            };
            format!(
                "{}, {}{library}",
                plain(&package.name),
                counted(package.statements, "statement", "statements")
            )
        });
    }
}

/// Returns what `profile` says of its cycles, as the first line says it: none, one with its size, or how many with the size of the largest.
///
/// A profile that was read states the point `at-import` under `when`, since the reader refuses any other: its cycles follow the edges that load at import.
fn cycles(profile: &Profile) -> String {
    match (&profile.cycles.largest, profile.cycles.count) {
        (None, _) => "no cycle at import".to_owned(),
        (Some(largest), 1) => format!(
            "1 cycle at import, of {}",
            counted(largest.total(), "file", "files")
        ),
        (Some(largest), count) => format!(
            "{} cycles at import, the largest of {}",
            grouped(count),
            counted(largest.total(), "file", "files")
        ),
    }
}

/// Writes what `profile` did not read whole: how many files are not admitted and how many capped, with the first of each; how many entries of each kind were left out; the first links that are left out, each with why; and, where it is, that the reading of the tree's links is cut at the bound.
fn unread(text: &mut String, profile: &Profile) {
    // A `String` takes every write, so none of the writes below can fail.
    let unread = &profile.unread;
    let _ = writeln!(
        text,
        "  not read whole: {}, {}",
        counted(
            unread.not_admitted.total(),
            "file not admitted",
            "files not admitted"
        ),
        counted(unread.capped.total(), "file capped", "files capped"),
    );
    for (label, listed) in [
        ("not admitted", &unread.not_admitted),
        ("capped", &unread.capped),
    ] {
        if listed.total() > 0 {
            let _ = writeln!(text, "  {label}:");
            list(text, "    ", listed);
        }
    }
    let left_out = &unread.left_out;
    let _ = writeln!(
        text,
        "  left out: {}, {}, {}, {}",
        counted(left_out.links.total(), "link", "links"),
        counted(left_out.nested.total(), "nested tree", "nested trees"),
        counted(left_out.environments.total(), "environment", "environments"),
        counted(
            left_out.not_text.total(),
            "file whose path is no text",
            "files whose path is no text"
        ),
    );
    if left_out.links.total() > 0 {
        text.push_str("  links left out:\n");
        items(text, "    ", &left_out.links, |link| {
            format!("{}, {}", plain(&link.path), left(link.why))
        });
    }
    if unread.cut_at_bound {
        text.push_str("  cut at the bound: the tree's links would have given more\n");
    }
}

/// Returns the rendering of `output` when it is a result that reads as a profile, and `None` for any other output.
///
/// The first line says how many files the graph holds, how many cycles at
/// import and the size of the largest. The lines under it give the files
/// of each kind and how many stand at paths through links, the files of
/// the largest cycle, the cycles that only possible edges close with the
/// files of their largest, the roots, the roots dropped and what was
/// passed over, what the statements name outside the graph and how many
/// module names several files bear, what was not read whole, what was
/// left out, the first links that are left out, each with why, that the
/// reading of the tree's links is cut at the bound where it is, which
/// state of the files was read and what wrote the profile, and the
/// commands that may follow. Each path is written as the rendering
/// writes a text: no control character raw.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return None;
    };
    let profile = Profile::read(result).ok()?;
    let files = profile.files.source.saturating_add(profile.files.test);
    let mut text = format!(
        "{}, {}\n  {}, {}, {} at paths through links\n",
        counted(files, "file", "files"),
        cycles(&profile),
        counted(profile.files.source, "source file", "source files"),
        counted(profile.files.test, "test file", "test files"),
        grouped(profile.files.through_links),
    );
    if let Some(impact) = &profile.impact {
        text.push_str(&typical(impact));
        text.extend(
            profile
                .assumed
                .as_ref()
                .and_then(|cut| without(impact, cut)),
        );
    }
    if let Some(largest) = &profile.cycles.largest {
        text.push_str("  the largest cycle:\n");
        list(&mut text, "    ", largest);
    }
    let possible = &profile.cycles.possible;
    // A `String` takes every write, so neither this nor the writes below can fail.
    match &possible.largest {
        None => text.push_str("  no cycle that only possible edges close\n"),
        Some(largest) => {
            let size = counted(largest.total(), "file", "files");
            let _ = if possible.count == 1 {
                writeln!(text, "  1 cycle that only possible edges close, of {size}:")
            } else {
                writeln!(
                    text,
                    "  {} cycles that only possible edges close, the largest of {size}:",
                    grouped(possible.count)
                )
            };
            list(&mut text, "    ", largest);
        }
    }
    roots(&mut text, &profile);
    imports(&mut text, &profile);
    unread(&mut text, &profile);
    let read = match &profile.revision {
        Revision::Fixed { id } => format!("the revision {}", plain(id)),
        Revision::Working => "the files as they stand".to_owned(),
    };
    let _ = writeln!(text, "  read from {read}, by {}", plain(&profile.producer));
    for (place, next) in output.next_actions().iter().enumerate() {
        let lead = if place == 0 { "try   " } else { "      " };
        text.push_str(lead);
        text.push_str(&plain(&next.command));
        text.push('\n');
    }
    Some(text)
}
