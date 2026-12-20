// SPDX-License-Identifier: MIT OR Apache-2.0
//! The facts of one file, whole: its header, and what it defines, imports
//! and lists, each in the order that the file writes it; then what minor 1
//! of the codec appends: its dotted strings, its chains, what pytest reads
//! of it, and its pragmas; then what minor 2 appends: the values of its
//! computed strings; then what minor 3 appends: the `try` clauses whose
//! statements catch an import's failure; then what minor 4 appends: the
//! main guards; then what minor 5 appends: the calls that import, list or
//! run modules by their names; then what minor 6 appends: where each pragma
//! stands.

use serde::{Deserialize, Serialize};

use super::chain::Chain;
use super::definition::Definition;
use super::folded::{Call, Folded};
use super::header::{Extractor, Header, ParseStatus};
use super::import::Import;
use super::names::Names;
use super::pragma::Pragma;
use super::pytest::{Fixture, Request};
use super::string::Literal;
use super::within::{Body, Catching, Clause, Enclosure, Guard, Raised, Within};

/// Holds what one file says, as written, from its bytes and its extractor
/// alone.
///
/// Each list is in the order that the file writes its items, so that the
/// same bytes give the same facts whatever reads them, and in whatever
/// order a tree's files are read. The lists from `strings` to `pragmas` are
/// those that minor 1 of the codec appends, `folded` the one that minor 2
/// appends, `catching` the one that minor 3 appends, `main_guards` the
/// one that minor 4 appends, `calls` the one that minor 5 appends, and
/// `pragmas_within` the one that minor 6 appends: facts read from the
/// bytes of an earlier minor hold none of what a later one appends, and are
/// not [`Facts::whole`] for an extractor that reads them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facts {
    /// What read the file, which bytes, and how far.
    pub header: Header,
    /// Each body and each guard that a definition or an import of the file
    /// stands in, once, each after the enclosure that it stands in: a
    /// definition and an import name the innermost by its index here, so
    /// that the facts grow with the file and not with how deep it nests.
    pub enclosures: Vec<Enclosure>,
    /// Each class, function and assigned name that the file defines.
    pub definitions: Vec<Definition>,
    /// Each name that the file's import statements import.
    pub imports: Vec<Import>,
    /// Each statement at the module's top level that sets, extends, removes
    /// from or deletes its `__lazy_modules__`.
    pub lazy_modules: Vec<Names>,
    /// Each statement at the module's top level that sets, extends, removes
    /// from or deletes its `__all__`.
    pub all: Vec<Names>,
    /// Each text of a string literal that reads as a dotted name, once in
    /// each innermost enclosure.
    pub strings: Vec<Literal>,
    /// Each attribute chain on a name that an import binds, once in each
    /// innermost enclosure.
    pub chains: Vec<Chain>,
    /// Each fixture that the file defines.
    pub fixtures: Vec<Fixture>,
    /// Each request of a fixture that the file writes.
    pub requests: Vec<Request>,
    /// Each statement at the module's top level that sets, extends, removes
    /// from or deletes its `pytest_plugins`.
    pub pytest_plugins: Vec<Names>,
    /// Each directive to a tool that the file's comments write.
    pub pragmas: Vec<Pragma>,
    /// Each computed string's values that may name a module or a package,
    /// once for each anchor and value in each innermost enclosure.
    pub folded: Vec<Folded>,
    /// Each enclosure that is the `try` clause of a statement one of whose
    /// handlers catches an import's failure, in the order of their indices,
    /// with which failures it catches: every one for a handler with no type
    /// or whose type is the built-in `ImportError`, `Exception` or
    /// `BaseException`, or a tuple of classes that holds one; those that
    /// raise `ModuleNotFoundError` alone for one that names it alone.
    pub catching: Vec<Catching>,
    /// Whether the file **installs** names at load: whether its text writes,
    /// anywhere in it, to `sys.modules`, `sys.meta_path` or `sys.path_hooks`,
    /// by an assignment to an item, `setdefault`, `update`, `__setitem__`,
    /// `append`, `insert`, `extend` or `+=`, through the `sys` that it
    /// imports or a name that it binds to one of the three. Such a file may
    /// make a module that no file gives (2.62 of `docs/spec/graph.md`).
    pub installs: bool,
    /// Each enclosure that is a **main guard**: the body of an `if`
    /// statement at the module's top level whose test is, whole, the
    /// comparison `__name__ == "__main__"`, either way round and in either
    /// quote; not its `elif` or `else`. Python runs that body only where
    /// the file runs as the program, never where its module is imported.
    /// In the order of their indices.
    pub main_guards: Vec<u32>,
    /// Each call that imports a module by its name, lists the modules
    /// under a package, or runs Python, in the order that the file writes
    /// them, by where each starts.
    pub calls: Vec<Call>,
    /// Where each pragma stands, one for each of `pragmas`, in their order:
    /// the innermost body or guard around the innermost statement whose
    /// lines hold the pragma's line, by its index among the enclosures, as
    /// a definition or an import names its own; none where that statement
    /// stands at the module's top level, or where no statement holds the
    /// line. A statement's lines run from its first to its last, the body
    /// of a `class`, a `def` or a block among them. A pragma that the list
    /// does not reach, as none does in the bytes of an earlier minor,
    /// stands at the top level.
    pub pragmas_within: Vec<Option<u32>>,
}

impl Facts {
    /// Returns the bodies and the guards that a statement stands in, from
    /// the outside in, given the innermost as a definition or an import
    /// names it: none for a statement at the top level of its module. An
    /// index that the enclosures do not hold ends the list where it stands,
    /// which facts that the codec wrote or read never hold.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_facts::{Body, ContentId, Enclosure, Extractor, Facts, Guard, Header, ParseStatus, Within};
    ///
    /// let class = Within::Body(Body::Class { name: "Plugin".to_owned() });
    /// let facts = Facts {
    ///     header: Header {
    ///         extractor: Extractor::new(1),
    ///         content: ContentId::of(b""),
    ///         parse: ParseStatus::Valid,
    ///         caps: Vec::new(),
    ///     },
    ///     enclosures: vec![
    ///         Enclosure { within: class.clone(), inside: None },
    ///         Enclosure { within: Within::Guard(Guard::If), inside: Some(0) },
    ///     ],
    ///     definitions: Vec::new(),
    ///     imports: Vec::new(),
    ///     lazy_modules: Vec::new(),
    ///     all: Vec::new(),
    ///     strings: Vec::new(),
    ///     chains: Vec::new(),
    ///     fixtures: Vec::new(),
    ///     requests: Vec::new(),
    ///     pytest_plugins: Vec::new(),
    ///     pragmas: Vec::new(),
    ///     folded: Vec::new(),
    ///     catching: Vec::new(),
    ///     installs: false,
    ///     main_guards: Vec::new(),
    ///     calls: Vec::new(),
    ///     pragmas_within: Vec::new(),
    /// };
    ///
    /// assert_eq!(facts.within(Some(1)), [&class, &Within::Guard(Guard::If)]);
    /// assert_eq!(facts.within(None), [&class; 0]);
    /// ```
    #[must_use]
    pub fn within(&self, innermost: Option<u32>) -> Vec<&Within> {
        let mut chain = Vec::new();
        let mut at = innermost;
        while let Some(index) = at {
            let held = usize::try_from(index)
                .ok()
                .and_then(|index| self.enclosures.get(index));
            let Some(enclosure) = held else {
                break;
            };
            chain.push(&enclosure.within);
            at = enclosure.inside.filter(|inside| *inside < index);
        }
        chain.reverse();
        chain
    }

    /// Returns whether a statement whose innermost enclosure is `innermost`,
    /// as a definition or an import names it, is caught where its failure
    /// raises `raised`: it stands in a `try` clause of [`Facts::catching`]
    /// that catches that class, with no body of a function or a method
    /// between the two, since such a body runs when it is called and not
    /// while the clause runs. A statement at the top level of its module is
    /// caught by nothing, and so is one whose enclosures the facts do not
    /// hold.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_facts::{Body, Catches, Catching, Clause, ContentId, Enclosure, Extractor, Facts, Guard, Header, ParseStatus, Raised, Within};
    ///
    /// let attempt = Within::Guard(Guard::Try(Clause::Try { finally: false }));
    /// let function = Within::Body(Body::Function { name: "load".to_owned() });
    /// let facts = Facts {
    ///     header: Header {
    ///         extractor: Extractor::new(1),
    ///         content: ContentId::of(b""),
    ///         parse: ParseStatus::Valid,
    ///         caps: Vec::new(),
    ///     },
    ///     enclosures: vec![
    ///         Enclosure { within: attempt, inside: None },
    ///         Enclosure { within: Within::Guard(Guard::If), inside: Some(0) },
    ///         Enclosure { within: function, inside: Some(0) },
    ///     ],
    ///     definitions: Vec::new(),
    ///     imports: Vec::new(),
    ///     lazy_modules: Vec::new(),
    ///     all: Vec::new(),
    ///     strings: Vec::new(),
    ///     chains: Vec::new(),
    ///     fixtures: Vec::new(),
    ///     requests: Vec::new(),
    ///     pytest_plugins: Vec::new(),
    ///     pragmas: Vec::new(),
    ///     folded: Vec::new(),
    ///     catching: vec![Catching { clause: 0, catches: Catches::ModuleNotFoundError }],
    ///     installs: false,
    ///     main_guards: Vec::new(),
    ///     calls: Vec::new(),
    ///     pragmas_within: Vec::new(),
    /// };
    ///
    /// assert!(facts.caught(Some(1), Raised::ModuleNotFoundError));
    /// assert!(!facts.caught(Some(1), Raised::ImportError));
    /// assert!(!facts.caught(Some(2), Raised::ModuleNotFoundError));
    /// assert!(!facts.caught(None, Raised::ModuleNotFoundError));
    /// ```
    #[must_use]
    pub fn caught(&self, innermost: Option<u32>, raised: Raised) -> bool {
        let mut at = innermost;
        while let Some(index) = at {
            let held = usize::try_from(index)
                .ok()
                .and_then(|index| self.enclosures.get(index));
            let Some(enclosure) = held else {
                return false;
            };
            match &enclosure.within {
                Within::Body(Body::Function { .. } | Body::Method { .. }) => return false,
                Within::Guard(Guard::Try(Clause::Try { .. })) if self.catches(index, raised) => {
                    return true;
                }
                Within::Body(Body::Class { .. }) | Within::Guard(_) => {}
            }
            at = enclosure.inside.filter(|inside| *inside < index);
        }
        false
    }

    /// Returns whether the `try` clause at `index` among the enclosures
    /// catches a failure that raises `raised`.
    fn catches(&self, index: u32, raised: Raised) -> bool {
        self.catching
            .binary_search_by_key(&index, |catching| catching.clause)
            .ok()
            .and_then(|at| self.catching.get(at))
            .is_some_and(|catching| catching.catches.covers(raised))
    }

    /// Returns whether a statement whose innermost enclosure is `innermost`,
    /// as a definition or an import names it, stands in a main guard's body
    /// ([`Facts::main_guards`]), at any depth: none at the top level of its
    /// module, nor where the facts do not hold its enclosures.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_facts::{Body, ContentId, Enclosure, Extractor, Facts, Guard, Header, ParseStatus, Within};
    ///
    /// let function = Within::Body(Body::Function { name: "run".to_owned() });
    /// let facts = Facts {
    ///     header: Header {
    ///         extractor: Extractor::new(1),
    ///         content: ContentId::of(b""),
    ///         parse: ParseStatus::Valid,
    ///         caps: Vec::new(),
    ///     },
    ///     enclosures: vec![
    ///         Enclosure { within: Within::Guard(Guard::If), inside: None },
    ///         Enclosure { within: function, inside: Some(0) },
    ///         Enclosure { within: Within::Guard(Guard::If), inside: None },
    ///     ],
    ///     definitions: Vec::new(),
    ///     imports: Vec::new(),
    ///     lazy_modules: Vec::new(),
    ///     all: Vec::new(),
    ///     strings: Vec::new(),
    ///     chains: Vec::new(),
    ///     fixtures: Vec::new(),
    ///     requests: Vec::new(),
    ///     pytest_plugins: Vec::new(),
    ///     pragmas: Vec::new(),
    ///     folded: Vec::new(),
    ///     catching: Vec::new(),
    ///     installs: false,
    ///     main_guards: vec![0],
    ///     calls: Vec::new(),
    ///     pragmas_within: Vec::new(),
    /// };
    ///
    /// assert!(facts.in_main_guard(Some(0)));
    /// assert!(facts.in_main_guard(Some(1)));
    /// assert!(!facts.in_main_guard(Some(2)));
    /// assert!(!facts.in_main_guard(None));
    /// ```
    #[must_use]
    pub fn in_main_guard(&self, innermost: Option<u32>) -> bool {
        let mut at = innermost;
        while let Some(index) = at {
            if self.main_guards.binary_search(&index).is_ok() {
                return true;
            }
            let held = usize::try_from(index)
                .ok()
                .and_then(|index| self.enclosures.get(index));
            at = held.and_then(|enclosure| enclosure.inside.filter(|inside| *inside < index));
        }
        false
    }

    /// Returns the innermost enclosure of the pragma at `index` among
    /// [`Facts::pragmas`], as [`Facts::pragmas_within`] holds it, and none
    /// at the top level: for a pragma that the list does not reach too.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::num::NonZeroU32;
    ///
    /// use ordy_facts::{Body, ContentId, Enclosure, Extractor, Facts, Header, ParseStatus, Place, Pragma, Within};
    ///
    /// let pragma = Pragma {
    ///     tool: "ordy".to_owned(),
    ///     verb: "loads".to_owned(),
    ///     arguments: vec!["a.b".to_owned()],
    ///     place: Place { line: NonZeroU32::MIN, column: NonZeroU32::MIN },
    /// };
    /// let function = Within::Body(Body::Function { name: "run".to_owned() });
    /// let facts = Facts {
    ///     header: Header {
    ///         extractor: Extractor::new(1),
    ///         content: ContentId::of(b""),
    ///         parse: ParseStatus::Valid,
    ///         caps: Vec::new(),
    ///     },
    ///     enclosures: vec![Enclosure { within: function, inside: None }],
    ///     definitions: Vec::new(),
    ///     imports: Vec::new(),
    ///     lazy_modules: Vec::new(),
    ///     all: Vec::new(),
    ///     strings: Vec::new(),
    ///     chains: Vec::new(),
    ///     fixtures: Vec::new(),
    ///     requests: Vec::new(),
    ///     pytest_plugins: Vec::new(),
    ///     pragmas: vec![pragma.clone(), pragma.clone(), pragma],
    ///     folded: Vec::new(),
    ///     catching: Vec::new(),
    ///     installs: false,
    ///     main_guards: Vec::new(),
    ///     calls: Vec::new(),
    ///     pragmas_within: vec![Some(0), None],
    /// };
    ///
    /// assert_eq!(facts.pragma_within(0), Some(0));
    /// assert_eq!(facts.pragma_within(1), None);
    /// assert_eq!(facts.pragma_within(2), None);
    /// ```
    #[must_use]
    pub fn pragma_within(&self, index: usize) -> Option<u32> {
        self.pragmas_within.get(index).copied().flatten()
    }

    /// Returns whether the facts are the whole of what `extractor` reads of
    /// the file: read by that extractor, the grammar admitting every
    /// statement, and no cap hit. Facts that are not whole hold less than
    /// the file says, or what another extractor read of it.
    #[must_use]
    pub fn whole(&self, extractor: Extractor) -> bool {
        self.header.extractor == extractor
            && self.header.parse == ParseStatus::Valid
            && self.header.caps.is_empty()
    }
}
