// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page's example recording, as its lines and as the reader returns it, and a way to plant a change in one of its lines.

use serde_json::Value;

use crate::{Actor, Ran, Recording, Used};

/// The example recording of 6.5 of `docs/spec/impact.md`, its lines each ended by a line feed.
pub(super) const EXAMPLE: &str = concat!(
    r#"{"format_version":1,"producer":"example-recorder 1.0.0","name":"r7","commit":"9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b","whole":true,"actors":[{"test":"tests/test_prices.py"},{"folder":"tests/api"},{"run":true},{"file":"shop/files.py"}]}"#,
    "\n",
    r#"{"path":"shop/prices.yaml","opened":[0,3],"checked":[1]}"#,
    "\n",
    r#"{"path":"shop/plugins","listed":[0]}"#,
    "\n",
    r#"{"path":"shop/plugins/tax.py","loaded":[0]}"#,
    "\n",
    r#"{"path":"**","listed":[2]}"#,
    "\n",
);

/// Returns what `path` was used for: the places of each use, in the order opened, loaded, listed and checked.
pub(super) fn used(path: &str, by: [&[u32]; 4]) -> Used {
    Used {
        path: path.to_owned(),
        by: by.map(<[u32]>::to_vec),
    }
}

/// Returns the recording that the example states, its paths in their order.
pub(super) fn example() -> Recording {
    Recording {
        version: 1,
        producer: "example-recorder 1.0.0".to_owned(),
        name: "r7".to_owned(),
        commit: "9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b".to_owned(),
        ran: Ran::Whole,
        actors: vec![
            Actor::Test("tests/test_prices.py".to_owned()),
            Actor::Folder("tests/api".to_owned()),
            Actor::Run,
            Actor::File("shop/files.py".to_owned()),
        ],
        paths: vec![
            used("**", [&[], &[], &[2], &[]]),
            used("shop/plugins", [&[], &[], &[0], &[]]),
            used("shop/plugins/tax.py", [&[], &[0], &[], &[]]),
            used("shop/prices.yaml", [&[0, 3], &[], &[], &[1]]),
        ],
    }
}

/// Returns the example with its line `line`, counted from 1, changed by `plant`, each line ended by a line feed.
pub(super) fn planted(line: usize, plant: impl FnOnce(&mut Value)) -> String {
    let mut plant = Some(plant);
    EXAMPLE
        .lines()
        .enumerate()
        .map(|(at, text)| {
            let mut value: Value = serde_json::from_str(text).unwrap();
            if at + 1 == line
                && let Some(plant) = plant.take()
            {
                plant(&mut value);
            }
            value.to_string() + "\n"
        })
        .collect()
}
