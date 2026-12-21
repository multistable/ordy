// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the statements at a module's top level that change one of its
//! three lists of names, `__all__`, `__lazy_modules__` and pytest's plugin
//! list, `pytest_plugins`.
//!
//! A statement is read where it stands in no body. It is read with its
//! string literals where it is an assignment to the name, plain or
//! annotated, which sets the list, and where it assigns one string literal
//! alone to `pytest_plugins`, the names that pytest reads in it: the text
//! split at each comma, with nothing trimmed, and no name where the text
//! is empty, as pytest's `_get_plugin_specs_as_list` reads it; an
//! augmented one, which extends it with
//! `+=` or `|=` and removes from it with `-=`; a call, alone in its
//! statement, of the name's `extend`, `update`, `append`, `add` or
//! `insert`, which extends it, of its `remove`, `discard`,
//! `difference_update` or `pop`, which removes from it, or of its `clear`,
//! which sets it to no name; and `del` of the name, which deletes it.
//! Whatever else binds the name or changes the list is read as setting it
//! to names that the text does not give: another augmented operator,
//! another method that changes a list or a set, the name among the targets
//! of an unpacking, of a `for` or of a `with`, an item or a slice of the
//! list assigned or deleted, and the name bound by an import, a `def`, a
//! `class`, `:=`, an `except`, a `case` or a `type` statement, and a
//! statement at the top that is not read, past the bound on
//! nesting, which sets the three lists so where it stands. What is not
//! seen: a change through another name of the list, a call that is a part
//! of a larger expression, and a star import that brings the name.
//!
//! Beside the lists, `globals()["__name__"]` among the targets of any of
//! these statements binds the module's `__name__` (`spelled.rs`).

use facts::{Change, Extent, Guard, Names, Within};
use ruff_python_ast::{
    Arguments, Expr, ExprCall, ExprSubscript, Operator, StmtAnnAssign, StmtAssign, StmtAugAssign,
    StmtDelete, StmtExpr,
};

use super::shape::{Shape, bound, shape};
use super::spelled::NAME;
use super::statements::Walk;

/// The names that a statement gives as string literals, and whether they
/// are every name that it gives.
type Given = (Vec<String>, Extent);

/// The methods of a list or of a set that leave what it holds as it is.
const LEAVES: [&str; 13] = [
    "copy",
    "count",
    "difference",
    "index",
    "intersection",
    "isdisjoint",
    "issubset",
    "issuperset",
    "reverse",
    "sort",
    "symmetric_difference",
    "union",
    "__contains__",
];

/// The name of pytest's plugin list.
const PLUGINS: &str = "pytest_plugins";

/// Returns no name, of a statement that gives names that the text does not
/// spell.
const fn unread() -> Given {
    (Vec::new(), Extent::Partial)
}

/// Returns the string literals among what `expression` gives, and whether
/// they are the whole of it: of a list, a tuple or a set written out, each
/// element that is a string literal; of two such joined by `+`, those of
/// both; and of anything else nothing, in part.
fn literals(expression: &Expr) -> Given {
    let mut names = Vec::new();
    let partial = gathered(expression, &mut names);
    given(names, partial)
}

/// Returns `names` as every name that was given where `partial` holds no
/// part that is not one of them, and as a part of it otherwise.
fn given(names: Vec<String>, partial: usize) -> Given {
    let extent = if partial == 0 {
        Extent::Whole
    } else {
        Extent::Partial
    };
    (names, extent)
}

/// Adds to `names` the string literals that `expression` gives, and returns
/// how many parts of what it gives are no string literal.
fn gathered(expression: &Expr, names: &mut Vec<String>) -> usize {
    let mut partial = 0;
    let mut parts = vec![expression];
    while let Some(part) = parts.pop() {
        match shape(part) {
            Shape::Several(elements) | Shape::Set(elements) => {
                for element in elements {
                    match shape(element) {
                        Shape::Text(text) => names.push(text.value.to_str().to_owned()),
                        Shape::Name(_)
                        | Shape::Attribute(_)
                        | Shape::Item(_)
                        | Shape::Call(_)
                        | Shape::Several(_)
                        | Shape::Set(_)
                        | Shape::Starred(_)
                        | Shape::Joined(_)
                        | Shape::Other => partial += 1,
                    }
                }
            }
            Shape::Joined(joined) if matches!(joined.op, Operator::Add) => {
                parts.extend([&*joined.right, &*joined.left]);
            }
            Shape::Joined(_)
            | Shape::Name(_)
            | Shape::Attribute(_)
            | Shape::Item(_)
            | Shape::Call(_)
            | Shape::Text(_)
            | Shape::Starred(_)
            | Shape::Other => partial += 1,
        }
    }
    partial
}

/// Returns the names that `value`, assigned to the list named `name`,
/// gives: one string literal alone gives the plugin list the parts of its
/// value between commas, as they are written, and none where it is empty,
/// and is read as any other value of the two others.
fn assigned_to(name: &str, value: &Expr) -> Given {
    if let (PLUGINS, Shape::Text(text)) = (name, shape(value)) {
        let specs = text.value.to_str();
        let names = if specs.is_empty() {
            Vec::new()
        } else {
            specs.split(',').map(str::to_owned).collect()
        };
        return (names, Extent::Whole);
    }
    literals(value)
}

/// Returns the one name that `arguments` give at the position `at`, where
/// they are so many positional arguments alone and that one is a string
/// literal.
fn one(arguments: &Arguments, at: usize, of: usize) -> Given {
    let plain = arguments.keywords.is_empty() && arguments.args.len() == of;
    match arguments.args.get(at).map(shape) {
        Some(Shape::Text(text)) if plain => (vec![text.value.to_str().to_owned()], Extent::Whole),
        Some(_) | None => unread(),
    }
}

/// Returns the string literals among every argument of `arguments`, and
/// whether they are the whole of what the arguments give: a keyword and a
/// starred argument give what the text does not spell.
fn every(arguments: &Arguments) -> Given {
    let mut names = Vec::new();
    let mut partial = arguments.keywords.len();
    for argument in &arguments.args {
        partial += gathered(argument, &mut names);
    }
    given(names, partial)
}

impl Walk<'_> {
    /// Keeps a statement that starts at `offset` and changes the list named
    /// `name`, where that is one of the three lists and the statement
    /// stands in no body.
    fn lists(&mut self, name: &str, offset: usize, change: Change, given: Given) {
        if self.bodies > 0 {
            return;
        }
        let list = match name {
            "__all__" => &mut self.found.all,
            "__lazy_modules__" => &mut self.found.lazy_modules,
            PLUGINS => &mut self.found.pytest_plugins,
            _ => return,
        };
        let guards: Vec<Guard> = self
            .within
            .iter()
            .filter_map(|(within, _)| match within {
                Within::Guard(guard) => Some(*guard),
                Within::Body(_) => None,
            })
            .collect();
        let (names, extent) = given;
        list.push(Names {
            place: self.lines.place(offset),
            guards,
            change,
            names,
            extent,
        });
    }

    /// Takes a statement at the top that is not read, at `offset`,
    /// past the bound on nesting, which may bind any name: each of the
    /// three lists is set there to names that the text does not give, and
    /// every spelling of `TYPE_CHECKING` ends.
    pub(super) fn left_out(&mut self, offset: usize) {
        self.spelled.left_out();
        for list in ["__all__", "__lazy_modules__", PLUGINS] {
            self.lists(list, offset, Change::Sets, unread());
        }
    }

    /// Keeps the statement being read as one that binds `name` otherwise
    /// than by an assignment that the text spells: where the name is a name
    /// list's, the list is set to names that the text does not give, and
    /// where it is a spelling of `TYPE_CHECKING`, the spelling ends.
    pub(super) fn rebinds(&mut self, name: &str) {
        self.spelled.ends(name);
        self.sets_unread(name);
    }

    /// Keeps the statement being read as one that sets the name list that
    /// `name` names, where it is one, to names that the text does not give.
    pub(super) fn sets_unread(&mut self, name: &str) {
        self.lists(name, self.statement, Change::Sets, unread());
    }

    /// Keeps the statement being read as one that binds each name of
    /// `target` otherwise: the target of a `for` or of a `with`, or one
    /// among the targets of an unpacking. An item or a slice of a name that
    /// is the target changes the name's list too, and `globals()["__name__"]`
    /// among the targets binds the module's `__name__`.
    pub(super) fn rebound(&mut self, target: &Expr) {
        let mut names = Vec::new();
        bound(target, &mut names);
        for name in names {
            self.rebinds(name.id.as_str());
        }
        self.reaches(target);
        self.keyed(target);
    }

    /// Keeps the statement being read as one that binds `__name__` in the
    /// module's scope, where `target`, or a target that it unpacks, is
    /// `globals()["__name__"]`.
    fn keyed(&mut self, target: &Expr) {
        let mut targets = vec![target];
        while let Some(target) = targets.pop() {
            match shape(target) {
                Shape::Item(item) if module_name(item) => self.spelled.rebinds_module_name(),
                Shape::Several(elements) | Shape::Set(elements) => targets.extend(elements),
                Shape::Starred(starred) => targets.push(starred),
                Shape::Name(_)
                | Shape::Attribute(_)
                | Shape::Item(_)
                | Shape::Call(_)
                | Shape::Text(_)
                | Shape::Joined(_)
                | Shape::Other => {}
            }
        }
    }

    /// Keeps the statement being read as one that changes the list of each
    /// name whose item or slice `target` is.
    fn reaches(&mut self, target: &Expr) {
        if let Shape::Item(item) = shape(target)
            && let Shape::Name(name) = shape(&item.value)
        {
            self.lists(name.id.as_str(), self.statement, Change::Sets, unread());
        }
    }

    /// Reads `__all__ = [...]`, for each of its targets.
    pub(super) fn assigned(&mut self, assign: &StmtAssign) {
        let offset = assign.range.start().to_usize();
        for target in &assign.targets {
            if let Shape::Name(name) = shape(target) {
                self.spelled.assigned(name.id.as_str(), &assign.value);
                let given = assigned_to(name.id.as_str(), &assign.value);
                self.lists(name.id.as_str(), offset, Change::Sets, given);
            } else {
                self.rebound(target);
            }
        }
    }

    /// Reads `__all__: list[str] = [...]`; an annotation with no value
    /// changes no list.
    pub(super) fn annotated(&mut self, assign: &StmtAnnAssign) {
        let Some(value) = &assign.value else {
            return;
        };
        let offset = assign.range.start().to_usize();
        if let Shape::Name(name) = shape(&assign.target) {
            self.spelled.assigned(name.id.as_str(), value);
            let given = assigned_to(name.id.as_str(), value);
            self.lists(name.id.as_str(), offset, Change::Sets, given);
        } else {
            self.rebound(&assign.target);
        }
    }

    /// Reads `__all__ += [...]`, `|=` and `-=`, and any other augmented
    /// assignment as setting the list to names that the text does not give.
    pub(super) fn augments(&mut self, assign: &StmtAugAssign) {
        let offset = assign.range.start().to_usize();
        let Shape::Name(name) = shape(&assign.target) else {
            self.reaches(&assign.target);
            self.keyed(&assign.target);
            return;
        };
        self.spelled.ends(name.id.as_str());
        let (change, gives) = match assign.op {
            Operator::Add | Operator::BitOr => (Change::Extends, literals(&assign.value)),
            Operator::Sub => (Change::Removes, literals(&assign.value)),
            Operator::Mult
            | Operator::MatMult
            | Operator::Div
            | Operator::Mod
            | Operator::Pow
            | Operator::LShift
            | Operator::RShift
            | Operator::BitXor
            | Operator::BitAnd
            | Operator::FloorDiv => (Change::Sets, unread()),
        };
        self.lists(name.id.as_str(), offset, change, gives);
    }

    /// Reads `del __all__`, and `del` of an item or a slice of the list.
    pub(super) fn deleted(&mut self, delete: &StmtDelete) {
        let offset = delete.range.start().to_usize();
        let mut targets: Vec<&Expr> = delete.targets.iter().rev().collect();
        while let Some(target) = targets.pop() {
            match shape(target) {
                Shape::Name(name) => {
                    self.spelled.ends(name.id.as_str());
                    let given = (Vec::new(), Extent::Whole);
                    self.lists(name.id.as_str(), offset, Change::Deletes, given);
                }
                Shape::Several(elements) | Shape::Set(elements) => {
                    targets.extend(elements.iter().rev());
                }
                Shape::Item(_) => {
                    self.reaches(target);
                    self.keyed(target);
                }
                Shape::Attribute(_)
                | Shape::Call(_)
                | Shape::Text(_)
                | Shape::Starred(_)
                | Shape::Joined(_)
                | Shape::Other => {}
            }
        }
    }

    /// Reads a call that is alone in its statement, of a method of one of
    /// the three lists: a method that this file does not know is read as
    /// changing the list in a way that the text does not spell, save those
    /// that leave a list or a set as it is.
    pub(super) fn called(&mut self, statement: &StmtExpr) {
        let Shape::Call(call) = shape(&statement.value) else {
            return;
        };
        let Shape::Attribute(method) = shape(&call.func) else {
            return;
        };
        let Shape::Name(list) = shape(&method.value) else {
            return;
        };
        let arguments = &call.arguments;
        let (change, given) = match method.attr.id.as_str() {
            "extend" | "update" => (Change::Extends, every(arguments)),
            "append" | "add" => (Change::Extends, one(arguments, 0, 1)),
            "insert" => (Change::Extends, one(arguments, 1, 2)),
            "remove" | "discard" => (Change::Removes, one(arguments, 0, 1)),
            "difference_update" => (Change::Removes, every(arguments)),
            "pop" => (Change::Removes, unread()),
            "clear" => (Change::Sets, (Vec::new(), Extent::Whole)),
            other if LEAVES.contains(&other) => return,
            _ => (Change::Sets, unread()),
        };
        let offset = statement.range.start().to_usize();
        self.lists(list.id.as_str(), offset, change, given);
    }
}

/// Returns whether `item` is `globals()["__name__"]`: the item keyed by the
/// text `"__name__"` of a call of the name `globals` with no argument.
fn module_name(item: &ExprSubscript) -> bool {
    let keyed = matches!(shape(&item.slice), Shape::Text(key) if key.value.to_str() == NAME);
    keyed && globals(&item.value)
}

/// Returns whether `expression` is a call of the name `globals` with no
/// argument: the module's namespace.
fn globals(expression: &Expr) -> bool {
    let Shape::Call(call) = shape(expression) else {
        return false;
    };
    let globals = matches!(shape(&call.func), Shape::Name(name) if name.id.as_str() == "globals");
    globals && call.arguments.is_empty()
}

/// Returns whether `call` calls a method of `globals()`, such as `update`,
/// `setdefault`, `pop` or `__setitem__`: any of them may bind the module's
/// `__name__`, and each is read as binding it (2.6).
pub(super) fn on_globals(call: &ExprCall) -> bool {
    matches!(shape(&call.func), Shape::Attribute(attribute) if globals(&attribute.value))
}
