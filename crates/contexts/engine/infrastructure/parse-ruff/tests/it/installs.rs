// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a file installs names at load: whether its text writes, anywhere
//! in it, to `sys.modules`, `sys.meta_path` or `sys.path_hooks`, through the
//! `sys` that it imports or a name that it binds to one of the three. Each
//! expected answer is read off the source by what Python's import system
//! reads: a name in `sys.modules` is returned by an import, and a finder in
//! `sys.meta_path`, or a hook in `sys.path_hooks`, may give a module that no
//! file gives.

use crate::given::read;

/// Returns whether each of `sources` installs names, in their order.
fn installs(sources: &[&str]) -> Vec<bool> {
    sources.iter().map(|source| read(source).installs).collect()
}

/// A file installs names where it writes to one of the three lists of `sys`, by each form of write, at its top or in a function's body.
///
/// Scenario: twelve files that import `sys`, each writing once: an item of `sys.modules` assigned, assigned with an annotation, and added to; its `setdefault`, `update` and `__setitem__` called; `sys.meta_path`'s `append` and `insert` called, and `+=` to it; `sys.path_hooks`'s `extend` called; a write of `sys.modules` in a function's body; and a package whose `__init__.py` writes `sys.modules[__name__ + ".virt"]`.
///
/// Expected behavior:
/// - each of the twelve installs names: each write may put into `sys.modules` a module that no file gives, or a finder or hook that gives one, and a function's body may run while the file loads.
#[test]
fn a_file_installs_names_where_it_writes_to_one_of_the_three_lists_of_sys() {
    let sources = [
        "import sys\nsys.modules[\"a\"] = sys\n",
        "import sys\nsys.modules[\"a\"]: object = sys\n",
        "import sys\nsys.modules[\"a\"] += 1\n",
        "import sys\nsys.modules.setdefault(\"a\", sys)\n",
        "import sys\nsys.modules.update({\"a\": sys})\n",
        "import sys\nsys.modules.__setitem__(\"a\", sys)\n",
        "import sys\nsys.meta_path.append(Finder())\n",
        "import sys\nsys.meta_path.insert(0, Finder())\n",
        "import sys\nsys.meta_path += [Finder()]\n",
        "import sys\nsys.path_hooks.extend([hook])\n",
        "import sys\ndef register(name, module):\n    sys.modules[name] = module\n",
        "import sys, types\n_m = types.ModuleType(__name__ + \".virt\")\n_m.X = 1\nsys.modules[__name__ + \".virt\"] = _m\n",
    ];

    let answers = installs(&sources);

    assert_eq!(answers, [true; 12]);
}

/// A file installs names through the `sys` it imports under another name, and through a name that it binds to one of the three lists.
///
/// Scenario: five files: `import sys as s` and an item of `s.modules` assigned; `from sys import modules` and its `setdefault` called; `from sys import meta_path as finders` and its `append` called; `hooks = sys.path_hooks` and its `insert` called, the write in a function's body; and `import os, sys as system` with `system.modules.update` called.
///
/// Expected behavior:
/// - each of the five installs names: the name it writes through is `sys`, or one of the three, by the binding the file makes.
#[test]
fn a_file_installs_names_through_a_name_that_it_binds_to_sys_or_to_one_of_the_lists() {
    let sources = [
        "import sys as s\ns.modules[\"a\"] = s\n",
        "from sys import modules\nmodules.setdefault(\"a\", None)\n",
        "from sys import meta_path as finders\nfinders.append(Finder())\n",
        "import sys\nhooks = sys.path_hooks\ndef install():\n    hooks.insert(0, hook)\n",
        "import os, sys as system\nsystem.modules.update({})\n",
    ];

    let answers = installs(&sources);

    assert_eq!(answers, [true; 5]);
}

/// A file installs names through a `sys` that it imports, or a list that it binds, in a function's or a class's body.
///
/// Scenario: three files: a function that imports `sys` and assigns an item of `sys.modules`; a class whose body imports `meta_path` from `sys` as `finders` and calls its `append`; and a function that imports `sys`, binds `sys.path_hooks` to `hooks` and calls its `insert`.
///
/// Expected behavior:
/// - each of the three installs names: a name is bound to `sys` or to one of the lists in any scope, and a write through it is read wherever it stands.
#[test]
fn a_file_installs_names_through_a_name_that_it_binds_in_a_function_or_a_class() {
    let sources = [
        "def install(name, module):\n    import sys\n    sys.modules[name] = module\n",
        "class Loader:\n    from sys import meta_path as finders\n    finders.append(Finder())\n",
        "def install():\n    import sys\n    hooks = sys.path_hooks\n    hooks.insert(0, hook)\n",
    ];

    let answers = installs(&sources);

    assert_eq!(answers, [true; 3]);
}

/// A file that reads the three lists, writes to another list of `sys`, or writes through a name that is not bound to `sys` installs nothing.
///
/// Scenario: ten files: one that reads an item of `sys.modules` and calls its `get`; one that deletes an item of it and calls its `pop`; one that appends to `sys.path`; one that writes an item of `modules` with no `sys` imported; one that writes an item of `other.modules` where `other` is imported; one that imports `modules` from `os`; one that writes through `getattr(sys, "modules")`; one that calls `sys.modules.copy`; one with no write at all; and one that binds `sys.modules` to a name and only reads it.
///
/// Expected behavior:
/// - none of the ten installs names: a read, a deletion, `sys.path` and a name bound to something else put no module where an import finds it, and `getattr` is a way of binding that is not read.
#[test]
fn a_file_that_reads_the_lists_or_writes_through_another_name_installs_nothing() {
    let sources = [
        "import sys\nx = sys.modules[\"a\"]\ny = sys.modules.get(\"b\")\n",
        "import sys\ndel sys.modules[\"a\"]\nsys.modules.pop(\"b\", None)\n",
        "import sys\nsys.path.append(\"lib\")\n",
        "modules[\"a\"] = None\n",
        "import other\nother.modules[\"a\"] = None\n",
        "from os import modules\nmodules[\"a\"] = None\n",
        "import sys\ngetattr(sys, \"modules\")[\"a\"] = None\n",
        "import sys\nseen = sys.modules.copy()\n",
        "import sys\nprint(sys.argv)\n",
        "import sys\nloaded = sys.modules\nnames = list(loaded)\n",
    ];

    let answers = installs(&sources);

    assert_eq!(answers, [false; 10]);
}
