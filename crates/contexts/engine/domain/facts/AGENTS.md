What one file says, from its bytes alone, and nothing of where the file stands or of any other file.
A crate of the engine's `domain`, which depends on nothing of the workspace, in its tests either: what one Python file says as written, and the codec that keeps it as bytes. Reading a file into its facts is `parse-ruff`'s.

## Rules

- **Facts are pure: the same bytes and the same extractor give the same facts, on any machine and in any order of reading,** so that a store keys them by the content id alone. They hold no path, no other file's word and no setting of a run, such as a project's Python version or lazy mode, and nothing is kept from one call to the next. Held by the tests whose names open with `facts_are_pure_`, in `src/file/tests.rs` and `src/codec/tests/`.
- **What needs a second file, a root or a run is read later from the facts, and never stored here:** an import's target, whether a module is the project's own, what a bare name resolves to, a conftest's scope, the parent packages loaded on the way to a module, at what time an import loads, and what an anchor names. No type here has a field for any of them.
- **The facts hold each body and each guard once, as an enclosure that names the one it stands inside; each thing of the facts names the innermost that it stands in, and `Facts::within` gives those around it from the outside in. An import holds also its statement's place, whether it is written `lazy`, and where its bound name is first used while its module loads,** so that whatever reads it needs nothing beside the facts. The module is no enclosure. Held by the types of `src/file/` and `an_import_s_bodies_and_guards_are_each_in_the_order_that_they_stand`.
- **The content id is the SHA-256 of the file's bytes,** a standard that gives the same digest on every platform and whose collisions no one can make, so that one id means one content. Held by `facts_are_pure_the_content_id_is_the_sha_256_of_the_bytes_alone`, on the standard's own examples.
- **The codec writes its version, 2.7, then its seal, then the facts, in postcard's wire format: each field in the order of its type, an alternative as its index, every number a varint and no float,** so that the bytes are the same on every platform. Held by the goldens of `src/codec/tests/`, whose bytes are written out by hand from that format, each seal from another implementation of SHA-256.
- **A reader judges the major as soon as it reads it and refuses another, reads every minor of its own, and ignores what a later minor appends; a minor appends values after the facts of the one before, and any other change is a new major,** so that no reader misreads facts of another version. Held by `src/codec/tests/versions.rs`; by the goldens, which a change to what minor 0 writes turns red; and by `src/codec/tests/alternatives.rs`, which stops building where an alternative is added.
- **A later minor appends after the whole of the facts, never inside one of their parts, keeps each minor's golden, and reads an earlier minor's bytes by taking what they lack as absent,** as `src/codec/version.rs` states. Held by `a_reader_of_minor_1_reads_minor_0_s_bytes_with_each_appended_list_empty`, and by `golden.rs`, which keeps minor 0's bytes.
- **The bytes carry a seal of every byte but their seal, and the reader refuses bytes that do not hold it before it reads the facts,** so that damaged bytes mean that the facts are read again, never other facts. The codec takes it from `seal`, the one public function over runs of bytes in their order, so that a crate that keeps other bytes seals them the same way. Held by `bytes_that_do_not_hold_their_seal_are_refused_as_corrupt` and the fuzz; and by `a_seal_is_the_first_8_bytes_of_the_sha_256_of_its_runs_one_after_the_other`, on the standard's own examples.
- **Facts hold together: a line and a column are each 1 or more, and the writer and the reader each refuse the facts that the one check of `src/codec/coherent.rs` says cannot be,** so that what the facts say can be, and the writer writes no bytes that the reader refuses. Held by the types, for lines, and for each check, each member alone, by the tests of `src/codec/tests/` that refuse facts as incoherent.
- **A reader asks `Facts::whole` whether facts are the whole file's: a valid parse, no cap, and the extractor that it asks for.** Held by `facts_are_whole_only_where_valid_uncapped_and_of_the_extractor_asked`.
- **No bytes make the reader panic, and every facts that the writer accepts reads back as written,** so that a store can read whatever it holds. Held by the seeded fuzz of `src/codec/tests/fuzz.rs`, drawn by `fastrand`, whose census, held whole in `fuzz/census.rs` there, is red where a generator stops drawing a shape.
- **Nothing of postcard's or `sha2`'s own types leaves the crate:** a caller meets `Facts`, `Version`, `seal`, which returns 8 plain bytes, and `DecodeError` and `EncodeError`, whose texts carry the codec's own words where it gives them. Held by nothing yet, for a signature; by `src/codec/tests/versions.rs`, for the texts.
- **Every public type of the facts and the codec's `Version` derive serde's traits, for the export that agents read, and the two refusals derive neither, nor does `ImportText`, a borrowed view, no part of the stored facts; the bytes of the cache are `encode`'s alone,** so that another encoding of the same traits is never taken for the facts' bytes. Held by the goldens, which read `encode`.

## Language

Owns:

- **facts**: what one file says as written, from its bytes and its extractor alone, as `Facts` holds them and the crate's documentation lists them, minor by minor.
- **header**: the first part of the facts: the extractor, the content id, the parse status and the caps hit.
- **extractor**: what reads a file's bytes into facts, named by the version that it states, `Extractor`, which every change to what it reads raises.
- **content id**: the SHA-256 of a file's bytes, `ContentId`, which keys its facts.
- **parse status**: how the file's text was read: valid, not UTF-8 from an offset, declared in an encoding that is not read, or refused at places, `ParseStatus`.
- **cap**: a bound that a statement passed, `Cap`: that statement is not in the facts, and what stands around it is.
- **definition**: a name that a `class` statement, a `def` statement or an assignment binds at the module's top level or in a class's body, as written, `Definition`: every such assignment, to a name list's name too.
- **import**: one name that an import statement imports, `Import`, with what it names, `Imported`, in the form of its statement.
- **origin**: the module that a `from` statement names: from the top, or by its level of dots, `Origin`.
- **bound name**: the name that an import binds in its module, by the one rule that `ImportText::binds` states.
- **identifier**: a name as Python reads one, by Unicode's table, `identifier`.
- **body**: the body of a class, a function or a method that a statement stands in, `Body`.
- **guard**: a block that a statement stands in, of a kind that `Guard` names.
- **named guard**: a branch whose test is `TYPE_CHECKING` by its name alone, bound to nothing that makes it a guard for type checking, `Facts::named_guards`.
- **enclosure**: a body or a guard that statements stand in, held once, `Enclosure`.
- **clause**: one of the four parts of a `try` statement: `try`, `except` and `else`, each with whether its statement has a `finally` too, and `finally`, `Clause`.
- **caught**: of a statement, in a `try` clause that catches the class its failure raises (`Raised`), `Catching` with its `Catches`, no function's body between, `Facts::caught`.
- **installs names**: of a file, writes `sys.modules`, `sys.meta_path` or `sys.path_hooks`, `Facts::installs`.
- **lazy import**: an import whose statement is written `lazy`.
- **used while loading**: of an import, the first place where code that runs while its module loads uses its bound name, `used_while_loading`.
- **name list**: one statement at a module's top level that sets, extends, removes from or deletes its `lazy_modules`, its `all` or its `pytest_plugins` (a **plugin list**), with the names that it writes as string literals, `Names`.
- **string**: a string literal whose value reads as a dotted name, `Literal`; a **chain**, an attribute chain on a bound name, `Chain`: each kept once in each enclosure, at its first place.
- **folded string**: what a computed string that may name a module may be, after its anchor if any, `Folded` and its `Values`: kept once in each enclosure, at its first place. A **call** (`Call`) of a **callee** (`Callee`) that imports, lists or runs modules holds its argument so, every value kept, at each place.
- **anchor**: a name that the file's place gives, `Anchor`, which a folded string or a call starts with. An imported module's is the name its import writes, which linking resolves, not the name it reports (`os.path`, not `posixpath`).
- **fixture**: a `def` that a decorator called `fixture` makes pytest's, with its options as written, `Fixture`; a **request** asks for one, by a parameter, `usefixtures` or `getfixturevalue`, `Request`.
- **pragma**: a directive to a tool in a comment, `# <tool>: <verb>(<arguments>)`, `Pragma`.
- **place**: where a thing is written: its line and its column, each counted from 1, the column in Unicode code points, `Place`.
- **codec**: the bytes that facts are kept in: the version, the seal, then the facts, in postcard's wire format.
- **seal**: the first 8 bytes of the SHA-256 of runs of bytes one after the other, `seal`, which finds damage and not forgery.
- **major**: the first number of the codec's `Version`: a reader reads its own alone.
- **minor**: the second number of the codec's `Version`: it appends to the one before.

Reads from below: nothing.

Never says: root, another file's path, edge, `when`, hop word, rule; nor record, which is a run's.

## Commands

```sh
cargo nextest run -p ordy-facts  # the facts, the codec, the law and its fuzz
cargo test --doc -p ordy-facts  # the examples in the documentation
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), section 2.6: what is read from where an import stands, and from its `lazy`
- [`src/codec/tests/plugin.rs`](src/codec/tests/plugin.rs), a module and its facts, written out by hand
