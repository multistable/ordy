// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each `[[exceptions]]` and `[[accept]]` read: its ends from its file's folder, and the words of each refusal of one (section 9 of `docs/spec/documents.md`).

use graph::Selector;
use ordy_declarations::{Entry, Table, Taken, Value, read, read_local};

/// Returns the text `text` as a value.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the table `name`, of one table at line 1 whose keys are `keys`, each on the line after the last from line 2.
fn document(name: &str, keys: &[(&str, Value)]) -> Table {
    let entries = keys
        .iter()
        .zip(2..)
        .map(|((key, value), line)| Entry {
            key: (*key).to_owned(),
            line,
            value: value.clone(),
        })
        .collect();
    let table = Table { line: 1, entries };
    Table {
        line: 1,
        entries: vec![Entry {
            key: name.to_owned(),
            line: 1,
            value: Value::List(vec![(1, Value::Table(table))]),
        }],
    }
}

/// Returns why the root whose one `name` table holds `keys` is refused; nothing where it is read.
fn refused(name: &str, keys: &[(&str, Value)]) -> String {
    read(&document(name, keys), "ordy.toml")
        .map_or_else(|fault| fault.to_string(), |_| String::new())
}

/// An exception and an accept of a local file are read with their ends from its folder, `..` its parent's, and with the rule that they name as written.
///
/// Scenario: the local file `shop/billing/ordy.toml` holds an exception of `names-no-store` from `ledger.py` to `../store`, and an accept of it from `ledger.py` to `["../store/shelf.py", "ext:httpx"]`, owned by `billing-team`.
///
/// Expected behavior:
/// - the exception sets aside `names-no-store`, from `//shop/billing/ledger.py` to `//shop/store`, with its why, at line 1;
/// - the accept sets aside `names-no-store`, from `//shop/billing/ledger.py` to `//shop/store/shelf.py union ext:httpx`, owned by `billing-team`.
#[test]
fn an_exception_and_an_accept_are_read_with_their_ends_from_their_file_s_folder() {
    let why = ("why", text("It moves."));
    let mut local = document(
        "exceptions",
        &[
            ("rule", text("names-no-store")),
            ("from", text("ledger.py")),
            ("to", text("../store")),
            why.clone(),
        ],
    );
    let accept = document(
        "accept",
        &[
            ("rule", text("names-no-store")),
            ("from", text("ledger.py")),
            (
                "to",
                Value::List(vec![(4, text("../store/shelf.py")), (4, text("ext:httpx"))]),
            ),
            why,
            ("owner", text("billing-team")),
        ],
    );
    local.entries.extend(accept.entries);

    let read = read_local(&local, "shop/billing/ordy.toml").unwrap();

    let said: Vec<(String, String, String, Taken, u32)> = read
        .asides
        .iter()
        .map(|aside| {
            (
                aside.rule.clone(),
                aside.from.to_string(),
                aside.to.to_string(),
                aside.taken.clone(),
                aside.place.line,
            )
        })
        .collect();
    let canonical = |text: &str| Selector::read(text, "").unwrap().to_string();
    assert_eq!(
        said,
        [
            (
                "names-no-store".to_owned(),
                canonical("//shop/billing/ledger.py"),
                canonical("//shop/store"),
                Taken::Exception,
                1
            ),
            (
                "names-no-store".to_owned(),
                canonical("//shop/billing/ledger.py"),
                canonical("//shop/store/shelf.py union ext:httpx"),
                Taken::Accept {
                    owner: "billing-team".to_owned()
                },
                1
            ),
        ]
    );
    assert!(read.asides.iter().all(|aside| aside.why == "It moves."));
}

/// Each fault of an exception or an accept is refused with its line and what to write: an end that follows edges or names the member in hand, a first end that names an external package, an exception that marks itself, as debt or as design, and a key that it must hold.
///
/// Scenario: the root holds, one at a time, an exception whose `from` is `reach(a.py)`, an accept whose `to` is `self`, an exception whose `from` is `ext:httpx`, one marked `debt`, one marked `design`, and an accept with no `owner`; each other key states what it must.
///
/// Expected behavior:
/// - each is refused at its key's line, or at its table's for a key that it lacks, with the words of the page's refusal and what to write: of the exception marked `debt`, an `[[accept]]` with its keys in its place.
#[test]
fn each_fault_of_an_exception_or_an_accept_is_refused_with_what_to_write() {
    let exception = |from: &str, mark: Option<&str>| {
        let mut keys = vec![
            ("rule", text("one")),
            ("from", text(from)),
            ("to", text("b.py")),
        ];
        keys.extend(mark.map(|mark| ("mark", text(mark))));
        keys.push(("why", text("It is.")));
        refused("exceptions", &keys)
    };
    let accept = |to: &str, owner: Option<&str>| {
        let mut keys = vec![
            ("rule", text("one")),
            ("from", text("a.py")),
            ("to", text(to)),
            ("why", text("It is.")),
        ];
        keys.extend(owner.map(|owner| ("owner", text(owner))));
        refused("accept", &keys)
    };

    let said = [
        exception("reach(a.py)", None),
        accept("self", Some("me")),
        exception("ext:httpx", None),
        exception("a.py", Some("debt")),
        exception("a.py", Some("design")),
        accept("b.py", None),
    ];

    assert_eq!(
        said,
        [
            "Line 3: `exceptions[1].from` names an end by a set that follows edges, names the member in hand, or names what no import starts from. Name it by paths, units and kinds.",
            "Line 4: `accept[1].to` names an end by a set that follows edges, names the member in hand, or names what no import starts from. Name it by paths, units and kinds, and external packages by `ext:` and missing names by `missing:`.",
            "Line 3: `exceptions[1].from` names an end by a set that follows edges, names the member in hand, or names what no import starts from. Name it by paths, units and kinds.",
            "Line 5: `exceptions[1].mark` marks an exception as debt, and an exception is design alone: debt is taken on by an accept. Write in its place an `[[accept]]` with `rule`, `from`, `to`, `why` and `owner`, which takes on the breaches whose two ends it names.",
            "Line 5: `exceptions[1].mark` marks an exception, which is design by being one. Take `mark` out.",
            "Line 1: `[[accept]]` states no `owner`, which it must hold.",
        ]
    );
}
