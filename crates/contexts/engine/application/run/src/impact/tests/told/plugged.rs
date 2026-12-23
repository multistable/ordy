// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that these tests change: a package that a test reaches a call of, whose module nothing names.

use super::super::{SHOP, with};

/// The text of a file that loads, on line 3, a module whose name it makes as it runs.
pub(super) const PLUGINS: &str = "import importlib\n\nloaded = importlib.import_module(name())\n";

/// Returns [`SHOP`] beside `shop/plugins.py`, which holds [`PLUGINS`], and `tests/test_plugins.py`, which loads it.
pub(super) fn plugged() -> Vec<(&'static str, &'static str)> {
    let base = with(&SHOP, "shop/plugins.py", PLUGINS);
    with(&base, "tests/test_plugins.py", "import shop.plugins\n")
}
