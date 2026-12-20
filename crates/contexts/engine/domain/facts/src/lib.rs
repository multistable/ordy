// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one file says, from its bytes alone, and nothing of where the file stands or of any other file.
//!
//! [`Facts`] hold what one Python file says, as written: a [`Header`], with
//! the [`Extractor`] that read the file, its [`ContentId`], its
//! [`ParseStatus`] and each [`Cap`] that a statement passed; each
//! [`Definition`]; each [`Import`], with what it names ([`Imported`]), the
//! [`Place`] of its statement, the bodies and the guards that the statement
//! stands in ([`Within`], each held once as an [`Enclosure`]), whether it is lazy, and where its bound name is
//! first used while its module loads; and each statement that sets,
//! extends, removes from or deletes the module's `__lazy_modules__` or its
//! `__all__` ([`Names`]). Minor 1 of the codec appends each string literal
//! that reads as a dotted name ([`Literal`]), each attribute chain on a name
//! that an import binds ([`Chain`]), each fixture ([`Fixture`]) and each
//! request of one ([`Request`]), each statement that changes the module's
//! `pytest_plugins`, and each directive to a tool that a comment writes
//! ([`Pragma`]). Minor 2 appends each computed string's values that may
//! name a module or a package ([`Folded`]), as known strings or an open
//! value ([`Values`]), after a name that the file's place gives
//! ([`Anchor`]) where there is one. Minor 3 appends each `try` clause
//! whose statement catches an import's failure ([`Facts::catching`]), with
//! which failures it catches ([`Catches`]), from which [`Facts::caught`]
//! says whether a statement is caught, by the class that its failure
//! raises ([`Raised`]), and then whether the file installs names at load
//! ([`Facts::installs`]). Minor 4 appends each main guard, the body of a
//! top-level `if __name__ == "__main__":` ([`Facts::main_guards`]), from
//! which [`Facts::in_main_guard`] says whether a statement stands in one.
//! Minor 5 appends each call that imports a module by its name, lists the
//! modules under a package or runs Python ([`Call`]), by which call it is
//! ([`Callee`]), with what its argument that names modules may be, as a
//! folded string's value is read: a call is kept once for each open value
//! that the loops and the conditionals that it reads give it, the known
//! strings together, so that several calls may stand at one place.
//! Minor 6 appends where each pragma stands ([`Facts::pragmas_within`]):
//! the innermost enclosure around the innermost statement whose lines hold
//! its line, which [`Facts::pragma_within`] gives.
//! They are a function of the file's bytes and of the extractor alone, so a
//! store keys them by the content id, the SHA-256 of the bytes, and by
//! nothing else.
//!
//! [`Facts::encode`] gives their bytes, the same on every platform: the
//! codec's [`VERSION`], a seal of 8 bytes of the SHA-256 of every other
//! byte ([`seal`]), then the facts, in postcard's wire format. [`Facts::decode`]
//! reads them back: it refuses a major that it does not read before it
//! reads anything else, refuses bytes that do not hold their seal, and
//! ignores what a newer minor appends; the bytes of an earlier minor read
//! with what it does not write as absent. Every facts that the writer accepts
//! reads back as written: facts that do not hold together, which the
//! reader would refuse, the writer refuses by the same check
//! ([`EncodeError::Incoherent`]).
//!
//! # Examples
//!
//! ```
//! use std::num::NonZeroU32;
//!
//! use ordy_facts::{ContentId, Extractor, Facts, Header, Import, Imported, ParseStatus, Place};
//!
//! let bytes = b"import json\n";
//! let facts = Facts {
//!     header: Header {
//!         extractor: Extractor::new(1),
//!         content: ContentId::of(bytes),
//!         parse: ParseStatus::Valid,
//!         caps: Vec::new(),
//!     },
//!     enclosures: Vec::new(),
//!     definitions: Vec::new(),
//!     imports: vec![Import {
//!         imported: Imported::Module { module: "json".to_owned(), alias: None },
//!         place: Place { line: NonZeroU32::MIN, column: NonZeroU32::MIN },
//!         within: None,
//!         lazy: false,
//!         used_while_loading: None,
//!     }],
//!     lazy_modules: Vec::new(),
//!     all: Vec::new(),
//!     strings: Vec::new(),
//!     chains: Vec::new(),
//!     fixtures: Vec::new(),
//!     requests: Vec::new(),
//!     pytest_plugins: Vec::new(),
//!     pragmas: Vec::new(),
//!     folded: Vec::new(),
//!     catching: Vec::new(),
//!     installs: false,
//!     main_guards: Vec::new(),
//!     calls: Vec::new(),
//!     pragmas_within: Vec::new(),
//! };
//!
//! let encoded = facts.encode()?;
//!
//! assert_eq!(encoded.get(..2), Some(&[2, 5][..]));
//! assert_eq!(Facts::decode(&encoded)?, facts);
//! assert_eq!(facts.imports[0].binds(), Some("json"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod codec;
mod file;
mod identifier;

pub use codec::{DecodeError, EncodeError, VERSION, Version, seal};
pub use file::{
    Anchor, Autouse, Body, Call, Callee, Cap, Catches, Catching, Chain, Change, Clause, ContentId,
    Defined, Definition, Enclosure, Extent, Extractor, Facts, Fixture, FixtureName, FixtureValue,
    Folded, Guard, Header, Import, ImportText, Imported, Literal, Names, Origin, ParseStatus,
    Place, Pragma, Raised, Request, Requested, Unparsed, Values, Within,
};
pub use identifier::identifier;
