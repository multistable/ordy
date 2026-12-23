// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's tree: every leaf, in the one list that the census reads.

use std::sync::Arc;

use ::run::Engine;

use crate::{
    Tree, check, dependents, describe, freeze, impact, init, migrate, profile, query, reach, why,
};

/// Returns the program's command tree, whose leaves that ask the engine ask `engine`. They stand in the order in which a newcomer needs them, which the tree's page keeps. A leaf is added by one entry here.
#[must_use]
pub fn tree(engine: Arc<dyn Engine>) -> Tree {
    Tree::new(vec![
        check::command(Arc::clone(&engine)),
        impact::command(Arc::clone(&engine)),
        init::command(Arc::clone(&engine)),
        why::command(Arc::clone(&engine)),
        reach::command(Arc::clone(&engine)),
        dependents::command(Arc::clone(&engine)),
        query::command(Arc::clone(&engine)),
        profile::command(Arc::clone(&engine)),
        migrate::command(Arc::clone(&engine)),
        freeze::command(engine),
        describe::command(),
    ])
}
