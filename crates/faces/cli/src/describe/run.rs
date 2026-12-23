// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `describe` returns: the tree, the leaf at a path, or the refusal of a path that no leaf has; and what `--help` returns, that leaf with the schema of its result by name.

use formats::{Description, Outcome, Refusal, TreeEntry, TreeOption};
use serde_json::{Map, Value};

use crate::{OPTIONS, Ran, Tree};

/// Runs `describe` on `tree` with `args`.
///
/// With no `name` it returns the tree, and the next actions describe each
/// leaf. With the path of a leaf it returns that leaf, and the next action
/// lists the tree. Any other `name` is refused `unknown_name`, and the next
/// actions describe the nearest leaves and list the tree.
pub(crate) fn run(tree: &Tree, args: Map<String, Value>) -> Ran {
    let Some(name) = args.get("name").and_then(Value::as_str).map(str::to_owned) else {
        let described = Description::Tree(formats::Tree {
            leaves: tree
                .commands()
                .iter()
                .map(|command| TreeEntry {
                    path: command.leaf().path.clone(),
                    description: command.leaf().description.clone(),
                })
                .collect(),
            options: OPTIONS
                .iter()
                .map(|(name, description)| TreeOption {
                    name: (*name).to_owned(),
                    description: (*description).to_owned(),
                })
                .collect(),
        });
        let result = described.value();
        let next_actions = tree
            .commands()
            .iter()
            .map(|command| Tree::describing(&command.leaf().path))
            .collect();
        return (Outcome::Result { args, result }, next_actions);
    };
    let Some(command) = tree.command(&name) else {
        let refusal = Refusal::unknown_name(&name);
        let next_actions = tree.near(&name);
        let outcome = Outcome::Refusal {
            args: Some(args),
            refusal,
        };
        return (outcome, next_actions);
    };
    let result = Description::Leaf(Box::new(command.leaf().clone())).value();
    (Outcome::Result { args, result }, vec![Tree::listing()])
}

/// Returns what `--help` returns of the leaf whose path `args` names: what `describe` returns of it, with the schema of its result by its name, and the next actions describe it whole and list the tree. With no `name`, it is what `describe` returns: the tree.
pub(crate) fn help(tree: &Tree, args: Map<String, Value>) -> Ran {
    let named = args.get("name").and_then(Value::as_str);
    let Some(command) = named.and_then(|name| tree.command(name)) else {
        return run(tree, args);
    };
    let leaf = command.leaf().clone().by_name();
    let next_actions = vec![Tree::describing(&leaf.path), Tree::listing()];
    let result = Description::Leaf(Box::new(leaf)).value();
    (Outcome::Result { args, result }, next_actions)
}
