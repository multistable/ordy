// SPDX-License-Identifier: MIT OR Apache-2.0
//! The building engine that judges every check on the files that a migration gives, in place of what each tree it reads declares: what a program asks that judges a migration's rules on a revision of the history, with no file written.

use declarations::Declarations;
use ports::{Projects, ReadThrough, Tree};

use super::building::Building;
use super::judging::{Configured, configured, policed};
use crate::Because;
use crate::check::{self, Unjudged};
use crate::migrated::Text;
use crate::question::Unanswered;
use crate::resolve::{Side, Unresolved, refused};

impl<W, P, J, C, R> Building<W, P, J, C, R> {
    /// Returns the engine that judges every check on what `texts` declare,
    /// each file by its path from the top with its whole text, as a
    /// migration gives them ([`Migrated`](crate::Migrated)), in place of what
    /// the head's tree and each base's declare, with no file written: what a
    /// program asks that judges a migration's rules on a revision of the
    /// history. The texts are the whole declaration, since a migration
    /// refuses a tree that already declares rules (`already_declared`). A
    /// host leaves it unset.
    #[must_use]
    pub fn declaring(mut self, texts: Vec<Text>) -> Self {
        self.declaring = Some(texts);
        self
    }
}

impl<W, P, J: Projects, C, R> Building<W, P, J, C, R> {
    /// Returns what the tree `tree` of the folder at `folder`, which
    /// `through` reads through its links, declares, as [`configured`]
    /// reads it; or, where the engine is declaring, what its files declare,
    /// whatever the tree holds.
    ///
    /// # Errors
    ///
    /// As [`configured`] and [`declared_by`].
    pub(super) fn configured_on(
        &self,
        tree: (&impl Tree, &ReadThrough<'_>),
        folder: &str,
    ) -> Result<Configured, Unjudged> {
        let projects = &self.outside().projects;
        match &self.declaring {
            Some(texts) => declared_by(projects, folder, texts),
            None => configured(tree, projects, folder),
        }
    }

    /// Returns the roots that a graph of the tree `tree` of the folder at
    /// `folder`, which `through` reads through its links, is built under:
    /// `asked`, where it names any (1.16 of `docs/spec/graph.md`); else
    /// those that the key `roots` of the configuration at the tree's top
    /// gives, as [`check::rooted`] reads them, whatever the engine
    /// declares; none where neither names any, the roots then being found
    /// in the tree's projects.
    ///
    /// # Errors
    ///
    /// As [`check::rooted`].
    pub(super) fn roots_of(
        &self,
        tree: (&impl Tree, &ReadThrough<'_>),
        folder: &str,
        asked: &[String],
    ) -> Result<Vec<String>, Unjudged> {
        if !asked.is_empty() {
            return Ok(asked.to_vec());
        }
        let refuse = |error| -> Unjudged { refused(folder, Side::Head)(error).into() };
        check::rooted(tree, &self.outside().projects, folder, refuse)
    }

    /// Returns the roots that the key `roots` of the configuration at the
    /// top of `tree`, a base's tree of the folder at `folder`, which it
    /// reads through its links, gives, as [`check::rooted`] reads them;
    /// none where it gives none, or where the base's configuration is
    /// refused, since a base is history that a change may mend (2.9 of
    /// `docs/spec/check.md`).
    ///
    /// # Errors
    ///
    /// The tree's refusal, where a file of the base cannot be read.
    pub(super) fn own_roots(
        &self,
        tree: (&impl Tree, &ReadThrough<'_>),
        folder: &str,
    ) -> Result<Vec<String>, Unanswered> {
        let refuse = |error| -> Unjudged { refused(folder, Side::Base)(error).into() };
        match check::rooted(tree, &self.outside().projects, folder, refuse) {
            Ok(roots) => Ok(roots),
            Err(Unjudged::TwoConfigurations { .. } | Unjudged::InvalidConfiguration { .. }) => {
                Ok(Vec::new())
            }
            Err(unjudged) => Err(unconfigured(folder, unjudged)),
        }
    }
}

/// Returns why a graph of the folder at `folder` is not built, where the
/// roots of its configuration are refused as `unjudged` says, as
/// [`check::rooted`] refuses them: the tree's refusal, two configurations,
/// or an invalid one. A check's other refusals, which no reading of the
/// roots gives, are the engine's own fault.
pub(super) fn unconfigured(folder: &str, unjudged: Unjudged) -> Unanswered {
    match unjudged {
        Unjudged::Unresolved(Unresolved::Unanswered { unanswered, .. }) => unanswered,
        Unjudged::TwoConfigurations { .. } => Unanswered::TwoConfigurations {
            folder: folder.to_owned(),
        },
        Unjudged::InvalidConfiguration { file, line, why } => Unanswered::InvalidConfiguration {
            folder: folder.to_owned(),
            file,
            line,
            why,
        },
        Unjudged::Unresolved(Unresolved::NoDefaultBase { .. } | Unresolved::NoMergeBase { .. })
        | Unjudged::UnknownKey { .. }
        | Unjudged::UnreadChange { .. } => Unanswered::Unbuilt {
            folder: folder.to_owned(),
            why: "The roots of the configuration were refused as only a check is.".to_owned(),
        },
    }
}

/// The configuration's own file.
const OWN: &str = "ordy.toml";

/// The project's file that may hold the configuration as a table.
const PROJECT: &str = "pyproject.toml";

/// Returns what `texts` declare, each file by its path from the top with
/// its whole text, read by `projects` as a check reads the files of a tree:
/// the configuration at the top, `ordy.toml` or the table `[tool.ordy]` of
/// `pyproject.toml`, and each other file as a local file, in the order of
/// their paths (section 3 of `docs/spec/check.md`).
///
/// # Errors
///
/// As [`check::held`], [`policed`] and [`check::local`], and
/// [`Unjudged::InvalidConfiguration`] where a local file does not read as
/// TOML.
fn declared_by(
    projects: &impl Projects,
    folder: &str,
    texts: &[Text],
) -> Result<Configured, Unjudged> {
    let at = |file: &str| {
        let text = texts.iter().find(|text| text.file == file)?;
        Some(text.text.clone().into_bytes())
    };
    let read = check::held(projects, (at(OWN), at(PROJECT)), folder)?;
    let policy = policed(folder, read.as_ref())?;
    let mut locals: Vec<&Text> = texts
        .iter()
        .filter(|text| text.file != OWN && text.file != PROJECT)
        .collect();
    locals.sort_by(|one, other| one.file.cmp(&other.file));
    let locals = locals.into_iter().map(|text| {
        let document = projects
            .document(text.text.as_bytes(), &[])
            .map_err(|fault| Unjudged::InvalidConfiguration {
                file: text.file.clone(),
                line: Some(fault.line),
                why: Because::of(fault.why),
            })?;
        check::local(&document.unwrap_or_default(), &text.file)
    });
    let locals = locals.collect::<Result<Vec<_>, Unjudged>>()?;
    let (configuration, mut declarations) = match read {
        Some((configured, _, declarations)) => (Some(configured), declarations),
        None => (None, Declarations::default()),
    };
    declarations.locals = locals;
    Ok((configuration, declarations, policy, Vec::new()))
}
