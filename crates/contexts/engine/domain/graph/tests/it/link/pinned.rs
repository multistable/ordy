// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pin of what linking gives: a digest of what `link`, `roots`, `kind`
//! and a freeze give over fixed inputs, held beside [`LINKER`], so that a
//! change to what they give that does not raise [`LINKER`] fails, before a
//! cache keyed by linking's number keeps a wrong graph; and
//! `pinned/relinked.rs` holds each file of the inputs relinked alone equal
//! to the input linked whole.
//!
//! The inputs are codebases drawn from a fixed seed by `written.rs`, under
//! given roots, under the roots of several projects and as the small ones
//! of two to four projects, each once as drawn and once varied, so that
//! its statements stand in every guard, its packages define every kind of
//! name, `__path__` by a function among them, and some under
//! `if TYPE_CHECKING:`, its lists of lazy modules change in every way, as
//! `pinned/lazy.rs` varies them,
//! are guarded and are written after the imports, and test files in each
//! of `kind`'s ways, and beside them, import several roots of the standard
//! library; the cases of `pinned/cases.rs`, each for a reading that no
//! drawn codebase meets; and the trees of the reference model's recorded
//! families, each under its roots given and under its projects. Each is
//! read as a run reads it: its roots found by `roots` from its projects'
//! states, each project stating its roots, a root judged by a path under
//! it, nothing, a form not read or an invalid file, each file of the kind
//! that `kind` reads, then linked and frozen. The digest is the seal, the
//! first 8 bytes of the SHA-256, of each list of `LINKER_READS` whole, what
//! linking reads that no codebase gives, then of what each input gives,
//! each part after its length: the roots found, with the codebase's roots,
//! the roots dropped and the projects passed over that they give, or why
//! there are none; then why it is not linked, or the statements counted,
//! the names that several files bear, the missing imports at an ignored
//! path, the names that each file asked, which a kept graph's layer of
//! names keeps, and the snapshot's bytes or why it does not freeze. Of the paths
//! that linking asks of, one in two is ignored, as a hash of the path
//! says. A census holds that the inputs reach every line of
//! `pinned/census.rs`, what linking reads and gives, and every line they
//! reach is one of it. Of the code, the pin holds what its inputs reach; a
//! change that gives the same for each moves nothing. No input is refused
//! for a path given twice with two kinds, and no name that an import looks
//! up opens with a dot: the pin holds neither.
//!
//! The digest moves in two ways, and the pin is written again in each, as
//! the line that the test's message gives in place of `PINNED` below.
//! Where what linking gives for some codebase has changed, [`LINKER`] is
//! raised first, so that the pin's number moves with it. Where nothing that
//! it gives has changed, and the digest moved because the toolchain, the
//! random generator, the seal, the layout of a snapshot or the inputs
//! themselves did, the pin is written again at the same number, in that
//! change, which says why for its reviewer to read.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::num::NonZeroU32;

use facts::{
    Clause, Defined, Enclosure, Facts, Guard, Import, Imported, ParseStatus, Place, Within, seal,
};
use fastrand::Rng;
use model::recorded::families;
use ordy_graph::{
    Codebase, Found, Graph, Head, LINKER, LINKER_READS, LazyMode, Project, StatedRoot, States,
    Unfound, Written as File, kind, link_ignoring, roots,
};

use crate::recorded::facts_of;
use crate::written::{Layout, Written, in_projects, small, written};

mod cases;
mod census;
mod lazy;
mod relinked;

use census::{CENSUS, census};
use lazy::lazy_lists;

/// What linking gives over the inputs below, as a digest, with the number
/// of linking that gave it: written again at a raised number, or at the
/// same one with the reason in the change, as the module's doc says.
const PINNED: (u32, &str) = (13, "e982407f911299d1");

/// The files that a varied codebase holds beside its own: a name that
/// `kind` reads as a test file's in each of its ways, a test folder that is
/// not the first, names that are close to those ways and are none, a
/// folder whose name opens with that of a test folder, and a folder whose
/// name is a keyword.
const TESTS: [&str; 11] = [
    "tests/drawn.py",
    "test_drawn.py",
    "drawn_test.py",
    "conftest.py",
    "pkg/tests/helpers.py",
    "test/drawn.py",
    "testing.py",
    "latest.py",
    "tests.py",
    "tests_x/drawn.py",
    "async/drawn.py",
];

/// The seed of the drawn codebases.
const SEED: u64 = 218;
/// How many codebases of each kind the seed draws.
const DRAWN: usize = 120;

/// One input: its files' paths and facts, the roots given, each project's
/// folder with what its file states, and its lazy mode.
struct Input {
    /// Each file's path, in the order given.
    paths: Vec<String>,
    /// Each file's facts, in the order of `paths`.
    facts: Vec<Facts>,
    /// The roots given; none where the projects give them.
    given: Vec<String>,
    /// Each project's folder, with what its file states.
    projects: Vec<(String, States)>,
    /// The lazy mode of the run.
    lazy: LazyMode,
}

impl Input {
    /// Returns the roots found of the input, as `roots` finds them from its
    /// paths, its roots given and what its projects state.
    fn found(&self) -> Result<Found, Unfound> {
        let paths: Vec<&str> = self.paths.iter().map(String::as_str).collect();
        let given: Vec<&str> = self.given.iter().map(String::as_str).collect();
        let projects: Vec<Project<'_>> = self
            .projects
            .iter()
            .map(|(folder, states)| Project {
                folder,
                states: states.clone(),
            })
            .collect();
        roots(&paths, &given, &projects)
    }
}

/// Returns what the file of a project that gives `roots` states, drawn
/// from `rng`: those roots, each judged by itself or by a path under it,
/// the first stated twice one time in two, three times in six; and else
/// nothing, a form not read or an invalid file.
fn states(rng: &mut Rng, roots: &[String]) -> States {
    match rng.usize(0..6) {
        0 => States::Nothing,
        1 => States::NotRead,
        2 => States::Invalid,
        _ => {
            let mut stated: Vec<StatedRoot> = roots
                .iter()
                .filter_map(|root| match rng.usize(0..3) {
                    0 => StatedRoot::judged_by(root, &format!("{root}/a")),
                    _ => Some(StatedRoot::itself(root)),
                })
                .collect();
            if rng.bool() {
                stated.extend(stated.first().cloned());
            }
            States::Roots(stated)
        }
    }
}

/// Returns the member of `items` at `turn`, counted round from the first.
fn turned<T: Copy>(items: &[T], turn: usize) -> Option<T> {
    items.get(turn.checked_rem(items.len())?).copied()
}

/// Returns `facts`, of the files at `paths`, varied by their place `at`:
/// each `if` that a statement stands in made one of the other guards, each
/// definition but of `__path__` made a class or a function, and one of
/// `__path__` in three a function, a package's definitions in two under
/// `if TYPE_CHECKING:`, its lists of lazy modules as `lazy_lists` varies
/// them, one import in five used while its module loads, the first
/// `import a.b` of one file in five made `import a.b.__init__`, the first `from a import b` of one
/// package's file in two made to bind `__getattr__`, and one file in seven
/// not read.
fn varied(mut facts: Vec<Facts>, paths: &[String], at: usize) -> Vec<Facts> {
    let guards = [
        Guard::Try(Clause::Try { finally: true }),
        Guard::Try(Clause::Except { finally: false }),
        Guard::Try(Clause::Except { finally: true }),
        Guard::Try(Clause::Else { finally: false }),
        Guard::Try(Clause::Else { finally: true }),
        Guard::Try(Clause::Finally),
        Guard::For,
        Guard::While,
        Guard::Match,
        Guard::If,
    ];
    for (file, facts) in facts.iter_mut().enumerate() {
        let turn = at + file;
        for (place, enclosure) in facts.enclosures.iter_mut().enumerate() {
            if enclosure.within == Within::Guard(Guard::If)
                && let Some(guard) = turned(&guards, turn + place)
            {
                enclosure.within = Within::Guard(guard);
            }
        }
        let package = paths
            .get(file)
            .is_some_and(|path| path.ends_with("__init__.py"));
        let checking = u32::try_from(facts.enclosures.len()).ok();
        let checked = package && !turn.is_multiple_of(2);
        if checked {
            facts.enclosures.push(Enclosure {
                within: Within::Guard(Guard::TypeChecking),
                inside: None,
            });
        }
        for (place, definition) in facts.definitions.iter_mut().enumerate() {
            let kinds = [Defined::Class, Defined::Function, Defined::Assignment];
            if let Some(defined) =
                turned(&kinds, turn + place).filter(|_| definition.name != "__path__")
            {
                definition.defined = defined;
            }
            if definition.name == "__path__" && turn.is_multiple_of(3) {
                definition.defined = Defined::Function;
            }
            if checked && definition.within.is_none() {
                definition.within = checking;
            }
        }
        lazy_lists(facts, turn);
        for import in &mut facts.imports {
            if turn.is_multiple_of(5) {
                import.used_while_loading = Some(import.place);
            }
        }
        let module = facts
            .imports
            .iter_mut()
            .find_map(|import| match &mut import.imported {
                Imported::Module { module, .. } => Some(module),
                Imported::Name { .. } | Imported::Star { .. } => None,
            });
        if let Some(module) = module.filter(|_| turn.is_multiple_of(5)) {
            module.push_str(".__init__");
        }
        let named = facts
            .imports
            .iter_mut()
            .find_map(|import| match &mut import.imported {
                Imported::Name { alias, .. } => Some(alias),
                Imported::Module { .. } | Imported::Star { .. } => None,
            });
        if let Some(alias) = named.filter(|_| package && turn.is_multiple_of(2)) {
            *alias = Some("__getattr__".to_owned());
        }
        if turn.is_multiple_of(7) {
            facts.header.parse = ParseStatus::NotUtf8 { offset: 0 };
        }
    }
    facts
}

/// Returns the input of `drawn`, its projects' files drawn from `rng`, with
/// its facts as drawn, and varied by its place `at` beside the files of
/// `TESTS`, each importing five roots of the standard library.
fn of_drawn(drawn: &Written, rng: &mut Rng, at: usize) -> [Input; 2] {
    let (given, projects) = match &drawn.layout {
        Layout::Given(given) => (given.clone(), Vec::new()),
        Layout::Projects(projects) => (
            Vec::new(),
            projects
                .iter()
                .map(|(folder, roots)| (folder.clone(), states(rng, roots)))
                .collect(),
        ),
    };
    let input = |facts| Input {
        paths: drawn.paths.clone(),
        facts,
        given: given.clone(),
        projects: projects.clone(),
        lazy: drawn.lazy,
    };
    let mut varied = input(varied(drawn.facts(), &drawn.paths, at));
    let mut test = drawn.facts().swap_remove(0);
    for (line, module) in (1..).zip(["os", "json", "tomllib", "sys", "collections.abc"]) {
        test.imports.push(Import {
            imported: Imported::Module {
                module: module.to_owned(),
                alias: None,
            },
            place: Place {
                line: NonZeroU32::MIN.saturating_add(line),
                column: NonZeroU32::MIN,
            },
            within: None,
            lazy: false,
            used_while_loading: None,
        });
    }
    for path in TESTS {
        varied.paths.push(path.to_owned());
        varied.facts.push(test.clone());
    }
    [input(drawn.facts()), varied]
}

/// Returns every input, in a fixed order: the drawn codebases, the cases
/// written by hand, then the recorded trees.
fn inputs() -> Vec<Input> {
    let mut random = Rng::with_seed(SEED);
    let mut inputs = Vec::new();
    for at in 0..DRAWN {
        for draw in [written, in_projects, small] {
            let drawn = draw(&mut random);
            inputs.extend(of_drawn(&drawn, &mut random, at));
        }
    }
    inputs.extend(cases::cases());
    for (_, trees) in families() {
        for tree in trees {
            let paths: Vec<String> = tree.files.iter().map(|(path, _)| path.clone()).collect();
            let facts: Vec<Facts> = tree.files.iter().map(|(_, text)| facts_of(text)).collect();
            let stating = |(folder, roots): (String, Vec<String>)| {
                let stated = roots.iter().map(|root| StatedRoot::itself(root));
                (folder, States::Roots(stated.collect()))
            };
            let input = |given, projects| Input {
                paths: paths.clone(),
                facts: facts.clone(),
                given,
                projects,
                lazy: LazyMode::Normal,
            };
            inputs.push(input(
                tree.orders().into_iter().next().unwrap_or_default(),
                Vec::new(),
            ));
            inputs.push(input(
                Vec::new(),
                tree.by_project().into_iter().map(stating).collect(),
            ));
        }
    }
    inputs
}

/// Returns what `input` gives, each part as bytes, with the lines of the
/// census that it reaches: the roots found, with the codebase's roots, the
/// roots dropped and the projects passed over that they give, or why there
/// are none, then why it is not linked, or the statements counted, the names that several
/// files bear, the missing imports at an ignored path, one path in two ignored, the
/// names asked, and the snapshot's bytes or why it does not freeze.
fn given(input: &Input) -> (Vec<Vec<u8>>, Vec<&'static str>) {
    // One path in two is ignored, as a hash of the path says.
    let ignores = |path: &str| {
        let hash = path.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
        hash.is_multiple_of(2)
    };
    let found = match input.found() {
        Ok(found) => found,
        Err(unfound) => return (vec![format!("{unfound:?}").into_bytes()], Vec::new()),
    };
    let codebase = Codebase {
        files: input
            .paths
            .iter()
            .zip(&input.facts)
            .map(|(path, facts)| File {
                path,
                kind: kind(path),
                facts,
            })
            .collect(),
        found: &found,
        lazy: input.lazy,
    };
    let mut parts = vec![
        format!("{found:?}").into_bytes(),
        format!("{:?}", (found.roots(), found.dropped(), found.passed())).into_bytes(),
    ];
    let builder = match link_ignoring(&codebase, &ignores) {
        Ok(builder) => builder,
        Err(twice) => {
            parts.push(format!("{twice:?}").into_bytes());
            return (parts, Vec::new());
        }
    };
    parts.push(format!("{:?}", builder.statements()).into_bytes());
    parts.push(format!("{:?}", builder.borne()).into_bytes());
    parts.push(format!("{:?}", builder.declarations()).into_bytes());
    parts.push(format!("{:?}", builder.ignored()).into_bytes());
    parts.push(format!("{:?}", builder.unresolved_calls()).into_bytes());
    parts.push(format!("{:?}", builder.asks()).into_bytes());
    let reached = match builder.clone().freeze() {
        Ok(snapshot) => {
            let reached = census(&codebase, &builder, &Graph::<'_, Head>::of(&snapshot));
            parts.push(snapshot.into_bytes());
            reached.into_iter().collect()
        }
        Err(refused) => {
            parts.push(format!("{refused:?}").into_bytes());
            Vec::new()
        }
    };
    (parts, reached)
}

/// Returns the digest of `parts`, in hexadecimal: their seal, each after its length.
fn digest(parts: &[Vec<u8>]) -> String {
    let lengths: Vec<[u8; 8]> = parts
        .iter()
        .map(|part| (part.len() as u64).to_le_bytes())
        .collect();
    let mut sealed: Vec<&[u8]> = Vec::new();
    for (length, part) in lengths.iter().zip(parts) {
        sealed.push(length);
        sealed.push(part);
    }
    seal(&sealed).iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// What linking gives over the fixed inputs moves only with linking's number, as the pin beside `LINKER` holds them.
///
/// Scenario: the inputs are 120 codebases of each of the three kinds that `written.rs` draws, from the seed 218, each as drawn and varied so that its statements stand in every guard, its packages define classes and functions, `__path__` by a function, names under `if TYPE_CHECKING:` and `__getattr__` by an import, its lists of lazy modules are extended, set twice, guarded, written after the imports, removed from and deleted, an import names `a.b.__init__` and one file in seven is not read, beside the eleven files of `TESTS`, each importing five roots of the standard library; each project's file drawn to state its roots, a root judged by a path under it, a root stated twice, nothing, a form not read or an invalid file; the fourteen cases written by hand; and each tree of the reference model's recorded families, under its roots given in their first order and under its projects; each is read by `roots`, `kind` and `link` and frozen, and what it gives is sealed, each part after its length, after each list of `LINKER_READS` whole.
///
/// Expected behavior:
/// - where the digest differs from the pin's and `LINKER` is the pin's number, the test fails, naming both digests and the number, and gives the two ways on: a raise where what linking gives changed, or the line to write at the same number where nothing did, with the reason in the change;
/// - otherwise the pin is `LINKER`'s number and the digest, and the message gives the line to write where they differ;
/// - the inputs reach every line of the census, what linking reads and what it gives;
/// - every line that the inputs reach is a line of the census.
#[test]
fn what_linking_gives_moves_only_with_its_number() {
    let mut parts: Vec<Vec<u8>> = LINKER_READS
        .iter()
        .map(|list| format!("{list:?}").into_bytes())
        .collect();
    let mut reached = BTreeSet::new();
    for input in inputs() {
        let (given, lines) = given(&input);
        parts.extend(given);
        reached.extend(lines);
    }
    let lacking: Vec<&str> = CENSUS
        .iter()
        .copied()
        .filter(|line| !reached.contains(line))
        .collect();
    let unnamed: Vec<&str> = reached
        .iter()
        .copied()
        .filter(|line| !CENSUS.contains(line))
        .collect();
    let digest = digest(&parts);
    let number = LINKER;
    let (pinned_number, pinned) = PINNED;
    let line = format!("const PINNED: (u32, &str) = ({number}, \"{digest}\");");

    assert!(
        digest == pinned || number != pinned_number,
        "What linking gives over the pinned inputs has changed: its digest is {digest}, the pin's {pinned}, and `LINKER` is still {number}. Where what `link`, `roots`, `kind` or a freeze gives for some codebase changed, raise `LINKER` in `src/link/read.rs`, then write the line that this test gives in place of `PINNED` in `tests/it/link/pinned.rs`. Where it gives the same and the digest moved with the toolchain, the random generator, the seal, the layout of a snapshot or the inputs, write `{line}` in place of `PINNED`, and say why in the change, for its reviewer to read."
    );
    assert_eq!(
        (number, digest.as_str()),
        PINNED,
        "`LINKER` is {number} and the pin was written at {pinned_number}: write `{line}` in place of `PINNED` in `tests/it/link/pinned.rs`."
    );
    assert!(
        lacking.is_empty(),
        "No input reaches {lacking:?}: add one that does."
    );
    assert!(
        unnamed.is_empty(),
        "The inputs reach {unnamed:?}, which no line of the census names: add each to `CENSUS` in `tests/it/link/pinned/census.rs`."
    );
}
