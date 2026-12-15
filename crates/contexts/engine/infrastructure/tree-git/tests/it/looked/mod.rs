// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a tree reads of a file that its listing looked at: the file that
//! opens beneath the top through no link, without waiting, where its handle
//! gives the listing's stamp, and otherwise what any path gives. `changed.rs`
//! holds each change at the file's path after the listing, and the way to
//! it.

mod changed;
