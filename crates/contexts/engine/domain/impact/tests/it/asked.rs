// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of a recording ask: graphs and recordings written by hand, one change with what a recording shows of it, and what it owes.

use graph::{Alignment, Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};
use ordy_impact::{
    Actor, Chains, Change, Ran, Reason, Recorded, Recording, Selection, Start, Touch, Touches,
    Widened, select,
};

/// Returns a graph of `paths` and `edges`, each certain, at import by an
/// import statement.
pub(crate) fn frozen(paths: &[&str], edges: &[(&str, &str)]) -> Snapshot {
    let edges: Vec<(&str, &str, Certainty)> = edges
        .iter()
        .map(|(from, to)| (*from, *to, Certainty::Certain))
        .collect();
    built(paths, &edges)
}

/// Returns a graph of `paths` and `edges`, each with how surely, at import
/// by an import statement.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(crate) fn built(paths: &[&str], edges: &[(&str, &str, Certainty)]) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    for (from, to, certainty) in edges {
        let label = "import statement";
        builder.edge(from, to, *certainty, Loads::AtImport, label, None);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns a whole recording of `actors`, each path of `used` with the places of the actors that opened, loaded, listed and checked it.
pub(crate) fn recording(actors: Vec<Actor>, used: &[(&str, [&[u32]; 4])]) -> Recording {
    let recorded = Recorded {
        name: "r1".to_owned(),
        revision: "c1".to_owned(),
        ran: Ran::Whole,
        actors,
    };
    let used = used
        .iter()
        .map(|(path, by)| ((*path).to_owned(), by.map(<[u32]>::to_vec)));
    Recording::new(recorded, used)
}

/// What a test asks of one change: the graph of both sides, the Python files that it touches, every path that it touches with how, and the folders that the side lacking a path holds.
pub(crate) struct Asked<'a> {
    /// The graph of the base and of the head.
    pub(crate) graph: &'a Snapshot,
    /// The Python files that the change touches.
    pub(crate) touched: &'a [&'a str],
    /// Every path that the change touches, with how.
    pub(crate) touches: &'a [(&'a str, Touch)],
    /// The folders that the side lacking a path holds.
    pub(crate) held: &'a [&'a str],
}

/// Returns what the change that `asked` names owes with `recording`, each test with its chain.
pub(crate) fn selected(asked: &Asked<'_>, recording: &Recording) -> Selection {
    selected_beside(asked, recording, &[])
}

/// Returns what [`selected`] does, the files of `any` being those that may load any file.
pub(crate) fn selected_beside(asked: &Asked<'_>, recording: &Recording, any: &[&str]) -> Selection {
    selected_over(asked, recording, (any, &[]))
}

/// Returns what [`selected_beside`] does, another repository's tree standing at each path of `nested`.
pub(crate) fn selected_over(
    asked: &Asked<'_>,
    recording: &Recording,
    beside: (&[&str], &[&str]),
) -> Selection {
    told(asked, recording, beside).0
}

/// Returns the tests that the change owes, as [`selected_beside`] selects them, only for files of `any`.
pub(crate) fn widened_beside(
    asked: &Asked<'_>,
    recording: &Recording,
    any: &[&str],
) -> Option<Widened> {
    told(asked, recording, (any, &[])).1
}

/// Returns what [`selected_over`] does, and which of its tests are owed for a load alone.
fn told(
    asked: &Asked<'_>,
    recording: &Recording,
    (any, nested): (&[&str], &[&str]),
) -> (Selection, Option<Widened>) {
    let head: Graph<'_, Head> = Graph::of(asked.graph);
    let aligned = Alignment::of(Graph::of(asked.graph), head);
    let paths = asked
        .touches
        .iter()
        .map(|(path, touch)| ((*path).to_owned(), *touch));
    let nested = nested.iter().map(|path| (*path).to_owned());
    let touches = Touches::new(paths, |folder, _| asked.held.contains(&folder)).with_nested(nested);
    let change = Change::new(&aligned, asked.touched.iter().copied(), any.iter().copied());
    let changes = [change.recorded(touches, Some(recording))];
    let selection = select(&head, &changes, Chains::Kept);
    let widened = selection.widened(&changes);
    (selection, widened)
}

/// Returns each test that `selection` owes, by its path, with its reason.
pub(crate) fn reasons(selection: &Selection) -> Vec<(&str, &Reason)> {
    let tests = selection.tests.iter();
    tests
        .map(|test| (test.path.as_str(), &test.reason))
        .collect()
}

/// Returns a reason by the recording, its chain of `hops` certain hops ending at `start`.
pub(crate) const fn recorded(hops: usize, start: Start) -> Reason {
    Reason::Recorded {
        certainty: Certainty::Certain,
        hops,
        start,
    }
}

/// Returns a touched path as a start.
pub(crate) fn touched(path: &str) -> Start {
    Start::Touched(path.to_owned())
}
