// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that the building engine answers in the native reading: the head's tree and the history, the configuration at the head's top, the head's commit and the base, both graphs built, the files that the change touches and the head does not read whole, and the default rules, with those that the configuration declares, judged on both (`docs/spec/check.md`).

use std::collections::BTreeMap;
use std::path::Path;

use declarations::{Declarations, Found, Grants, Refused, Resolved, Says, Why, resolve};
use graph::{Alignment, Base, Builder, FileId, Forest, Graph, Head};
use ports::{Caches, Parser, Projects, Revisions, Tree, TreeError, WorkingTrees};

use super::asked::Asked;
use super::building::{Building, through};
use super::contracts::contracts;
use crate::Because;
use crate::build;
use crate::check::{self, Judged, Misdeclared, Unjudged, Wrong};
use crate::impact;
use crate::resolve::{self, Side, refused, unbuilt};

/// Returns the moves from the base's tree `base` to the head's tree `head`,
/// as the trees tell them, each from a path of the base to a path of the
/// head (7.11 of `docs/spec/rules.md`); a move whose path is no text pairs
/// nothing, since no file of a graph stands at such a path.
///
/// # Errors
///
/// As [`Tree::moved_since`].
fn moves<H: Tree, B: Tree>(head: &H, base: &B) -> Result<check::Moves, TreeError> {
    let moved = head.moved_since(base)?;
    let texts = moved.into_iter().filter_map(|each| {
        let (from, to) = (each.from.text()?, each.to.text()?);
        Some((from.to_owned(), to.to_owned()))
    });
    Ok(texts.collect())
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the check of the change of the folder that `asked` names:
    /// its head, the working tree there, or the revision that `asked`
    /// names, against the base, each merge base of the head's commit and
    /// `base`, or of the default branch of the history's remote where
    /// `base` names none.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::judge`](super::Engine::judge).
    pub(super) fn judged(&self, asked: &Asked, base: Option<&str>) -> Result<Judged, Unjudged> {
        let folder = asked.folder();
        let trees = &self.outside().trees;
        let head = refused(folder, Side::Head);
        if let Some(at) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(&head)?;
            let tree = history.tree(at).map_err(&head)?;
            return self.judged_on(asked, (&tree, &history), base);
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(&head)?;
        let history = trees.history(Path::new(folder)).map_err(&head)?;
        self.judged_on(asked, (&tree, &history), base)
    }

    /// Returns the check of [`Building::judged`], whose head is `tree`, in
    /// the repository whose history is `history`.
    fn judged_on<T: Tree + Sync>(
        &self,
        asked: &Asked,
        (tree, history): (&T, &W::History),
        base: Option<&str>,
    ) -> Result<Judged, Unjudged> {
        let folder = asked.folder();
        let projects = &self.outside().projects;
        let entries = self.entries_of(folder, tree).map_err(unbuilt(Side::Head))?;
        let listed = through(folder, &entries).map_err(unbuilt(Side::Head))?;
        let read = check::configuration((tree, &listed), projects, folder, |error| {
            refused(folder, Side::Head)(error).into()
        })?;
        let policy = policed(folder, read.as_ref())?;
        let (configuration, declarations) = match read {
            Some((configured, _, declarations)) => (Some(configured), declarations),
            None => (None, Declarations::default()),
        };
        let resolved = resolve::resolved(history, folder, asked.revision(), base)?;
        let (snapshot, said, linked) = self
            .built_through(folder, tree, (&entries, &listed), asked.roots())
            .map_err(unbuilt(Side::Head))?;
        let (mut bases, mut snapshots, mut moved) = (Vec::new(), Vec::new(), Vec::new());
        for commit in &resolved.base.commits {
            let at_base = history.tree(commit).map_err(refused(folder, Side::Base))?;
            let (snapshot, said, _) = self
                .built(folder, &at_base, asked.roots())
                .map_err(unbuilt(Side::Base))?;
            moved.push(moves(tree, &at_base).map_err(refused(folder, Side::Head))?);
            bases.push((at_base, said));
            snapshots.push(snapshot);
        }
        let head = Graph::of(&snapshot);
        if let Some((policy, file)) = &policy
            && let Some(why) = impact::unmatched_declarations(policy, &head)
        {
            return Err(Unjudged::InvalidConfiguration {
                file: file.clone(),
                line: None,
                why: Because::of(why),
            });
        }
        let file = configuration.as_ref().map(|it| it.file.as_str());
        let plain: Vec<Graph<'_, Base>> = snapshots.iter().map(Graph::of).collect();
        let (made, forest, carried) = units_on(&head, &declarations, (&plain, &moved), file)?;
        let head = head.with_units(&forest);
        let base_graphs: Vec<Graph<'_, Base>> = plain
            .iter()
            .zip(&carried)
            .map(|(base, forest)| base.with_units(forest))
            .collect();
        // A file with no module name is no member of a default rule and no
        // file of a route of one, so reading it whole could change no breach
        // of either; a rule that the configuration declares may weigh it,
        // named or not; and one that a base names otherwise, or not at all,
        // is moved into what they judge (4.3 of `docs/spec/check.md`).
        let rules = declarations.judged();
        let refused = ids_once(&rules, &made, file)?;
        let weighed: Vec<_> = rules.iter().chain(&made.rules).cloned().collect();
        let unread = check::unread_of(&head, &said, &weighed);
        let named = |path: &str| head.file(path).and_then(|file| head.module(file));
        let named_at = |at: usize, path: &str| {
            let graph = base_graphs.get(at)?;
            graph.file(path).and_then(|file| graph.module(file))
        };
        let changed = check::changed((tree, &said), &bases, &unread, named, named_at);
        check::unread_refused(folder, changed)?;
        let graphs: Vec<(Graph<'_, Base>, &check::Moves)> =
            base_graphs.into_iter().zip(&moved).collect();
        let outside = (said.installers.as_slice(), linked.ignored.as_slice());
        let ruling = (
            (rules.as_slice(), made.rules.as_slice()),
            refused.as_slice(),
            findings(&head, &made, &weighed),
        );
        let checked = check::ruled_with(&head, &graphs, ruling, outside);
        Ok(Judged {
            commit: resolved.head,
            working: asked.revision().is_none(),
            base: resolved.base,
            configuration,
            refuses: checked.refuses,
            totals: checked.totals,
            rules: checked.rules,
            declarations: checked.declarations,
            new: checked.new,
            owed: checked.owed,
            paid: checked.paid,
            profile: build::profiled(&snapshot, &said, &linked, tree.revision()),
            contracts: contracts(tree, projects, folder, None).is_ok(),
        })
    }
}

/// Returns the policy that the configuration `read` of the folder at
/// `folder` holds in its table `impact`, where it holds one, with its
/// file: read as `impact` reads it, so that a policy that `impact` would
/// refuse refuses the check too.
///
/// # Errors
///
/// [`Unjudged::UnknownKey`] and [`Unjudged::InvalidConfiguration`], as the
/// policy's reading gives them.
fn policed(
    folder: &str,
    read: Option<&check::Read>,
) -> Result<Option<(::impact::Policy, String)>, Unjudged> {
    let Some((configured, Some((table, paths)), _)) = read else {
        return Ok(None);
    };
    let empty = Builder::default()
        .freeze()
        .map_err(|refused| crate::question::Unanswered::Unbuilt {
            folder: folder.to_owned(),
            why: refused.to_string(),
        })
        .map_err(unbuilt(Side::Head))?;
    let policy = impact::policy(&configured.file, (table, paths), &Graph::of(&empty))?;
    Ok(Some((policy, configured.file.clone())))
}

/// Returns the finding of the declarations that `found` is (13.9 of
/// `docs/spec/rules.md`).
fn misdeclared(found: &Found) -> Misdeclared {
    Misdeclared {
        code: found.code.clone(),
        place: found.place.clone(),
        what: match &found.says {
            Says::MatchesNothing(of, pattern) => Wrong::NoUnit(*of, found.alone, pattern.clone()),
            Says::NotExhaustive(child) => Wrong::NotExhaustive {
                child: child.clone(),
                why: found.why.clone(),
                fix: found.fix.clone(),
            },
            Says::SameName(unit) => Wrong::SameName(unit.clone()),
            Says::Unused { path, to } => Wrong::Unused {
                path: path.clone(),
                to: to.clone(),
            },
            Says::Overridden {
                grant,
                echoed,
                to,
                by,
            } => Wrong::Overridden((key(grant), echoed.clone()), to.clone(), by.clone()),
        },
    }
}

/// Returns the rules of units that share a name, judged on no graph, each
/// once (see [`once_each`]), and refuses a configuration two of whose rules
/// have one id, of `declared`, the rules that it declares and the default
/// rules, and of `made`, those that its units and their templates make and
/// those refused: a record carries each rule's id once (6.1 of
/// `docs/spec/record.md`), as two declared rules never share one. Two units
/// of other names make one id where a name holds a `/`, a layer is a path
/// or a template's rule has the name of another unit's structural rule, as
/// `x/layers` beside the layer `reads` of `x`, whether one table makes both
/// or two do.
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`] at the later line of the two, which
/// names the id and both lines.
fn ids_once(
    declared: &[rules::Declaration],
    made: &Resolved,
    file: Option<&str>,
) -> Result<Vec<(rules::Declaration, String)>, Unjudged> {
    let kept = once_each(&made.refused);
    let refused = kept.iter().map(|(rule, _)| rule);
    let mut seen: BTreeMap<&str, Option<u32>> = BTreeMap::new();
    for rule in declared.iter().chain(&made.rules).chain(refused) {
        let line = rule.place.as_ref().map(|place| place.line);
        let Some(other) = seen.insert(&rule.rule.id, line) else {
            continue;
        };
        let (first, second) = (other.min(line), other.max(line));
        let at = |line: Option<u32>| {
            line.map_or_else(|| "the program".to_owned(), |line| format!("line {line}"))
        };
        let why = Why::words("The rule id `")
            .quoting(&rule.rule.id)
            .then(&format!(
                "` is made twice, at {} and at {}: two units' names, with a layer's path or a template's rule after one of them, spell it alike. Give one of the units another name, with the `name` of its `[[units]]` or, where one `match` makes both, with a `[[units]]` for each; or give the layer or the rule another name.",
                at(first),
                at(second)
            ));
        return Err(Unjudged::InvalidConfiguration {
            file: file.unwrap_or_default().to_owned(),
            line: second,
            why: Because::of(why),
        });
    }
    Ok(kept)
}

/// Returns `refused`, the rules judged on no graph with why, each id of
/// each unit's name once: units that share a name make each of their
/// rules alike, and the record carries a rule's id once (6.1 of
/// `docs/spec/record.md`); rules of one id that units of other names make
/// are each kept, so that [`ids_once`] refuses them. Of those of one id and
/// one unit's name, the first by mode, words and place is kept, whatever
/// the order of the `[[units]]`.
fn once_each(refused: &[Refused]) -> Vec<(rules::Declaration, String)> {
    let mut kept: Vec<&Refused> = refused.iter().collect();
    let key = |refused: &&Refused| {
        let declared = &refused.declaration;
        (
            declared.rule.id.clone(),
            refused.unit.clone(),
            declared.mode,
            declared.why.clone(),
            declared.fix.clone(),
            declared.place.clone(),
        )
    };
    kept.sort_by_key(key);
    kept.dedup_by(|one, other| {
        one.declaration.rule.id == other.declaration.rule.id && one.unit == other.unit
    });
    kept.into_iter()
        .map(|refused| (refused.declaration.clone(), refused.why.clone()))
        .collect()
}

/// Returns the findings of the declarations that `made`, what they make
/// on the head `head`, tells beside the rules `weighed` that the check
/// judges: those of the units, and those of their grants (13.12, 13.13 of
/// `docs/spec/rules.md`).
fn findings(
    head: &Graph<'_, Head>,
    made: &Resolved,
    weighed: &[rules::Declaration],
) -> Vec<Misdeclared> {
    let of_grants = declarations::weighed(head, &made.grants, weighed);
    let found = made.found.iter().chain(&of_grants).map(misdeclared);
    found.chain(unmembered(head, made)).collect()
}

/// Returns the finding of each rule that a template gives whose every
/// instance on `head`, of those that `made` judges, matches nothing (1.24):
/// once, of the template, at the rule's line (14.6 of
/// `docs/spec/rules.md`). None of a rule that is an error (1.29).
fn unmembered(head: &Graph<'_, Head>, made: &Resolved) -> Vec<Misdeclared> {
    let mut found = Vec::new();
    for given in &made.given {
        let instances = given.rules.iter().filter_map(|id| {
            let at = made
                .rules
                .binary_search_by(|rule| rule.rule.id.as_str().cmp(id))
                .ok()?;
            Some(rules::declared(&made.rules.get(at)?.rule, head))
        });
        let unmatched: Result<Vec<_>, _> = instances.collect();
        let Ok(unmatched) = unmatched else {
            continue;
        };
        let none = |declared: &rules::Declared| declared.contains(&rules::Unmatched::Rule);
        if !unmatched.is_empty() && unmatched.iter().all(none) {
            found.push(Misdeclared {
                code: given.code.clone(),
                place: given.place.clone(),
                what: Wrong::Unmembered(given.id.clone()),
            });
        }
    }
    found
}

/// Returns the key of `grant`, an entry that grants.
const fn key(grant: &Grants) -> &'static str {
    match grant {
        Grants::Reads(_) => "reads",
        Grants::Publishes(_) | Grants::PublishesTo(_) => "publishes",
    }
}

/// The units that declarations make on a head: what they make there, the
/// head's forest, and each base's, carried by the pairing of its files.
type Made = (Resolved, Forest<Head>, Vec<Forest<Base>>);

/// Returns what `declarations`, read from the file `file`, make on `head`
/// and on each of `bases`, whose moves from the head are `moved` (13.1 of
/// `docs/spec/rules.md`).
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`] where the units make no forest.
fn units_on(
    head: &Graph<'_, Head>,
    declarations: &Declarations,
    (bases, moved): (&[Graph<'_, Base>], &[check::Moves]),
    file: Option<&str>,
) -> Result<Made, Unjudged> {
    let paths: Vec<&str> = head
        .files()
        .map(|file| head.path(file).unwrap_or_default())
        .collect();
    let made = resolve(declarations, &paths);
    let units = made.units.iter().map(|unit| {
        let files = unit
            .files
            .iter()
            .filter_map(|at| head.file(paths.get(*at)?));
        (unit.name.clone(), files.collect())
    });
    let forest = Forest::of(head, units).map_err(|tangled| Unjudged::InvalidConfiguration {
        file: file.unwrap_or_default().to_owned(),
        line: None,
        why: Because::of(
            Why::words("The units make no forest: ")
                .quoting(&format!("{tangled:?}"))
                .then("."),
        ),
    })?;
    let carried = bases
        .iter()
        .zip(moved)
        .map(|(base, moves)| {
            let pairs = moves.iter().map(|(from, to)| (from.as_str(), to.as_str()));
            let aligned = Alignment::of(*base, *head).moved(pairs);
            let placed = placed(declarations, base, &aligned);
            let placed = |name: &str| placed.get(name).cloned().unwrap_or_default();
            Forest::carried(&forest, base, |file| aligned.base_file(file), placed)
        })
        .collect();
    Ok((made, forest, carried))
}

/// Returns the files of `base` that no file of the head is paired with by
/// `aligned`, each under the name of each unit that `declarations` make of
/// it by its path on the base: a file that the head lacks, or an empty
/// `__init__.py` whose move the pairing does not see, is placed by its
/// path, as units are declared (13.1 of `docs/spec/rules.md`).
fn placed(
    declarations: &Declarations,
    base: &Graph<'_, Base>,
    aligned: &Alignment<'_, '_>,
) -> BTreeMap<String, Vec<FileId<Base>>> {
    let paths: Vec<&str> = base
        .files()
        .map(|file| base.path(file).unwrap_or_default())
        .collect();
    let unpaired: Vec<bool> = base
        .files()
        .map(|file| aligned.head_file(file).is_none())
        .collect();
    let mut placed: BTreeMap<String, Vec<FileId<Base>>> = BTreeMap::new();
    for unit in resolve(declarations, &paths).units {
        let files = unit
            .files
            .iter()
            .filter(|at| unpaired.get(**at) == Some(&true));
        let files = files.filter_map(|at| base.file(paths.get(*at)?));
        placed.entry(unit.name).or_default().extend(files);
    }
    placed
}
