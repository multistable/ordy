// SPDX-License-Identifier: MIT OR Apache-2.0
//! The facts as each minor writes them: minor 0's fields, then the lists
//! that minor 1 appends after them, then the list that minor 2 appends, then
//! the list that minor 3 appends, then the list that minor 4 appends, then
//! the list that minor 5 appends, then the lists that minors 6 and 7 append, so
//! that the reader reads the bytes of each minor.

use serde::Deserialize;

use crate::file::{
    Call, Catching, Chain, Definition, Enclosure, Facts, Fixture, Folded, Header, Import, Literal,
    Names, Pragma, Request,
};

/// Holds what minor 0 writes: the facts' fields up to `all`, in the order of
/// [`Facts`], which writes them first.
#[derive(Deserialize)]
pub(super) struct Minor0 {
    /// The header.
    header: Header,
    /// The enclosures.
    enclosures: Vec<Enclosure>,
    /// The definitions.
    definitions: Vec<Definition>,
    /// The imports.
    imports: Vec<Import>,
    /// The statements that change `__lazy_modules__`.
    lazy_modules: Vec<Names>,
    /// The statements that change `__all__`.
    all: Vec<Names>,
}

/// Holds what minor 1 appends after minor 0's fields, in the order of
/// [`Facts`]: each list empty in the bytes of minor 0, which do not write it.
#[derive(Default, Deserialize)]
pub(super) struct Minor1 {
    /// The strings.
    strings: Vec<Literal>,
    /// The chains.
    chains: Vec<Chain>,
    /// The fixtures.
    fixtures: Vec<Fixture>,
    /// The requests.
    requests: Vec<Request>,
    /// The statements that change `pytest_plugins`.
    pytest_plugins: Vec<Names>,
    /// The pragmas.
    pragmas: Vec<Pragma>,
}

/// Holds what minor 2 appends after minor 1's lists, in the order of
/// [`Facts`]: empty in the bytes of an earlier minor, which do not write it.
#[derive(Default, Deserialize)]
pub(super) struct Minor2 {
    /// The folded strings.
    folded: Vec<Folded>,
}

/// Holds what minor 3 appends after minor 2's list, in the order of
/// [`Facts`]: empty in the bytes of an earlier minor, which do not write it.
#[derive(Default, Deserialize)]
pub(super) struct Minor3 {
    /// The `try` clauses that catch an import's failure.
    catching: Vec<Catching>,
    /// Whether the file installs names at load.
    installs: bool,
}

/// Holds what minor 4 appends after minor 3's fields, in the order of
/// [`Facts`]: empty in the bytes of an earlier minor, which do not write it.
#[derive(Default, Deserialize)]
pub(super) struct Minor4 {
    /// The main guards.
    main_guards: Vec<u32>,
}

/// Holds what minor 5 appends after minor 4's list, in the order of
/// [`Facts`]: empty in the bytes of an earlier minor, which do not write it.
#[derive(Default, Deserialize)]
pub(super) struct Minor5 {
    /// The calls that import, list or run modules by their names.
    calls: Vec<Call>,
}

/// Holds what minor 6 appends after minor 5's list, in the order of
/// [`Facts`]: empty in the bytes of an earlier minor, which do not write it,
/// and whose reader places each pragma at the top level.
#[derive(Default, Deserialize)]
pub(super) struct Minor6 {
    /// Where each pragma stands.
    pragmas_within: Vec<Option<u32>>,
}

/// Holds what minor 7 appends after minor 6's list, in the order of
/// [`Facts`]: empty in the bytes of an earlier minor, which do not write it.
#[derive(Default, Deserialize)]
pub(super) struct Minor7 {
    /// The named guards.
    named_guards: Vec<u32>,
}

/// Returns the facts that minor 0's fields and the lists of minors 1 to 7
/// hold together.
pub(super) fn joined(
    (minor0, minor1, minor2): (Minor0, Minor1, Minor2),
    (minor3, minor4, minor5, minor6, minor7): (Minor3, Minor4, Minor5, Minor6, Minor7),
) -> Facts {
    Facts {
        header: minor0.header,
        enclosures: minor0.enclosures,
        definitions: minor0.definitions,
        imports: minor0.imports,
        lazy_modules: minor0.lazy_modules,
        all: minor0.all,
        strings: minor1.strings,
        chains: minor1.chains,
        fixtures: minor1.fixtures,
        requests: minor1.requests,
        pytest_plugins: minor1.pytest_plugins,
        pragmas: minor1.pragmas,
        folded: minor2.folded,
        catching: minor3.catching,
        installs: minor3.installs,
        main_guards: minor4.main_guards,
        calls: minor5.calls,
        pragmas_within: minor6.pragmas_within,
        named_guards: minor7.named_guards,
    }
}
