// SPDX-License-Identifier: MIT OR Apache-2.0
//! A computed string's values, kept where they may name a module or a
//! package, and a call that imports a module by its name, lists the modules
//! under a package or runs Python, with what its argument that names
//! modules may be.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use super::place::Place;

/// Holds what a computed string may be, an f-string, a `+`, a `%`, a
/// `.format` or a `.join` that the file writes, where that may name a module
/// or a package under which one stands: a name that the file's place gives
/// it to start with, if any, then the strings that may follow.
///
/// A folded string is kept only where it may name a module or a package:
/// known strings, those of them that read as dotted names; an open value
/// whose prefix holds a dot and reads as the start of a dotted name; and,
/// after an anchor, known strings or a prefix that are empty or start with a
/// dot that a dotted name follows. Of the strings that the expression can
/// be, every one that may name a module or a package so is one that the
/// folded strings kept for it admit, as the file's own text sets the names
/// it reads; they may admit more. An expression that reads the name of a
/// loop over constants, or a `.join` of a conditional or of a starred item,
/// is kept as several folded strings, one for each way that it may take,
/// where each way that is not kept names no module so. Not admitted so: a name that a metaclass's `__prepare__`
/// gives a class's body, which no text of the file sets; and a write that
/// reaches the module, `sys` or `builtins` otherwise than the forms that the
/// extractor reads, such as `import_module(__name__).X = …`,
/// `getattr(builtins, "exec")` or a name bound to `sys` by an assignment.
///
/// The facts hold one folded string for each anchor and value in each
/// innermost enclosure, where the first of them is written: how many times
/// a file writes it there is not kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folded {
    /// A name that the file's place gives, which the value starts with,
    /// where it starts with one.
    pub start: Option<Anchor>,
    /// What follows the anchor, or the whole string where there is none.
    pub value: Values,
    /// Where the first computed string of this value in its enclosure
    /// starts.
    pub place: Place,
    /// The innermost body or guard that it stands in, by its index among the
    /// facts' enclosures; none at the top level of its module.
    pub within: Option<u32>,
}

/// Names what a computed string may be: these strings, or any string that
/// starts and ends so.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Values {
    /// These strings and no other, in order, each once; no string, where
    /// the list is empty.
    Known(Vec<String>),
    /// Every string that starts with the prefix and ends with the suffix,
    /// the two of which may share characters of a string; any string, where
    /// both are empty.
    Open {
        /// What every string starts with.
        prefix: String,
        /// What every string ends with.
        suffix: String,
    },
}

/// Names a name that the file's place gives a string, which reading the
/// file alone does not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Anchor {
    /// `__name__`: the module's own name, or `__main__` where the file runs
    /// as a script.
    Module,
    /// `__package__` or `__spec__.parent`: the module's package, which is
    /// the module's own name for a package's `__init__.py`, and else the
    /// package that the module stands in: the empty text for a module at the
    /// top, and `None` where the file runs as a script.
    Package,
    /// `X.__name__`, where every binding of `X` where it is read is the
    /// import that the facts hold at this index: the name of the module
    /// that the import binds, where it binds a module. That is the name the
    /// import writes, which linking resolves, and not always the module's
    /// own `__name__`: a module aliased in `sys.modules` reports its own,
    /// as `os.path` reports `posixpath`, and that is left to linking.
    Imported(u32),
}

/// Holds one call whose called name, the last name of what is called as
/// written, is one that [`Callee`] names: what it is, what is called, and
/// what the argument that names its modules may be, as the file's own text
/// sets it, after a name that the file's place gives, where it starts with
/// one. A call by a chain of names is kept wherever it stands; one by its
/// name alone where the file binds that name by an import, from its
/// library or from a module that re-exports it, or binds it nowhere, as a
/// built-in's: a name that the file defines itself alone, by a `def`, a
/// class, an assignment or a parameter, is of another function.
///
/// The value is read as a folded string is (`Folded`), with three
/// differences: every value is kept, a text of one part and any string
/// among them, so that a call whose argument the text does not work out is
/// known as one; an argument that the call is not given is any string; and
/// the path that a call that lists modules is given, `X.__path__` for a
/// name `X` that one import binds, `a.b.__path__` for a module `a.b` that
/// an import of it or of a module beneath it binds `a` for, or `__path__`
/// alone, is read as the prefix that its names would have, the anchor
/// followed by a dot. A call is kept once for each value at the place that
/// it stands at: the known strings of its argument together, and each open
/// value apart, as the items of the loops and the branches of the
/// conditionals that it reads give them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Call {
    /// Which call it is, by its called name.
    pub callee: Callee,
    /// What is called, as written, where it is a chain of names,
    /// `importlib.import_module`; none for a program's arguments, which
    /// name no function that loads. A call whose chain stands on
    /// something else, as `load().import_module` does, is of another
    /// function, and is no call of these.
    pub called: Option<String>,
    /// A name that the file's place gives, which the value starts with,
    /// where it starts with one.
    pub start: Option<Anchor>,
    /// What follows the anchor, or the whole value where there is none.
    pub value: Values,
    /// Where the call starts: the start of what is called.
    pub place: Place,
    /// The last line that the call is written on, its closing bracket's.
    pub last: NonZeroU32,
    /// The innermost body or guard that it stands in, by its index among the
    /// facts' enclosures; none at the top level of its module.
    pub within: Option<u32>,
}

/// Names a call by its called name, with the argument whose value
/// [`Call`] holds, by its place among the positional arguments or by its
/// keyword, as `CPython` 3.15, `unittest.mock` and pytest name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Callee {
    /// `walk_packages(path, prefix)`, `pkgutil`'s: it lists each module in
    /// the folders of `path`, and imports each package that it finds there
    /// to list the modules beneath it in turn; each name that it gives
    /// starts with `prefix`. The value is `prefix`, where it is given and
    /// is no empty text, and else any string: the packages that it imports
    /// are then named from the top, whatever folders `path` holds.
    WalkPackages,
    /// `iter_modules(path, prefix)`, `pkgutil`'s: it lists each module in
    /// the folders of `path`, and imports none; each name starts with
    /// `prefix`. The value is `prefix`, where it is given and is no empty
    /// text, and else the prefix that `path` gives.
    IterModules,
    /// `import_module(name, package)`, `importlib`'s: it imports the module
    /// that `name` names, and the packages on the way, `name` read from
    /// `package` where it starts with a dot. The value is `name`. pytest's
    /// `monkeypatch.setattr(target, value)`, given two arguments, imports
    /// `target` but for its last part so too, by the import system part by
    /// part, and raises unless `target` is a string; it is kept as this
    /// callee, with what is called as written, of that module: each known
    /// target cut at its last dot, none of one with no dot, which pytest
    /// refuses, any string after an anchor where what follows the anchor
    /// holds no dot, and an open value as it is, any string among them.
    /// Given three arguments, it is not kept.
    ImportModule,
    /// `__import__(name, globals, locals, fromlist, level)`, the built-in:
    /// it imports `name`, read at `level` from the package that `globals`
    /// gives, and each module of `fromlist` beneath it. The value is
    /// `name`, after as many dots as a literal `level` of 1 or more counts,
    /// the relative name that a `from` statement writes, and followed by
    /// any string where `fromlist` is given, after a dot unless it is the
    /// dots alone; any string where `level` is no literal integer.
    Import,
    /// `importorskip(modname, minversion, reason)`, pytest's: it imports
    /// `modname`, and skips the test where that fails. The value is
    /// `modname`.
    ImportOrSkip,
    /// `find_spec(name, package)`, `importlib.util`'s: it imports the
    /// package that holds the module that `name` names, and finds that
    /// module without running it. The value is `name`.
    FindSpec,
    /// `resolve_name(name)`, `pkgutil`'s: it imports the module that
    /// `name` names before a `:`, or else the longest start of `name` that
    /// imports, and gives the object that the rest names; it reads only
    /// parts that are identifiers. The value is `name`. `unittest.mock`'s
    /// `patch.dict(in_dict, …)` and `patch.multiple(target, …)` given a
    /// string read it so too, and are kept as this callee, with what is
    /// called as written, of the value `in_dict` or `target`; given what
    /// may be no string, they are not kept.
    ResolveName,
    /// `patch(target, …)`, `unittest.mock`'s, or of `mock` or of pytest's
    /// `mocker` or a fixture named `…_mocker`: it imports `target` but for
    /// its last part, by `resolve_name`, while the patch is applied, the
    /// module before a `:` where that part holds one. The value is
    /// `target`.
    Patch,
    /// A program that the file runs: a program's arguments whose
    /// interpreter is Python, or is not worked out, written as a list or a
    /// tuple, lists and tuples joined by `+`, or passed one by one or as a
    /// list to a call that runs a program, by `-c` and its code or by `-m`
    /// and a module,
    /// kept where they are written; or code that the builtin `exec` is
    /// given, kept as its call, the code that `compile` is given where
    /// `exec` runs what it compiles. The value is the name of each module
    /// that the code's import statements import, named from the top,
    /// `a.b.c` for `from a.b import c`, none where the code does not parse,
    /// or, for `-m`, the module's `__main__`, `a.b.__main__`; any string
    /// where the code, the module or an option is not worked out, or the
    /// code loads modules otherwise than by an import statement.
    Program,
    /// pytest run as a child program, by `-m pytest`, kept where its
    /// arguments are written: the value is each item after it that is no
    /// option, a test's node read as its file, and `--doctest-modules`
    /// where it is given; any string where an item is not worked out, or
    /// where none but options is given.
    Pytest,
}
